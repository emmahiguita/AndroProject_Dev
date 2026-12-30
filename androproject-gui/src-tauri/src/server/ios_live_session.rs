// ============================================================================
// ARCHIVO: server/ios_live_session.rs
// QUÉ HACE: Sesión persistente no bloqueante CoreDevice USB (`ios_worker.py`)
//           con single-flight anti-cola para capturas JPEG y multiplexación
//           por `id` para toques, arrastres, botones físicos y texto HID.
// CÓMO FUNCIONA: Separa `stdin`, tarea lectora `stdout` (`HashMap<u64, oneshot>`)
//           y compuerta `FRAME_GATE` para que nunca se apilen capturas en cola.
// POR QUÉ: Eliminar picos de lag de 31s por cola y responder HID en <100ms (< 200L).
// ============================================================================

use serde_json::{json, Value};
use std::{collections::HashMap, path::PathBuf, process::Stdio, sync::{atomic::{AtomicU32, AtomicU64, Ordering}, Arc, OnceLock}, time::{Duration, Instant}};
use tokio::{io::{AsyncBufReadExt, AsyncWriteExt, BufReader}, process::{Child, ChildStdin}, sync::{oneshot, Mutex}};

use super::paths::{captures_dir, silent_cmd};

const WORKER_SCRIPT: &str = include_str!("ios_worker.py");
type PendingMap = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;

struct LiveWorker { child: Mutex<Child>, stdin: Mutex<ChildStdin>, pending: PendingMap }

static WORKER: OnceLock<Mutex<Option<Arc<LiveWorker>>>> = OnceLock::new();
static FRAME_GATE: OnceLock<Mutex<Option<(Instant, Vec<u8>)>>> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static LAST_W: AtomicU32 = AtomicU32::new(1179);
static LAST_H: AtomicU32 = AtomicU32::new(2556);

fn log_diag(msg: &str) {
    use std::io::Write;
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(captures_dir().join("ios_live.log")) {
        let _ = writeln!(f, "[{ts}] {msg}");
    }
}

fn worker_slot() -> &'static Mutex<Option<Arc<LiveWorker>>> { WORKER.get_or_init(|| Mutex::new(None)) }

fn pmd3_python() -> String {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let rels = [r"AppData\Roaming\uv\tools\pymobiledevice3\Scripts\python.exe", r"AppData\Local\uv\tools\pymobiledevice3\Scripts\python.exe"];
    home.and_then(|h| rels.into_iter().map(|r| h.join(r)).find(|p| p.is_file())).map(|p| p.to_string_lossy().into()).unwrap_or_else(|| "python".into())
}

static DDI_GATE: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

async fn spawn_worker_once() -> Result<Arc<LiveWorker>, String> {
    let mut cmd = silent_cmd(pmd3_python());
    cmd.args(["-u", "-c", WORKER_SCRIPT]).kill_on_drop(true).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("Error iniciando worker iOS: {e}"))?;
    let stdin = child.stdin.take().ok_or("Sin stdin en worker iOS")?;
    let mut stdout = BufReader::new(child.stdout.take().ok_or("Sin stdout en worker iOS")?);
    let mut ready = String::new();
    match tokio::time::timeout(Duration::from_secs(10), stdout.read_line(&mut ready)).await {
        Ok(Ok(n)) if n > 0 && ready.contains("\"ready\"") => log_diag("WORKER_READY CoreDevice USB"),
        _ => { log_diag("WORKER_START_TIMEOUT"); let _ = child.kill().await; return Err("Worker CoreDevice iOS no respondió".into()); }
    }
    let pending: PendingMap = Arc::new(Mutex::new(HashMap::new()));
    let pending_rx = Arc::clone(&pending);
    tokio::spawn(async move {
        let mut line = String::new();
        while matches!(stdout.read_line(&mut line).await, Ok(n) if n > 0) {
            if let Ok(val) = serde_json::from_str::<Value>(line.trim()) {
                if let (Some(w), Some(h)) = (val["w"].as_u64(), val["h"].as_u64()) { LAST_W.store(w.max(1) as u32, Ordering::Relaxed); LAST_H.store(h.max(1) as u32, Ordering::Relaxed); }
                if let Some(id) = val["id"].as_u64() { if let Some(tx) = pending_rx.lock().await.remove(&id) { let _ = tx.send(val); } }
            }
            line.clear();
        }
        pending_rx.lock().await.clear();
    });
    Ok(Arc::new(LiveWorker { child: Mutex::new(child), stdin: Mutex::new(stdin), pending }))
}

