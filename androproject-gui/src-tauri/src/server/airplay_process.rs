// ============================================================================
// ARCHIVO: server/airplay_process.rs
// QUÉ HACE: Gestiona el proceso receptor AirPlay 2 iniciado por ANDRO-IOS,
//           priorizando `uxplay-windows.exe` a 30 FPS estables con renderizado
//           hardware Direct3D 11 (`-fps 30 -vs d3d11videosink -vsync no -p 7000`).
// CÓMO FUNCIONA: Limpia instancias zombis/beacons previos en silencio, lanza
//           con `CREATE_NO_WINDOW` y garantiza parada determinista sin fugas.
// POR QUÉ: Proyectar iPhone a 60 FPS reales en Windows sin lags ni zombis (< 200L).
// ============================================================================

use serde_json::{json, Value};
use std::{path::PathBuf, process::Stdio, sync::OnceLock};
use tokio::{process::Child, sync::Mutex};
use super::paths::{home_dir, silent_cmd};

static RECEIVER: OnceLock<Mutex<Option<Child>>> = OnceLock::new();
static CUSTOM_NAME: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static CUSTOM_PIN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn sanitize_name(raw: &str) -> String {
    let safe: String = raw.split_whitespace().collect::<Vec<_>>().join("-");
    if safe.is_empty() { "ANDRO-IOS-PC".to_string() } else { safe }
}

/// Busca primero `uxplay-windows.exe` y como respaldo `AirPlayServer.exe`.
pub fn receiver_path() -> Option<(PathBuf, &'static str)> {
    let home = home_dir();
    let dev_airplay = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("bin").join("airplay");
    let dirs = [
        home.join("airplay"),
        home.join("Dashboard").join("bin").join("airplay"),
        dev_airplay,
    ];
    for bin in [("uxplay-windows.exe", "uxplay-windows"), ("AirPlayServer.exe", "AirPlayServer")] {
        for dir in &dirs {
            let p = dir.join(bin.0);
            if p.is_file() { return Some((p, bin.1)); }
        }
    }
    None
}

/// Elimina procesos huérfanos de UxPlay y su beacon BLE para evitar colisiones de puerto/mDNS.
async fn cleanup_stale_uxplay() {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = silent_cmd("taskkill");
        cmd.args(["/F", "/IM", "uxplay-windows.exe", "/IM", "uxplay-bluetooth-beacon.exe"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let _ = cmd.status().await;
    }
}

/// Devuelve estado del proceso AirPlay y el motor detectado (`uxplay-windows` o `AirPlayServer`).
pub async fn status() -> Value {
    let mut guard = RECEIVER.get_or_init(|| Mutex::new(None)).lock().await;
    let running = match guard.as_mut() {
        Some(child) => matches!(child.try_wait(), Ok(None)),
        None => false,
    };
    if !running { *guard = None; }
    let found = receiver_path();
    let available = found.is_some();
    let engine = found.map(|(_, e)| e).unwrap_or("none");
    let server_name = CUSTOM_NAME.get_or_init(|| Mutex::new(None)).lock().await.clone().unwrap_or_else(|| "ANDRO-IOS-PC".into());
    let pin = CUSTOM_PIN.get_or_init(|| Mutex::new(None)).lock().await.clone().unwrap_or_default();
    json!({
        "success": available,
        "error": if available { "" } else { "Receptor AirPlay no encontrado en la instalación" },
        "engine": engine,
        "status": {
            "running": running, "port": 7000, "serverName": server_name,
            "engine": engine, "bonjourActive": running, "pinRequired": !pin.is_empty(), "connectedClients": []
        }
    })
}

/// Inicia o detiene el receptor AirPlay propio (cero ventanas CMD).
pub async fn action(action: &str) -> Value {
    action_named(action, None).await
}

/// Solicita elevación UAC oficial de Windows para poner Wi-Fi en Privada y abrir puertos AirPlay 60 FPS.
async fn fix_windows_network() -> Value {
    #[cfg(target_os = "windows")]
    {
        let ux_prog = receiver_path().map(|(p, _)| p.to_string_lossy().to_string()).unwrap_or_default();
        let prog_rule = if ux_prog.is_empty() { String::new() } else {
            format!("New-NetFirewallRule -DisplayName 'ANDRO-IOS UxPlay App' -Direction Inbound -Program '{ux_prog}' -Action Allow -Profile Private,Public -ErrorAction SilentlyContinue | Out-Null; ")
        };
        let ps = format!(
            "Set-NetConnectionProfile -InterfaceAlias 'Wi-Fi' -NetworkCategory Private -ErrorAction SilentlyContinue; \
             {prog_rule}\
             New-NetFirewallRule -DisplayName 'ANDRO-IOS AirPlay mDNS' -Direction Inbound -Protocol UDP -LocalPort 5353 -Action Allow -Profile Private,Public -ErrorAction SilentlyContinue | Out-Null; \
             New-NetFirewallRule -DisplayName 'ANDRO-IOS AirPlay TCP' -Direction Inbound -Protocol TCP -LocalPort 7000-7010 -Action Allow -Profile Private,Public -ErrorAction SilentlyContinue | Out-Null; \
             New-NetFirewallRule -DisplayName 'ANDRO-IOS AirPlay UDP' -Direction Inbound -Protocol UDP -LocalPort 6000-7010 -Action Allow -Profile Private,Public -ErrorAction SilentlyContinue | Out-Null"
        );
        let launch = format!("Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-Command',\"{}\"", ps.replace('"', "`\""));
        let mut cmd = silent_cmd("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", &launch])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        return match cmd.status().await {
            Ok(s) if s.success() => json!({"success": true, "message": "Red Wi-Fi Privada y puertos AirPlay (5353, 7000-7002) configurados. Conecta desde tu iPhone a ANDRO-IOS [PC]."}),
            Ok(_) => json!({"success": false, "error": "Solicitud UAC cancelada por el usuario"}),
            Err(e) => json!({"success": false, "error": e.to_string()}),
        };
    }
    #[cfg(not(target_os = "windows"))]
    json!({"success": false, "error": "Solo disponible en Windows"})
}

