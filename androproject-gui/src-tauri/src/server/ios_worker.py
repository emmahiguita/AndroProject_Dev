# ============================================================================
# ARCHIVO: server/ios_worker.py
# QUÉ HACE: Worker concurrente CoreDevice USB (pymobiledevice3) para iOS 26:
#           capturas JPEG rápidas y toques/arrastres/botones/texto HID.
# CÓMO FUNCIONA: Túnel RSD persistente con locks separados para video e HID,
#           reintento limpio ante captura en curso (25003) y salida automática
#           si muere el canal RemoteXPC para que Rust lo recupere.
# POR QUÉ: Reducir al mínimo la latencia USB y mantener sincronía real (< 200L).
# ============================================================================
import asyncio
import contextlib
import io
import json
import os
import sys
from pathlib import Path

from PIL import Image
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
from pymobiledevice3.remote.core_device.screen_capture_service import ScreenCaptureService
from pymobiledevice3.remote.userspace_tunnel import establish_userspace_rsd

# (usage_page, usage_code, hold_segundos). Hold corto para respuesta inmediata.
BUTTONS = {
    "home": (0x0C, 0x40, 0.02),
    "lock": (0x0C, 0x30, 0.40),
    "volume-up": (0x0C, 0xE9, 0.02),
    "volume-down": (0x0C, 0xEA, 0.02),
    "mute": (0x0C, 0xE2, 0.02),
}

TERMINATED_MARKERS = ("terminated", "channel closed", "not connected")
CAPTURE_TIMEOUT = 4.5


def emit(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


async def press_btn(hid, name):
    page, code, hold = BUTTONS[name]
    await hid.send_button(page, code, HID_BUTTON_STATE_DOWN)
    await asyncio.sleep(hold)
    await hid.send_button(page, code, HID_BUTTON_STATE_UP)
    await asyncio.sleep(0.02)


async def do_hid(req, hid):
    cmd = req.get("cmd")
    if cmd == "tap":
        await hid.tap(float(req["x"]), float(req["y"]), hold=0.02)
    elif cmd == "drag":
        dur = max(0.06, min(1.2, float(req.get("dur", 0.18))))
        await hid.drag(float(req["x1"]), float(req["y1"]), float(req["x2"]), float(req["y2"]), steps=12, duration=dur)
    elif cmd == "button":
        name = req.get("name", "")
        if name in BUTTONS:
            await press_btn(hid, name)
        elif name == "back":
            await hid.drag(0.01, 0.5, 0.65, 0.5, steps=10, duration=0.16, edge=DIGITIZER_EDGE_LEFT)
        elif name == "recents":
            await hid.drag(0.5, 0.99, 0.5, 0.58, steps=14, duration=0.26, edge=DIGITIZER_EDGE_BOTTOM)
        else:
            raise ValueError(f"Botón iOS no soportado: {name}")


async def grab_png(cap, did):
    try:
        return await asyncio.wait_for(cap.capture_screenshot(display_unique_id=did), CAPTURE_TIMEOUT)
    except Exception as exc:
        if "25003" in str(exc) or "already in progress" in str(exc).lower():
            await asyncio.sleep(0.15)
            return await asyncio.wait_for(cap.capture_screenshot(display_unique_id=did), CAPTURE_TIMEOUT)
        raise


def encode_frame(data, out, use_jpeg):
    w, h = 1179, 2556
    if len(data) >= 24 and data[:8] == b"\x89PNG\r\n\x1a\n":
        w = int.from_bytes(data[16:20], "big") or w
        h = int.from_bytes(data[20:24], "big") or h
    if not use_jpeg:
        out.write_bytes(data)
        return w, h, len(data), "image/png"
    im = Image.open(io.BytesIO(data)).convert("RGB")
    if im.width > 390:
        im = im.resize((390, max(1, int(im.height * 390 / im.width))), Image.NEAREST)
    buf = io.BytesIO()
    im.save(buf, format="JPEG", quality=58, optimize=False)
    out.write_bytes(buf.getvalue())
    return w, h, buf.tell(), "image/jpeg"


async def run_one(req, cap, did, hid, rsd, cap_lock, hid_lock):
    rid = req.get("id", 0)
    cmd = req.get("cmd", "")
    try:
        if cmd == "frame":
            async with cap_lock:
                resp = await grab_png(cap, did)
                w, h, nbytes, mime = await asyncio.to_thread(
                    encode_frame, resp["image"], Path(req["out"]), bool(req.get("jpeg"))
                )
                emit({"id": rid, "ok": True, "w": w, "h": h, "bytes": nbytes, "mime": mime})
            return
        async with hid_lock:
            if cmd == "type":
                async with PasteboardService(rsd) as pb:
                    await pb.write_items([text_item(str(req.get("text", "")))], pasteboard=GENERAL_PASTEBOARD)
                emit({"id": rid, "ok": True})
            else:
                await do_hid(req, hid)
                emit({"id": rid, "ok": True})
    except Exception as exc:
        msg = str(exc)
        emit({"id": rid, "ok": False, "error": msg})
        if any(m in msg.lower() for m in TERMINATED_MARKERS):
            emit({"id": 0, "ok": False, "error": "hid-channel-died"})
            sys.stdout.flush()
            os._exit(0)


async def main():
    rsd = await establish_userspace_rsd()
    hid = None
    try:
        async with ScreenCaptureService(rsd) as cap:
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
                    asyncio.create_task(run_one(json.loads(line), cap, did, hid, rsd, cap_lock, hid_lock))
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