async fn ensure_worker() -> Result<Arc<LiveWorker>, String> {
    let mut slot = worker_slot().lock().await;
    if let Some(existing) = slot.as_ref() {
        if matches!(existing.child.lock().await.try_wait(), Ok(None)) { return Ok(Arc::clone(existing)); }
        *slot = None;
    }
    let w = match spawn_worker_once().await {
        Ok(w) => w,
        Err(e) => {
            let mut ddi = DDI_GATE.get_or_init(|| Mutex::new(None)).lock().await;
            if ddi.map(|t| t.elapsed() >= Duration::from_secs(60)).unwrap_or(true) {
                *ddi = Some(Instant::now());
                log_diag("AUTO_MOUNT_DDI");
                let _ = super::ios_device::run_pmd3(&["mounter", "auto-mount"], 25).await;
                spawn_worker_once().await?
            } else { return Err(e); }
        }
    };
    *slot = Some(Arc::clone(&w));
    Ok(w)
}

async fn request(mut payload: Value, secs: u64) -> Result<Value, String> {
    let w = ensure_worker().await?;
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    payload["id"] = json!(id);
    let (tx, rx) = oneshot::channel();
    w.pending.lock().await.insert(id, tx);
    let raw = format!("{}\n", payload);
    if w.stdin.lock().await.write_all(raw.as_bytes()).await.is_err() {
        w.pending.lock().await.remove(&id);
        *worker_slot().lock().await = None;
        return Err("Conexión USB con iPhone interrumpida".into());
    }
    match tokio::time::timeout(Duration::from_secs(secs), rx).await {
        Ok(Ok(val)) => { if val["ok"] != true { log_diag(&format!("CMD_ERR id={id} {}", val["error"].as_str().unwrap_or(""))); } Ok(val) }
        _ => {
            w.pending.lock().await.remove(&id);
            if let Some(old) = worker_slot().lock().await.take() { let _ = old.child.lock().await.kill().await; }
            log_diag(&format!("CMD_TIMEOUT_RESET id={id}"));
            Err("Timeout iPhone USB (sesión reiniciada)".into())
        }
    }
}

/// Captura frame JPEG ligero (~30 KB) con single-flight (nunca apila cola de capturas).
pub async fn capture_frame(force: bool) -> Option<Vec<u8>> {
    let mut cached = FRAME_GATE.get_or_init(|| Mutex::new(None)).lock().await;
    if !force {
        if let Some((at, bytes)) = cached.as_ref() {
            if at.elapsed() < Duration::from_millis(80) && !bytes.is_empty() { return Some(bytes.clone()); }
        }
    }
    let file = captures_dir().join("iphone_stream_live.jpg");
    let val = request(json!({"cmd": "frame", "out": file.to_string_lossy(), "jpeg": true}), 12).await.ok()?;
    if val["ok"] != true {
        return cached.as_ref().filter(|(at, _)| at.elapsed() < Duration::from_secs(10)).map(|(_, b)| b.clone());
    }
    let bytes = tokio::fs::read(&file).await.ok()?;
    *cached = Some((Instant::now(), bytes.clone()));
    Some(bytes)
}

async fn send_hid(p: Value) -> (bool, String) {
    match request(p, 4).await { Ok(v) => (v["ok"] == true, v["error"].as_str().unwrap_or("").into()), Err(e) => (false, e) }
}

pub async fn tap(x_px: f64, y_px: f64) -> (bool, String) {
    let (w, h) = (LAST_W.load(Ordering::Relaxed) as f64, LAST_H.load(Ordering::Relaxed) as f64);
    send_hid(json!({"cmd": "tap", "x": (x_px / w).clamp(0.0, 1.0), "y": (y_px / h).clamp(0.0, 1.0)})).await
}

/// Toque con coordenadas ya normalizadas 0..1 (paneles que no manejan píxeles).
pub async fn tap_norm(x: f64, y: f64) -> (bool, String) {
    send_hid(json!({"cmd": "tap", "x": x.clamp(0.0, 1.0), "y": y.clamp(0.0, 1.0)})).await
}