/// Inicia o detiene el receptor AirPlay permitiendo personalizar el nombre AirPlay.
pub async fn action_named(action: &str, custom_name: Option<&str>) -> Value {
    if action == "fix_network" {
        return fix_windows_network().await;
    }
    // `set_name`/`set_pin` no reconfiguran un proceso en vivo; se guardan para el próximo inicio.
    if action == "set_name" {
        let name = sanitize_name(custom_name.unwrap_or("ANDRO-IOS-PC"));
        *CUSTOM_NAME.get_or_init(|| Mutex::new(None)).lock().await = Some(name.clone());
        return json!({"success": true, "message": format!("Nombre AirPlay guardado: {name} (se aplica al iniciar)")});
    }
    if action == "set_pin" {
        let pin: String = custom_name.unwrap_or("").chars().filter(|c| c.is_ascii_digit()).take(4).collect();
        if pin.len() != 4 { return json!({"success": false, "error": "El PIN AirPlay debe tener 4 dígitos"}); }
        *CUSTOM_PIN.get_or_init(|| Mutex::new(None)).lock().await = Some(pin);
        return json!({"success": true, "message": "PIN AirPlay guardado (se aplica al iniciar)"});
    }
    if action != "start" && action != "stop" {
        return json!({"success": false, "error": "Acción AirPlay no soportada"});
    }
    let mut guard = RECEIVER.get_or_init(|| Mutex::new(None)).lock().await;
    if let Some(child) = guard.as_mut() {
        match child.try_wait() {
            Ok(Some(_)) => *guard = None,
            Err(error) => return json!({"success": false, "error": error.to_string()}),
            Ok(None) => {}
        }
    }
    if action == "stop" {
        super::airplay_input::stop();
        if let Some(mut child) = guard.take() {
            let _ = child.kill().await;
        }
        cleanup_stale_uxplay().await;
        return json!({"success": true, "message": "Receptor AirPlay detenido limpiamente"});
    }
    if guard.is_some() {
        return json!({"success": true, "message": "El receptor AirPlay ya está activo"});
    }
    let Some((path, engine)) = receiver_path() else {
        return json!({"success": false, "error": "No se encontró uxplay-windows.exe ni AirPlayServer.exe"});
    };
    let Some(dir) = path.parent() else {
        return json!({"success": false, "error": "Carpeta AirPlay no válida"});
    };
    if engine == "uxplay-windows" {
        cleanup_stale_uxplay().await;
    }
    let stored = CUSTOM_NAME.get_or_init(|| Mutex::new(None)).lock().await.clone().unwrap_or_else(|| "ANDRO-IOS-PC".into());
    let raw_name = custom_name.unwrap_or(&stored);
    let display_name = sanitize_name(raw_name);
    *CUSTOM_NAME.get_or_init(|| Mutex::new(None)).lock().await = Some(display_name.clone());
    let pin = CUSTOM_PIN.get_or_init(|| Mutex::new(None)).lock().await.clone().unwrap_or_default();
    let mut ux_args = format!("-n {display_name} -nh -fps 60 -vs d3d11videosink -vsync no -p 7000");
    if !pin.is_empty() { ux_args.push_str(&format!(" -pin {pin}")); }
    if engine == "uxplay-windows" {
        // uxplay-windows (Qt6) lee opciones separadas por espacios desde arguments.txt (sin comillas).
        if let Ok(appdata) = std::env::var("APPDATA") {
            let cfg_dir = PathBuf::from(appdata).join("leapbtw").join("uxplay-windows");
            let _ = std::fs::create_dir_all(&cfg_dir);
            let _ = std::fs::write(cfg_dir.join("arguments.txt"), format!("{ux_args}\n"));
        }
    }
    let mut cmd = silent_cmd(&path);
    cmd.current_dir(dir).kill_on_drop(true).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    match cmd.spawn() {
        Ok(mut child) => {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            match child.try_wait() {
                Ok(None) => {
                    if let Some(pid) = child.id() { super::airplay_input::start(pid); }
                    *guard = Some(child);
                    json!({"success": true, "engine": engine, "fps": 60, "interactive": true, "message": format!("AirPlay 60 FPS interactivo ({engine}) activo · En tu iPhone: Centro de Control → Duplicar pantalla → {display_name} · Clic/arrastre/rueda/Esc/Ctrl+V controlan el iPhone")})
                }
                Ok(Some(exit)) => json!({"success": false, "error": format!("El receptor ({engine}) terminó al iniciar: {exit}")}),
                Err(error) => json!({"success": false, "error": error.to_string()}),
            }
        }
        Err(error) => json!({"success": false, "error": error.to_string()}),
    }
}
