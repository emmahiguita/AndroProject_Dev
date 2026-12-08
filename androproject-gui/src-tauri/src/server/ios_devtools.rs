// ============================================================================
// ARCHIVO: server/ios_devtools.rs
// QUÉ HACE: Puente WebInspector (pestañas Safari/WKWebView y servidor CDP :9222)
//           y simulador de ubicación GPS por USB para iPhone real (`pymobiledevice3`).
// CÓMO FUNCIONA: Gestiona subprocesos persistentes (`webinspector cdp` y
//           `developer dvt simulate-location set`) con `CREATE_NO_WINDOW`,
//           validación temprana tras arranque y cierre determinista al salir.
// POR QUÉ: Habilita depuración WKWebView/JS en Chrome/MCP y pruebas de
//           geolocalización directa en iOS físico sin depender de macOS (< 200L).
// ============================================================================

use serde_json::{json, Value};
use std::{process::Stdio, sync::OnceLock, time::Duration};
use tokio::{process::Child, sync::Mutex};

use super::ios_device::{resolve_pmd3, run_pmd3};
use super::paths::silent_cmd;

type ProcSlot = OnceLock<Mutex<Option<Child>>>;

static CDP_PROC: ProcSlot = OnceLock::new();
static GPS_PROC: ProcSlot = OnceLock::new();
const CDP_URL: &str = "http://127.0.0.1:9222/";

async fn is_running(slot: &ProcSlot) -> bool {
    let mut guard = slot.get_or_init(|| Mutex::new(None)).lock().await;
    let alive = matches!(guard.as_mut().map(|c| c.try_wait()), Some(Ok(None)));
    if !alive { *guard = None; }
    alive
}

async fn stop_slot(slot: &ProcSlot) -> bool {
    let mut guard = slot.get_or_init(|| Mutex::new(None)).lock().await;
    if let Some(mut child) = guard.take() {
        let _ = child.kill().await;
        let _ = child.wait().await;
        return true;
    }
    false
}

/// Lanza un subproceso persistente de `pymobiledevice3` y verifica que siga vivo tras 450 ms.
async fn spawn_slot(slot: &ProcSlot, args: &[&str]) -> Result<(), String> {
    stop_slot(slot).await;
    let (prog, mut full) = resolve_pmd3();
    full.extend(args.iter().map(|s| s.to_string()));
    let mut cmd = silent_cmd(&prog);
    cmd.args(&full)
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("Error iniciando pymobiledevice3: {e}"))?;
    tokio::time::sleep(Duration::from_millis(450)).await;
    if let Ok(Some(st)) = child.try_wait() {
        let out = child.wait_with_output().await.ok();
        let err = out.map(|o| String::from_utf8_lossy(&o.stderr).trim().to_string()).unwrap_or_default();
        return Err(if err.is_empty() { format!("El proceso terminó pronto ({st})") } else { err });
    }
    *slot.get_or_init(|| Mutex::new(None)).lock().await = Some(child);
    Ok(())
}

/// Estado actual del puente CDP :9222 y de la simulación GPS USB.
pub async fn status() -> Value {
    json!({
        "cdpRunning": is_running(&CDP_PROC).await,
        "cdpUrl": CDP_URL,
        "gpsRunning": is_running(&GPS_PROC).await
    })
}

/// Lista las pestañas Safari y WKWebView inspeccionables abiertas en el iPhone USB.
pub async fn tabs() -> Value {
    let (ok, out, err) = run_pmd3(&["webinspector", "opened-tabs"], 15).await;
    let fallback = "Sin pestañas abiertas o Web Inspector desactivado en Ajustes > Safari > Avanzado.";
    json!({
        "success": ok,
        "output": if out.is_empty() { fallback.to_string() } else { out },
        "error": err
    })
}

/// Inicia o detiene el servidor CDP en `http://127.0.0.1:9222/` para Chrome / DevTools MCP.
pub async fn cdp_action(start: bool) -> Value {
    if !start {
        stop_slot(&CDP_PROC).await;
        return json!({ "success": true, "output": "Puente WebInspector CDP :9222 detenido", "devtools": status().await });
    }
    if is_running(&CDP_PROC).await {
        return json!({ "success": true, "output": format!("CDP ya activo en {CDP_URL}"), "devtools": status().await });
    }
    match spawn_slot(&CDP_PROC, &["webinspector", "cdp", "--host", "127.0.0.1", "--port", "9222"]).await {
        Ok(()) => json!({
            "success": true,
            "output": format!("Puente WebInspector CDP activo en {CDP_URL} (ábrelo en Chrome o conéctalo vía DevTools)"),
            "devtools": status().await
        }),
        Err(error) => json!({ "success": false, "error": error, "devtools": status().await }),
    }
}

/// Simula coordenadas GPS en el iPhone físico manteniendo la sesión DVT activa.
pub async fn gps_set(lat: &str, lon: &str) -> Value {
    let (lat_s, lon_s) = (lat.trim(), lon.trim());
    let valid = lat_s.parse::<f64>().ok().filter(|v| v.is_finite() && (-90.0..=90.0).contains(v)).is_some()
        && lon_s.parse::<f64>().ok().filter(|v| v.is_finite() && (-180.0..=180.0).contains(v)).is_some();
    if !valid {
        return json!({ "success": false, "error": "Coordenadas inválidas (lat [-90,90], lon [-180,180])" });
    }
    let _ = run_pmd3(&["mounter", "auto-mount"], 15).await;
    match spawn_slot(&GPS_PROC, &["developer", "dvt", "simulate-location", "set", "--", lat_s, lon_s]).await {
        Ok(()) => json!({
            "success": true,
            "output": format!("GPS USB simulado en {lat_s}, {lon_s} (sesión DVT activa hasta limpiar)"),
            "devtools": status().await
        }),
        Err(error) => json!({ "success": false, "error": error, "devtools": status().await }),
    }
}

/// Detiene la sesión de GPS simulado y restaura la ubicación real del iPhone.
pub async fn gps_clear() -> Value {
    stop_slot(&GPS_PROC).await;
    let (ok, out, err) = run_pmd3(&["developer", "dvt", "simulate-location", "clear"], 12).await;
    json!({
        "success": ok,
        "output": if out.is_empty() { "Simulación GPS restaurada a ubicación real".into() } else { out },
        "error": err,
        "devtools": status().await
    })
}

/// Cierra de forma determinista los procesos de CDP y GPS simulado al salir de la app.
pub async fn shutdown() {
    tokio::join!(stop_slot(&CDP_PROC), stop_slot(&GPS_PROC));
}
