// ============================================================================
// ARCHIVO: server/ios_device.rs
// QUÉ HACE: Detección unificada de iPhone conectado por USB (`pymobiledevice3`),
//           telemetría real (batería, temperatura, almacenamiento, versión iOS),
//           listado de apps iOS, captura de pantalla PNG y toques HID.
// CÓMO FUNCIONA: Resuelve `pymobiledevice3.exe`, ejecuta comandos CoreDevice/
//           Lockdown con `CREATE_NO_WINDOW`, caché de telemetría (6s) y mutex
//           para evitar colisiones de captura USB.
// POR QUÉ: Hacer que cualquier iPhone USB aparezca automáticamente en el
//           selector principal, Dashboard, Apps y Proyección (< 200L).
// ============================================================================

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use super::paths::{captures_dir, silent_cmd};

struct CachedTelemetry { at: Instant, serial: String, payload: Value }
struct CachedScreen { at: Instant, dims: (u32, u32), bytes: Vec<u8> }
struct CachedList { at: Instant, items: Vec<Value> }

static TELEM_CACHE: OnceLock<Mutex<Option<CachedTelemetry>>> = OnceLock::new();
static DISK_CACHE: OnceLock<Mutex<Option<(Instant, Value)>>> = OnceLock::new();
static SCREEN_LOCK: OnceLock<Mutex<Option<CachedScreen>>> = OnceLock::new();
static LIST_CACHE: OnceLock<Mutex<Option<CachedList>>> = OnceLock::new();

/// Resuelve `pymobiledevice3.exe` (`~/.local/bin`, PATH o módulo Python).
pub fn resolve_pmd3() -> (String, Vec<String>) {
    if let Some(local_bin) = std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(r".local\bin\pymobiledevice3.exe")).filter(|p| p.is_file()) {
        return (local_bin.to_string_lossy().to_string(), vec![]);
    }
    if std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join("pymobiledevice3.exe").is_file())).unwrap_or(false) {
        return ("pymobiledevice3.exe".into(), vec![]);
    }
    ("python".into(), vec!["-m".into(), "pymobiledevice3".into()])
}

/// Ejecuta `pymobiledevice3` en segundo plano sin ventana CMD.
pub async fn run_pmd3(args: &[&str], secs: u64) -> (bool, String, String) {
    let (prog, mut full) = resolve_pmd3();
    full.extend(args.iter().map(|s| s.to_string()));
    let mut cmd = silent_cmd(&prog);
    cmd.args(&full).kill_on_drop(true).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    match tokio::time::timeout(Duration::from_secs(secs), cmd.output()).await {
        Ok(Ok(out)) => (out.status.success(), String::from_utf8_lossy(&out.stdout).trim().into(), String::from_utf8_lossy(&out.stderr).trim().into()),
        Ok(Err(e)) => (false, String::new(), e.to_string()),
        Err(_) => (false, String::new(), format!("Timeout tras {secs}s")),
    }
}

pub fn is_ios_serial(serial: &str) -> bool {
    serial.starts_with("apple-") || serial.starts_with("airplay-")
}

/// Enumera los iPhone/iPad USB reales detectados por `usbmux list` (caché 15s si conectado, 3s si vacío).
pub async fn list_devices() -> Vec<Value> {
    let cache = LIST_CACHE.get_or_init(|| Mutex::new(None));
    {
        let g = cache.lock().await;
        if let Some(c) = g.as_ref() {
            let ttl = if c.items.is_empty() { Duration::from_secs(3) } else { Duration::from_secs(15) };
            if c.at.elapsed() < ttl { return c.items.clone(); }
        }
    }
    let (ok, out, _) = run_pmd3(&["usbmux", "list"], 8).await;
    if !ok { return vec![]; }
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&out) else { return vec![]; };
    let mut seen = Vec::new();
    let mut list = Vec::new();
    for item in arr {
        let Some(udid) = item["UniqueDeviceID"].as_str().filter(|s| !s.is_empty()) else { continue; };
        let serial = format!("apple-{udid}");
        if seen.contains(&serial) { continue; }
        seen.push(serial.clone());
        let name = item["DeviceName"].as_str().unwrap_or("iPhone");
        let ptype = item["ProductType"].as_str().unwrap_or("");
        let model = if ptype.is_empty() { name.to_string() } else { format!("{name} ({ptype})") };
        list.push(json!({
            "serial": serial, "state": "device", "model": model,
            "connectionType": item["ConnectionType"].as_str().unwrap_or("USB"),
            "platform": "ios", "connected": true,
        }));
    }
    *cache.lock().await = Some(CachedList { at: Instant::now(), items: list.clone() });
    list
}

