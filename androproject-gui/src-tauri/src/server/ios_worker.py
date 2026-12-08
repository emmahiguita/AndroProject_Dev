# ============================================================================
# ARCHIVO: server/ios_worker.py
# QUÉ HACE: Worker concurrente CoreDevice USB (`pymobiledevice3`) que ejecuta
#           capturas PNG y eventos táctiles HID (tap, drag, botones, texto)
#           en canales separados sin que las capturas bloqueen jamás los toques.
# CÓMO FUNCIONA: Mantiene un único túnel userspace RSD + ScreenCaptureService +
#           IndigoHIDService; despacha cada comando JSON con `asyncio.create_task`
#           y correlaciona respuestas por `id` en stdout.
# POR QUÉ: Lograr respuesta táctil exacta e instantánea (<150ms) en vivo (< 200L).
# ============================================================================
import asyncio
import io
import json
import sys
from pathlib import Path
from PIL import Image
from pymobiledevice3.remote.userspace_tunnel import establish_userspace_rsd
from pymobiledevice3.remote.core_device.screen_capture_service import ScreenCaptureService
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

BUTTONS = {
    "home": (0x0C, 0x40),
    "lock": (0x0C, 0x30),
    "volume-up": (0x0C, 0xE9),
    "volume-down": (0x0C, 0xEA),
    "mute": (0x0C, 0xE2),
}


def emit(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


async def press_btn(hid, name):
    page, code = BUTTONS[name]
    await hid.send_button(page, code, HID_BUTTON_STATE_DOWN)
    await asyncio.sleep(0.05)
    await hid.send_button(page, code, HID_BUTTON_STATE_UP)


async def run_one(req, cap, did, hid, rsd, cap_lock, hid_lock):
    rid = req.get("id", 0)
    cmd = req.get("cmd", "")
    try:
        if cmd == "frame":
            async with cap_lock:
                out = Path(req["out"])
                resp = await cap.capture_screenshot(display_unique_id=did)
                data = resp["image"]
                w, h = 1179, 2556
                if len(data) >= 24 and data[:8] == b"\x89PNG\r\n\x1a\n":
                    w = int.from_bytes(data[16:20], "big") or w
                    h = int.from_bytes(data[20:24], "big") or h
                # Comprime a JPEG ligero (~45 KB) para decodificación instantánea en WebView2.
                if req.get("jpeg"):
                    im = Image.open(io.BytesIO(data)).convert("RGB")
                    if im.width > 540:
                        im = im.resize((540, max(1, int(im.height * 540 / im.width))), Image.BILINEAR)
                    buf = io.BytesIO()
                    im.save(buf, format="JPEG", quality=72, optimize=False)
                    out.write_bytes(buf.getvalue())
                    emit({"id": rid, "ok": True, "w": w, "h": h, "bytes": buf.tell(), "mime": "image/jpeg"})
                else:
                    out.write_bytes(data)
                    emit({"id": rid, "ok": True, "w": w, "h": h, "bytes": len(data), "mime": "image/png"})
                return
        async with hid_lock:
            if cmd == "tap":
                await hid.tap(float(req["x"]), float(req["y"]), hold=0.04)
                emit({"id": rid, "ok": True})
            elif cmd == "drag":
                dur = max(0.08, min(1.2, float(req.get("dur", 0.22))))
                await hid.drag(
                    float(req["x1"]), float(req["y1"]),
                    float(req["x2"]), float(req["y2"]),
                    steps=14, duration=dur,
                )
                emit({"id": rid, "ok": True})
            elif cmd == "button":
                name = req.get("name", "")
                if name == "back":
                    await hid.drag(0.01, 0.5, 0.65, 0.5, steps=12, duration=0.20, edge=DIGITIZER_EDGE_LEFT)
                    emit({"id": rid, "ok": True})
                elif name == "recents":
                    await hid.drag(0.5, 0.99, 0.5, 0.58, steps=16, duration=0.32, edge=DIGITIZER_EDGE_BOTTOM)
                    emit({"id": rid, "ok": True})
                elif name in BUTTONS:
                    await press_btn(hid, name)
                    emit({"id": rid, "ok": True})
                else:
                    emit({"id": rid, "ok": False, "error": f"Botón iOS no soportado: {name}"})
            elif cmd == "type":
                async with PasteboardService(rsd) as pb:
                    await pb.write_items([text_item(str(req.get("text", "")))], pasteboard=GENERAL_PASTEBOARD)
                emit({"id": rid, "ok": True})
            else:
                emit({"id": rid, "ok": False, "error": f"Comando desconocido: {cmd}"})
    except Exception as exc:
        emit({"id": rid, "ok": False, "error": str(exc)})


async def main():
    rsd = await establish_userspace_rsd()
    try:
        async with ScreenCaptureService(rsd) as cap, IndigoHIDService(rsd) as hid:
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
                    asyncio.create_task(run_one(req, cap, did, hid, rsd, cap_lock, hid_lock))
                except Exception as exc:
                    emit({"id": 0, "ok": False, "error": str(exc)})
    finally:
        await rsd.close()


if __name__ == "__main__":
    asyncio.run(main())
