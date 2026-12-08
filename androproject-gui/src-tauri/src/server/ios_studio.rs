// ============================================================================
// ARCHIVO: server/ios_studio.rs
// QUÉ HACE: API nativa Rust `GET/POST /api/ios-studio` que integra de forma
//           completa los 3 motores iOS reales en Windows:
//           1) iPhone USB (`pymobiledevice3` iOS 17+/26 CoreDevice: status,
//              apps, install --streaming, launch, screenshot, ui, tap, crashes, syslog)
//           2) AirPlay en vivo (`uxplay-windows.exe` con nombre configurable)
//           3) Emulador virtual `vphone-windows` (delegado en `ios_vphone.rs`).
// CÓMO FUNCIONA: Resuelve `pymobiledevice3.exe` en `%USERPROFILE%\.local\bin`
//           o PATH (respaldo `python -m pymobiledevice3`), monta DDI y ejecuta
//           todos los subprocesos con `CREATE_NO_WINDOW` y timeouts seguros.
// POR QUÉ: Unificar el flujo completo iOS físico + virtual en ANDRO-IOS (< 200L).
// ============================================================================

use axum::Json;
use serde_json::{json, Value};
use std::path::PathBuf;

use super::ios_device::run_pmd3;
use super::paths::captures_dir;

/// `GET /api/ios-studio` — Estado rápido y real de los 3 motores iOS.
pub async fn get_status() -> Json<Value> {
    let ((pmd3_ok, usbmux_out, _), airplay, devtools) = tokio::join!(
        run_pmd3(&["usbmux", "list"], 8),
        super::airplay_process::status(),
        super::ios_devtools::status(),
    );
    let vphone = super::ios_vphone::status();

    let iphone = if pmd3_ok {
        if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&usbmux_out) {
            if let Some(first) = arr.first() {
                json!({
                    "connected": true,
                    "name": first["DeviceName"].as_str().unwrap_or("iPhone"),
                    "productType": first["ProductType"].as_str().unwrap_or(""),
                    "iosVersion": first["ProductVersion"].as_str().unwrap_or(""),
                    "udid": first["UniqueDeviceID"].as_str().unwrap_or(""),
                })
            } else { json!({ "connected": false }) }
        } else { json!({ "connected": false }) }
    } else {
        json!({ "connected": false })
    };

    Json(json!({
        "success": true,
        "pymobiledevice3": pmd3_ok,
        "iphone": iphone,
        "airplay": airplay,
        "vphone": vphone,
        "devtools": devtools
    }))
}

/// `POST /api/ios-studio` — Despacha acciones completas hacia `usb`, `airplay` o `vphone`.
pub async fn post_action(Json(body): Json<Value>) -> Json<Value> {
    let engine = body["engine"].as_str().unwrap_or("").trim();
    let action = body["action"].as_str().unwrap_or("").trim();
    match engine {
        "airplay" => {
            let name = body["serverName"].as_str().map(str::trim).filter(|s| !s.is_empty());
            Json(super::airplay_process::action_named(action, name).await)
        }
        "usb" => Json(handle_usb(action, &body).await),
        "vphone" => Json(super::ios_vphone::handle(action, &body).await),
        _ => Json(json!({ "success": false, "error": format!("Motor iOS no válido: {engine}") })),
    }
}