/// Obtiene telemetría real de iPhone con caché de 45s (y disco cada 120s) para no saturar el USB.
pub async fn fetch_telemetry(serial: &str, base_model: &str, conn: &str) -> Value {
    let cache = TELEM_CACHE.get_or_init(|| Mutex::new(None));
    {
        let g = cache.lock().await;
        if let Some(c) = g.as_ref() {
            if c.serial == serial && c.at.elapsed() < Duration::from_secs(45) {
                return c.payload.clone();
            }
        }
    }
    let (_, usbmux_s, _) = run_pmd3(&["usbmux", "list"], 4).await;
    let (_, bat_s, _) = run_pmd3(&["diagnostics", "battery", "single"], 5).await;
    let disk = {
        let dg = DISK_CACHE.get_or_init(|| Mutex::new(None));
        let prev = dg.lock().await.as_ref().filter(|(t, _)| t.elapsed() < Duration::from_secs(120)).map(|(_, v)| v.clone());
        if let Some(v) = prev {
            v
        } else {
            let (_, disk_s, _) = run_pmd3(&["lockdown", "get", "com.apple.disk_usage"], 5).await;
            let parsed = serde_json::from_str::<Value>(&disk_s).unwrap_or(Value::Null);
            if !parsed.is_null() { *dg.lock().await = Some((Instant::now(), parsed.clone())); }
            parsed
        }
    };
    let usbmux = serde_json::from_str::<Value>(&usbmux_s).ok().and_then(|v| v.as_array()?.first().cloned()).unwrap_or(Value::Null);
    let bat = serde_json::from_str::<Value>(&bat_s).unwrap_or(Value::Null);

    let ios_ver = usbmux["ProductVersion"].as_str().map(|v| format!("iOS {v}")).unwrap_or_else(|| "iOS".into());
    let total_b = disk["TotalDataCapacity"].as_u64().or_else(|| disk["TotalDiskCapacity"].as_u64()).filter(|&v| v > 0);
    let avail_b = disk["AmountDataAvailable"].as_u64();
    let used_b = total_b.zip(avail_b).and_then(|(t, a)| t.checked_sub(a));
    let gb = |b: u64| ((b as f64 / 1_000_000_000.0) * 10.0).round() / 10.0;
    let temp = bat["Temperature"].as_i64().map(|t| format!("{:.1}", t as f64 / 100.0));
    let (w, h) = SCREEN_LOCK.get_or_init(|| Mutex::new(None)).lock().await.as_ref().map(|c| c.dims).unwrap_or((1179, 2556));

    let mut sample = json!({
        "serial": serial, "model": base_model, "connectionType": conn, "state": "device",
        "connected": true, "platform": "ios", "androidVersion": ios_ver,
        "resolution": format!("{w} × {h}"),
        "storage": total_b.map(|b| format!("{:.1} GB", gb(b))),
        "storageUsedGB": used_b.map(gb), "storageFreeGB": avail_b.map(gb),
        "storageUsagePercent": used_b.zip(total_b).map(|(u, t)| (100.0 * u as f64 / t as f64).round() as u8),
        "battery": bat["CurrentCapacity"].as_u64(), "isCharging": bat["IsCharging"].as_bool(),
        "temperature": temp, "batteryVoltageMv": bat["Voltage"].as_u64(),
    });
    if let Some(obj) = sample.as_object_mut() { obj.retain(|_, v| !v.is_null()); }
    *cache.lock().await = Some(CachedTelemetry { at: Instant::now(), serial: serial.into(), payload: sample.clone() });
    sample
}

/// Captura PNG real del iPhone conectado por USB (`developer core-device screen-capture`).
pub async fn capture_screen_png() -> Option<Vec<u8>> {
    let lock = SCREEN_LOCK.get_or_init(|| Mutex::new(None));
    let mut cached = lock.lock().await;
    if let Some(prev) = cached.as_ref() {
        if prev.at.elapsed() < Duration::from_millis(1200) && !prev.bytes.is_empty() {
            return Some(prev.bytes.clone());
        }
    }
    let file = captures_dir().join("iphone_stream_live.png");
    let path_s = file.to_string_lossy().to_string();
    let (mut ok, _, err) = run_pmd3(&["developer", "core-device", "screen-capture", "screenshot", &path_s], 12).await;
    if !ok && (err.contains("Developer") || err.contains("Image") || err.contains("DDI") || err.contains("mount")) {
        let _ = run_pmd3(&["mounter", "auto-mount"], 10).await;
        (ok, _, _) = run_pmd3(&["developer", "core-device", "screen-capture", "screenshot", &path_s], 12).await;
    }
    if !ok { return cached.as_ref().map(|c| c.bytes.clone()); }
    let bytes = tokio::fs::read(&file).await.ok()?;
    let mut dims = cached.as_ref().map(|c| c.dims).unwrap_or((1179, 2556));
    if bytes.len() >= 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        dims = (
            u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]).max(1),
            u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]).max(1),
        );
    }
    *cached = Some(CachedScreen { at: Instant::now(), dims, bytes: bytes.clone() });
    Some(bytes)
}

/// Lista aplicaciones de usuario instaladas en el iPhone en formato compatible con AppsView.
pub async fn list_apps() -> Value {
    let (ok, out, err) = run_pmd3(&["apps", "list", "-t", "User"], 15).await;
    if !ok { return json!({ "success": false, "error": err, "apps": [] }); }
    let Ok(map) = serde_json::from_str::<HashMap<String, Value>>(&out) else {
        return json!({ "success": false, "error": "Formato iOS apps inesperado", "apps": [] });
    };
    let mut apps: Vec<Value> = map.into_iter().map(|(bid, info)| {
        let name = info["CFBundleDisplayName"].as_str().or_else(|| info["CFBundleName"].as_str()).unwrap_or(&bid);
        let ver = info["CFBundleShortVersionString"].as_str().unwrap_or("");
        json!({
            "packageName": bid, "name": name, "versionName": ver,
            "isSystem": false, "isEnabled": true, "safeToRemove": false,
        })
    }).collect();
    apps.sort_by(|a, b| a["name"].as_str().unwrap_or("").cmp(b["name"].as_str().unwrap_or("")));
    json!({ "success": true, "apps": apps, "total": apps.len() })
}
