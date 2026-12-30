// ============================================================================
// ARCHIVO: server/airplay_input.rs
// QUÉ HACE: Convierte la ventana de video AirPlay 60 FPS (`uxplay-windows.exe`)
//           en un controlador táctil y de teclado 100% interactivo del iPhone.
// CÓMO FUNCIONA: Instala hooks globales Win32 (`WH_MOUSE_LL`/`WH_KEYBOARD_LL`)
//           acotados al PID de UxPlay; mapea clic/arrastre/rueda/teclas en el
//           área de video 1:1 hacia `ios_live_session` (IndigoHIDService).
// POR QUÉ: Permitir manejar el iPhone al 100% directo sobre el stream AirPlay
//           sin perder los 60 FPS ni tocar la barra de título (< 200L).
// ============================================================================

#[cfg(target_os = "windows")]
mod win {
    use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering}, Mutex, OnceLock};
    use std::time::Instant;
    use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

    #[derive(Clone, Debug)]
    pub enum Cmd { Tap(f64, f64), Swipe(f64, f64, f64, f64, u64), Key(&'static str), Type(String) }

    #[repr(C)] #[derive(Clone, Copy)] struct Point { x: i32, y: i32 }
    #[repr(C)] #[derive(Clone, Copy)] struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
    #[repr(C)] struct MsHook { pt: Point, mouse_data: u32, _f: u32, _t: u32, _e: usize }
    #[repr(C)] struct KbHook { vk: u32, _s: u32, _f: u32, _t: u32, _e: usize }
    #[repr(C)] struct Msg { _h: isize, _m: u32, _w: usize, _l: isize, _t: u32, _p: Point }
    type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
    #[link(name = "user32")] extern "system" {
        fn SetWindowsHookExW(id: i32, p: HookProc, h: isize, t: u32) -> isize;
        fn UnhookWindowsHookEx(h: isize) -> i32; fn CallNextHookEx(h: isize, c: i32, w: usize, l: isize) -> isize;
        fn GetMessageW(m: *mut Msg, h: isize, a: u32, b: u32) -> i32; fn PostThreadMessageW(t: u32, m: u32, w: usize, l: isize) -> i32;
        fn WindowFromPoint(pt: Point) -> isize; fn GetForegroundWindow() -> isize; fn SetForegroundWindow(h: isize) -> i32;
        fn IsWindowVisible(h: isize) -> i32; fn GetWindowThreadProcessId(h: isize, p: *mut u32) -> u32;
        fn GetClientRect(h: isize, r: *mut Rect) -> i32; fn ScreenToClient(h: isize, p: *mut Point) -> i32;
        fn GetAsyncKeyState(vk: i32) -> i16; fn OpenClipboard(h: isize) -> i32; fn CloseClipboard() -> i32; fn GetClipboardData(f: u32) -> isize;
    }
    #[link(name = "kernel32")] extern "system" { fn GetCurrentThreadId() -> u32; fn GlobalLock(h: isize) -> *const u16; fn GlobalUnlock(h: isize) -> i32; }

    static TARGET_PID: AtomicU32 = AtomicU32::new(0);
    static THREAD_ID: AtomicU32 = AtomicU32::new(0);
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    static TX: OnceLock<Mutex<Option<UnboundedSender<Cmd>>>> = OnceLock::new();
    static DRAG: OnceLock<Mutex<Option<(isize, i32, i32, f64, f64, Instant)>>> = OnceLock::new();

    fn send(cmd: Cmd) {
        if let Some(guard) = TX.get() { if let Ok(g) = guard.lock() { if let Some(tx) = g.as_ref() { let _ = tx.send(cmd); } } }
    }

    fn is_target_hwnd(hwnd: isize) -> bool {
        let target = TARGET_PID.load(Ordering::Relaxed);
        if target == 0 || hwnd == 0 || unsafe { IsWindowVisible(hwnd) } == 0 { return false; }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        pid == target
    }

    /// Mapea punto de pantalla a coordenadas normalizadas (0..1) respetando aspect ratio del iPhone.
    fn hit_video(pt: Point) -> Option<(isize, f64, f64, i32, i32)> {
        let hwnd = unsafe { WindowFromPoint(pt) };
        if !is_target_hwnd(hwnd) { return None; }
        let mut rc = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        let mut cpt = pt;
        unsafe { if GetClientRect(hwnd, &mut rc) == 0 || ScreenToClient(hwnd, &mut cpt) == 0 { return None; } }
        let (cw, ch) = (rc.right - rc.left, rc.bottom - rc.top);
        if cw < 150 || ch < 150 || cpt.x < 0 || cpt.y < 0 || cpt.x >= cw || cpt.y >= ch { return None; }
        let (dw, dh) = super::super::ios_live_session::last_dimensions();
        let (cw_f, ch_f, dw_f, dh_f) = (cw as f64, ch as f64, dw.max(1) as f64, dh.max(1) as f64);
        let scale = (cw_f / dw_f).min(ch_f / dh_f);
        let (vw, vh) = (dw_f * scale, dh_f * scale);
        let (ox, oy) = ((cw_f - vw) * 0.5, (ch_f - vh) * 0.5);
        Some((hwnd, ((cpt.x as f64 - ox) / vw).clamp(0.0, 1.0), ((cpt.y as f64 - oy) / vh).clamp(0.0, 1.0), cpt.x, cpt.y))
    }

    fn read_clipboard() -> Option<String> {
        unsafe {
            if OpenClipboard(0) == 0 { return None; }
            let h = GetClipboardData(13); // CF_UNICODETEXT
            let text = if h != 0 {
                let ptr = GlobalLock(h);
                let res = if !ptr.is_null() {
                    let mut len = 0usize;
                    while *ptr.add(len) != 0 && len < 4096 { len += 1; }
                    Some(String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len)))
                } else { None };
                if !ptr.is_null() { GlobalUnlock(h); }
                res
            } else { None };
            CloseClipboard();
            text.filter(|s| !s.is_empty())
        }
    }

    unsafe extern "system" fn mouse_proc(code: i32, wparam: usize, lparam: isize) -> isize {
        if code >= 0 && ACTIVE.load(Ordering::Relaxed) {
            let ms = &*(lparam as *const MsHook);
            match wparam as u32 {
                0x0201 => if let Some((hwnd, nx, ny, cx, cy)) = hit_video(ms.pt) {
                    if GetForegroundWindow() != hwnd { SetForegroundWindow(hwnd); }
                    if let Ok(mut g) = DRAG.get_or_init(|| Mutex::new(None)).lock() {
                        *g = Some((hwnd, cx, cy, nx, ny, Instant::now()));
                    }
                    return 1;
                },
                0x0202 => {
                    let prev = DRAG.get_or_init(|| Mutex::new(None)).lock().ok().and_then(|mut g| g.take());
                    if let Some((_, x0, y0, nx0, ny0, t0)) = prev {
                        let (_, nx1, ny1, cx1, cy1) = hit_video(ms.pt).unwrap_or((0, nx0, ny0, x0, y0));
                        let dist = (((cx1 - x0).pow(2) + (cy1 - y0).pow(2)) as f64).sqrt();
                        if dist < 8.0 { send(Cmd::Tap(nx0, ny0)); } else {
                            send(Cmd::Swipe(nx0, ny0, nx1, ny1, (t0.elapsed().as_millis() as u64).clamp(80, 900)));
                        }
                        return 1;
                    }
                },
                0x020A => if let Some((_, nx, ny, _, _)) = hit_video(ms.pt) {
                    let delta = ((ms.mouse_data >> 16) as i16) as f64;
                    let step = if delta > 0.0 { 0.22 } else { -0.22 };
                    send(Cmd::Swipe(nx, ny, nx, (ny + step).clamp(0.02, 0.98), 110));
                    return 1;
                },
                0x0204 => if hit_video(ms.pt).is_some() { send(Cmd::Key("KEYCODE_BACK")); return 1; },
                0x0205 | 0x0208 => if hit_video(ms.pt).is_some() { return 1; },
                0x0207 => if hit_video(ms.pt).is_some() { send(Cmd::Key("KEYCODE_HOME")); return 1; },
                _ => {}
            }
        }
        CallNextHookEx(0, code, wparam, lparam)
    }

    unsafe extern "system" fn kb_proc(code: i32, wparam: usize, lparam: isize) -> isize {
        if code >= 0 && ACTIVE.load(Ordering::Relaxed) && (wparam == 0x0100 || wparam == 0x0104) {
            if is_target_hwnd(GetForegroundWindow()) {
                let kb = &*(lparam as *const KbHook);
                let ctrl = GetAsyncKeyState(0x11) < 0;
                let cmd = match kb.vk {
                    0x1B | 0x24 => Some(Cmd::Key("KEYCODE_HOME")), 0xA6 | 0x70 => Some(Cmd::Key("KEYCODE_BACK")),
                    0x71 => Some(Cmd::Key("KEYCODE_APP_SWITCH")), 0x72 | 0x23 => Some(Cmd::Key("KEYCODE_POWER")),
                    0x73 => Some(Cmd::Swipe(0.85, 0.02, 0.85, 0.45, 180)), 0x74 => Some(Cmd::Swipe(0.45, 0.02, 0.45, 0.65, 200)),
                    0x26 | 0x21 => Some(Cmd::Swipe(0.5, 0.35, 0.5, 0.72, 160)), 0x28 | 0x22 => Some(Cmd::Swipe(0.5, 0.72, 0.5, 0.35, 160)),
                    0x25 => Some(Cmd::Swipe(0.15, 0.5, 0.85, 0.5, 160)), 0x27 => Some(Cmd::Swipe(0.85, 0.5, 0.15, 0.5, 160)),
                    0xAF => Some(Cmd::Key("KEYCODE_VOLUME_UP")), 0xAE => Some(Cmd::Key("KEYCODE_VOLUME_DOWN")),
                    0x56 if ctrl => read_clipboard().map(Cmd::Type), _ => None,
                };
                if let Some(c) = cmd { send(c); return 1; }
            }
        }
        CallNextHookEx(0, code, wparam, lparam)
    }

    /// Inicia el puente de control táctil/teclado sobre la ventana AirPlay (`uxplay-windows.exe`).
    pub fn start(pid: u32) {
        stop();
        let (tx, mut rx) = unbounded_channel::<Cmd>();
        if let Ok(mut g) = TX.get_or_init(|| Mutex::new(None)).lock() { *g = Some(tx); }
        TARGET_PID.store(pid, Ordering::SeqCst);
        ACTIVE.store(true, Ordering::SeqCst);
        tokio::spawn(async move {
            while let Some(cmd) = rx.recv().await {
                match cmd {
                    Cmd::Tap(x, y) => { let _ = super::super::ios_live_session::tap_norm(x, y).await; }
                    Cmd::Swipe(x1, y1, x2, y2, d) => { let _ = super::super::ios_live_session::swipe_norm(x1, y1, x2, y2, d).await; }
                    Cmd::Key(k) => { let _ = super::super::ios_live_session::keyevent(k).await; }
                    Cmd::Type(t) => { let _ = super::super::ios_live_session::type_text(&t).await; }
                }
            }
        });
        std::thread::spawn(|| unsafe {
            THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
            let hm = SetWindowsHookExW(14, mouse_proc, 0, 0);
            let hk = SetWindowsHookExW(13, kb_proc, 0, 0);
            let mut msg = Msg { _h: 0, _m: 0, _w: 0, _l: 0, _t: 0, _p: Point { x: 0, y: 0 } };
            while ACTIVE.load(Ordering::Relaxed) && GetMessageW(&mut msg, 0, 0, 0) > 0 {}
            if hm != 0 { UnhookWindowsHookEx(hm); }
            if hk != 0 { UnhookWindowsHookEx(hk); }
            THREAD_ID.store(0, Ordering::SeqCst);
        });
    }

    /// Detiene los hooks Win32 y libera el canal de entrada AirPlay.
    pub fn stop() {
        ACTIVE.store(false, Ordering::SeqCst);
        TARGET_PID.store(0, Ordering::SeqCst);
        let tid = THREAD_ID.swap(0, Ordering::SeqCst);
        if tid != 0 { unsafe { PostThreadMessageW(tid, 0x0012, 0, 0); } }
        if let Some(g) = TX.get() { if let Ok(mut guard) = g.lock() { *guard = None; } }
    }
}

#[cfg(target_os = "windows")]
pub use win::{start, stop};
#[cfg(not(target_os = "windows"))]
pub fn start(_pid: u32) {}
#[cfg(not(target_os = "windows"))]
pub fn stop() {}