async fn handle_usb(action: &str, body: &Value) -> Value {
    match action {
        "status" => {
            let (ok1, u, e1) = run_pmd3(&["usbmux", "list"], 8).await;
            let (_, dev, _) = run_pmd3(&["amfi", "developer-mode-status"], 6).await;
            let (_, mnt, _) = run_pmd3(&["mounter", "auto-mount"], 12).await;
            json!({ "success": ok1, "output": format!("{u}\nDeveloperMode: {dev}\nDDI: {mnt}").trim(), "error": e1 })
        }
        "apps" => {
            let (ok, out, err) = run_pmd3(&["apps", "list", "-t", "User"], 25).await;
            json!({ "success": ok, "output": out.chars().take(6000).collect::<String>(), "error": err })
        }
        "install" => {
            let ipa = body["ipaPath"].as_str().unwrap_or("").trim();
            if ipa.is_empty() || !PathBuf::from(ipa).is_file() {
                return json!({ "success": false, "error": "Ruta de archivo .ipa no encontrada" });
            }
            let (ok, out, err) = run_pmd3(&["apps", "install", "--streaming", ipa], 150).await;
            json!({ "success": ok, "output": out, "error": err })
        }
        "launch" => {
            let bid = body["bundleId"].as_str().unwrap_or("dev.nanoai.nanoai.VRUYRT4G32").trim();
            if bid.is_empty() || !bid.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
                return json!({ "success": false, "error": "Bundle ID inválido" });
            }
            let _ = run_pmd3(&["mounter", "auto-mount"], 10).await;
            let (ok, out, err) = run_pmd3(&["developer", "core-device", "launch-application", bid], 20).await;
            json!({ "success": ok, "output": out, "error": err })
        }
        "screenshot" => {
            let out_file = captures_dir().join("iphone_usb_capture.png").to_string_lossy().to_string();
            let _ = run_pmd3(&["mounter", "auto-mount"], 10).await;
            let (ok, out, err) = run_pmd3(&["developer", "core-device", "screen-capture", "screenshot", &out_file], 20).await;
            json!({ "success": ok, "path": out_file, "output": if out.is_empty() { format!("Captura guardada en {out_file}") } else { out }, "error": err })
        }
        "ui" => {
            let _ = run_pmd3(&["mounter", "auto-mount"], 10).await;
            let (ok, out, err) = run_pmd3(&["developer", "accessibility", "list-items"], 20).await;
            json!({ "success": ok, "output": out.chars().take(6000).collect::<String>(), "error": err })
        }
        "tap" => {
            // El CLI `hid tap` del fork puede fallar en silencio (exit 0 con
            // ConnectionTerminatedError): se usa el worker vivo con verificación real.
            let x = body["x"].as_str().unwrap_or("0.5").trim().parse::<f64>().unwrap_or(0.5);
            let y = body["y"].as_str().unwrap_or("0.5").trim().parse::<f64>().unwrap_or(0.5);
            let (ok, err) = super::ios_live_session::tap_norm(x, y).await;
            json!({ "success": ok, "output": if ok { format!("Toque HID enviado a ({x}, {y})") } else { String::new() }, "error": err })
        }
        "crashes" => {
            let out_dir = captures_dir().join("ios_crashes");
            let _ = std::fs::create_dir_all(&out_dir);
            let out_s = out_dir.to_string_lossy().to_string();
            let filter = body["match"].as_str().unwrap_or("Runner").trim();
            let (ok, out, err) = run_pmd3(&["crash", "pull", &out_s, "--match", filter], 25).await;
            json!({ "success": ok, "output": format!("Reportes .ips en {out_s}\n{out}").trim(), "error": err })
        }
        "clear_crashes" => {
            let (ok, out, err) = run_pmd3(&["crash", "clear"], 15).await;
            json!({ "success": ok, "output": if out.is_empty() { "Reportes de fallos limpiados en el iPhone".into() } else { out }, "error": err })
        }
        "syslog" => {
            // Captura acotada de 4s del syslog en vivo sin colgar la petición HTTP.
            let (_, out, err) = run_pmd3(&["syslog", "live"], 4).await;
            let sample: String = out.lines().rev().take(60).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
            json!({ "success": !sample.is_empty(), "output": if sample.is_empty() { "Sin líneas recientes en syslog (4s)".into() } else { sample }, "error": err })
        }
        "tabs" => super::ios_devtools::tabs().await,
        "cdp_start" => super::ios_devtools::cdp_action(true).await,
        "cdp_stop" => super::ios_devtools::cdp_action(false).await,
        "gps_set" => super::ios_devtools::gps_set(body["lat"].as_str().unwrap_or(""), body["lon"].as_str().unwrap_or("")).await,
        "gps_clear" => super::ios_devtools::gps_clear().await,
        _ => json!({ "success": false, "error": format!("Acción USB iOS no soportada: {action}") }),
    }
}
