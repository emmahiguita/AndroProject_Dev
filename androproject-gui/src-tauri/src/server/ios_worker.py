# ============================================================================
# ARCHIVO: server/ios_worker.py
# QUÉ HACE: Worker concurrente CoreDevice USB (pymobiledevice3) para iOS 26:
#           capturas JPEG por ScreenCaptureService, toques/arrastres HID por
#           IndigoHIDService (sin media stream), botones físicos y texto.
# CÓMO FUNCIONA: Un túnel RSD persistente y servicios mantenidos con locks
#           por canal. Ante cualquier fallo del canal RemoteXPC HID
#           ("Connection was terminated abruptly") el worker TERMINA él mismo:
#           el backend Rust detecta el proceso muerto y respawnea un worker
#           sano, auto-recuperando el control en segundos.
# POR QUÉ: En iOS 26 el canal Indigo HID se degrada con el tiempo (queda
#           wedged por capturas colgadas o concurrencia) y las capturas
#           fallidas servían frames obsoletos en caché (< 200L).
# ============================================================================
import asyncio
import contextlib
import io
import json
import os
import sys
from pathlib import Path

from PIL import Image

from pymobiledevice3.remote.userspace_tunnel import establish_userspace_rsd
from pymobiledevice3.remote.core_device.screen_capture_service import (
    ScreenCaptureService,
)
from pymobiledevice3.remote.core_device.hid_service import (
    DIGITIZER_EDGE_BOTTOM,
    DIGITIZER_EDGE_LEFT,
    HID_BUTTON_STATE_DOWN,
    HID_BUTTON_STATE_UP,
    IndigoHIDService,
)
from pymobiledevice3.remote.core_device.pasteboard_service import (
    GENERAL_PASTEBOARD,
    PasteboardService,
    text_item,
)

# (usage_page, usage_code, hold_segundos). Hold largo en lock para que iOS
# no lo descarte como ruido de rebote.
BUTTONS = {
    "home": (0x0C, 0x40, 0.05),
    "lock": (0x0C, 0x30, 0.50),
    "volume-up": (0x0C, 0xE9, 0.05),
    "volume-down": (0x0C, 0xEA, 0.05),
    "mute": (0x0C, 0xE2, 0.05),
}

# Marcas de canal RemoteXPC muerto: el worker se auto-termina para que Rust
# lo respawnee (un worker fresco vuelve a responder HID correctamente).
TERMINATED_MARKERS = ("terminated", "channel closed", "not connected")
CAPTURE_TIMEOUT = 10.0


def emit(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


async def press_btn(hid, name):
    page, code, hold = BUTTONS[name]
    await hid.send_button(page, code, HID_BUTTON_STATE_DOWN)
    await asyncio.sleep(hold)
    await hid.send_button(page, code, HID_BUTTON_STATE_UP)
    await asyncio.sleep(0.1)


async def do_hid(req, hid):
    cmd = req.get("cmd")
    if cmd == "tap":
        await hid.tap(float(req["x"]), float(req["y"]), hold=0.04)
    elif cmd == "drag":
        dur = max(0.08, min(1.2, float(req.get("dur", 0.22))))
        await hid.drag(
            float(req["x1"]),
            float(req["y1"]),
            float(req["x2"]),
            float(req["y2"]),
            steps=14,
            duration=dur,
        )
    elif cmd == "button":
        name = req.get("name", "")
        if name in BUTTONS:
            await press_btn(hid, name)
        elif name == "back":
            await hid.drag(
                0.01, 0.5, 0.65, 0.5, steps=12, duration=0.20, edge=DIGITIZER_EDGE_LEFT
            )
        elif name == "recents":
            await hid.drag(
                0.5,
                0.99,
                0.5,
                0.58,
                steps=16,
                duration=0.32,
                edge=DIGITIZER_EDGE_BOTTOM,
            )
        else:
            raise ValueError(f"Botón iOS no soportado: {name}")


async def run_one(req, cap, did, hid, rsd, cap_lock, hid_lock):
    rid = req.get("id", 0)
    cmd = req.get("cmd", "")
    try:
        if cmd == "frame":
            async with cap_lock:
                out = Path(req["out"])
                # Timeout duro: una captura colgada no debe bloquear el canal.
                resp = await asyncio.wait_for(
                    cap.capture_screenshot(display_unique_id=did), CAPTURE_TIMEOUT
                )
                data = resp["image"]
                w, h = 1179, 2556
                if len(data) >= 24 and data[:8] == b"\x89PNG\r\n\x1a\n":
                    w = int.from_bytes(data[16:20], "big") or w
                    h = int.from_bytes(data[20:24], "big") or h
                # Comprime a JPEG ligero (~45 KB) para decodificación instantánea en WebView2.
                if req.get("jpeg"):
                    im = Image.open(io.BytesIO(data)).convert("RGB")
                    if im.width > 540:
                        im = im.resize(
                            (540, max(1, int(im.height * 540 / im.width))),
                            Image.BILINEAR,
                        )
                    buf = io.BytesIO()
                    im.save(buf, format="JPEG", quality=72, optimize=False)
                    out.write_bytes(buf.getvalue())
                    emit(
                        {
                            "id": rid,
                            "ok": True,
                            "w": w,
                            "h": h,
                            "bytes": buf.tell(),
                            "mime": "image/jpeg",
                        }
                    )
                else:
                    out.write_bytes(data)
                    emit(
                        {
                            "id": rid,
                            "ok": True,
                            "w": w,
                            "h": h,
                            "bytes": len(data),
                            "mime": "image/png",
                        }
                    )
            return
        async with hid_lock:
            if cmd == "type":
                async with PasteboardService(rsd) as pb:
                    await pb.write_items(
                        [text_item(str(req.get("text", "")))],
                        pasteboard=GENERAL_PASTEBOARD,
                    )
                emit({"id": rid, "ok": True})
            else:
                await do_hid(req, hid)
                emit({"id": rid, "ok": True})
    except Exception as exc:
        msg = str(exc)
        emit({"id": rid, "ok": False, "error": msg})
        low = msg.lower()
        if any(m in low for m in TERMINATED_MARKERS):
            # Canal RemoteXPC HID muerto: salir para que Rust respawnee un worker sano.
            emit({"id": 0, "ok": False, "error": "hid-channel-died"})
            sys.stdout.flush()
            os._exit(0)


async def main():
    rsd = await establish_userspace_rsd()
    hid = None
    try:
        async with ScreenCaptureService(rsd) as cap:
            # El canal Indigo (toques/botones) es opcional en el arranque:
            # si falla, las capturas siguen y Rust reinicia el worker.
            try:
                hid = IndigoHIDService(rsd)
                await hid.__aenter__()
            except Exception as exc:
                emit({"warn": f"IndigoHIDService no disponible: {exc}"})
            did = await cap.active_display_unique_id()
            cap_lock, hid_lock = asyncio.Lock(), asyncio.Lock()
            emit({"ready": True})
            loop = asyncio.get_running_loop()
            while True:
                line = await loop.run_in_executor(None, sys.stdin.readline)
                if not line:
                    break
                line = line.strip()
                if not line:
                    continue
                try:
                    req = json.loads(line)
                    asyncio.create_task(
                        run_one(req, cap, did, hid, rsd, cap_lock, hid_lock)
                    )
                except Exception as exc:
                    emit({"id": 0, "ok": False, "error": str(exc)})
    finally:
        if hid is not None:
            with contextlib.suppress(Exception):
                await hid.__aexit__(None, None, None)
        with contextlib.suppress(Exception):
            await rsd.close()


if __name__ == "__main__":
    asyncio.run(main())