pub async fn swipe(x1: f64, y1: f64, x2: f64, y2: f64, dur_ms: u64) -> (bool, String) {
    let (w, h) = (LAST_W.load(Ordering::Relaxed) as f64, LAST_H.load(Ordering::Relaxed) as f64);
    send_hid(json!({"cmd": "drag", "x1": (x1 / w).clamp(0.0, 1.0), "y1": (y1 / h).clamp(0.0, 1.0), "x2": (x2 / w).clamp(0.0, 1.0), "y2": (y2 / h).clamp(0.0, 1.0), "dur": (dur_ms as f64 / 1000.0).clamp(0.1, 1.2)})).await }
pub async fn swipe_norm(x1: f64, y1: f64, x2: f64, y2: f64, dur_ms: u64) -> (bool, String) {
    send_hid(json!({"cmd": "drag", "x1": x1.clamp(0.0, 1.0), "y1": y1.clamp(0.0, 1.0), "x2": x2.clamp(0.0, 1.0), "y2": y2.clamp(0.0, 1.0), "dur": (dur_ms as f64 / 1000.0).clamp(0.08, 1.2)})).await }
pub async fn type_text(text: &str) -> (bool, String) { send_hid(json!({"cmd": "type", "text": text})).await }
pub fn last_dimensions() -> (u32, u32) { (LAST_W.load(Ordering::Relaxed), LAST_H.load(Ordering::Relaxed)) }

pub async fn keyevent(keycode: &str) -> (bool, String) {
    let btn = match keycode {
        "KEYCODE_HOME" | "3" => "home", "KEYCODE_BACK" | "4" => "back", "KEYCODE_APP_SWITCH" | "187" => "recents",
        "KEYCODE_POWER" | "KEYCODE_WAKEUP" | "KEYCODE_SLEEP" | "26" => "lock",
        "KEYCODE_VOLUME_UP" | "24" => "volume-up", "KEYCODE_VOLUME_DOWN" | "25" => "volume-down",
        "KEYCODE_VOLUME_MUTE" | "164" => "mute", _ => return (false, format!("Tecla iOS no mapeada: {keycode}")),
    };
    send_hid(json!({"cmd": "button", "name": btn})).await
}

/// Despacha acciones táctiles, teclas, captura y AirPlay para cualquier dispositivo iOS.
pub async fn dispatch_action(action: &str, body: &Value) -> Option<Value> {
    match action {
        "check_screen" => Some(json!({"success": true, "alive": super::airplay_process::status().await["status"]["running"].as_bool().unwrap_or(false), "sessions": []})),
        "open_screen" => { let mut r = super::airplay_process::action("start").await; if r["success"] == true { r["alive"] = json!(true); } Some(r) }
        "stop_screen" => { let mut r = super::airplay_process::action("stop").await; r["alive"] = json!(false); Some(r) }
        "screenshot" => {
            if let Some(bytes) = capture_frame(true).await {
                let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                let file = captures_dir().join(format!("screenshot_ios_{ts}.jpg"));
                if tokio::fs::write(&file, &bytes).await.is_ok() {
                    return Some(json!({"success": true, "size": bytes.len(), "path": file.to_string_lossy(), "message": format!("Captura iPhone guardada en {}", file.to_string_lossy())}));
                }
            }
            Some(json!({"success": false, "error": "No se pudo capturar pantalla iPhone USB"}))
        }
        "tap" | "input_tap" => { let (ok, err) = tap(body["x"].as_f64().unwrap_or(0.0), body["y"].as_f64().unwrap_or(0.0)).await; Some(json!({"success": ok, "error": err})) }
        "swipe" | "input_swipe" => {
            let dur = body["duration"].as_u64().unwrap_or(250).clamp(50, 3000);
            let (ok, err) = swipe(body["x1"].as_f64().unwrap_or(0.0), body["y1"].as_f64().unwrap_or(0.0), body["x2"].as_f64().unwrap_or(0.0), body["y2"].as_f64().unwrap_or(0.0), dur).await;
            Some(json!({"success": ok, "error": err}))
        }
        "keyevent" => { let (ok, err) = keyevent(body["keycode"].as_str().unwrap_or("")).await; Some(json!({"success": ok, "error": err})) }
        "input_text" => { let (ok, err) = send_hid(json!({"cmd": "type", "text": body["text"].as_str().unwrap_or("")})).await; Some(json!({"success": ok, "error": err})) }
        _ => None,
    }
}

/// Cierra limpiamente el worker persistente al salir de ANDRO-IOS.
pub async fn shutdown() {
    if let Some(w) = worker_slot().lock().await.take() { let _ = w.child.lock().await.kill().await; }
}
