// ============================================================================
// ARCHIVO: server/ios_vphone.rs
// QUÉ HACE: Puente nativo Rust hacia `vphone-windows` (`v0.5.0` instalado o repo
//           local), gestionando arranque `-Smp 4` en CPUs híbridas y RPCs `vphoned`.
// CÓMO FUNCIONA: Prioriza `%LOCALAPPDATA%\Programs\vphone-windows` frente a
//           `D:\Proyectos_Archivo\vphone-windows`, detecta `Disk.img` y
//           despacha subcomandos `vphone.ps1` / `vphoned.py` con `CREATE_NO_WINDOW`.
// POR QUÉ: Operar iOS 27 virtualizado en Windows desde ANDRO-IOS (< 200L).
// ============================================================================

use serde_json::{json, Value};
use std::{path::PathBuf, process::Stdio, time::Duration};

use super::paths::{captures_dir, silent_cmd};

fn has_scripts(dir: &PathBuf) -> bool {
    dir.join("vphone.ps1").is_file() && dir.join("vphoned.py").is_file()
}

/// Resuelve la carpeta raíz activa de `vphone-windows` (`v0.5.0` instalada o clon local).
pub fn vphone_root() -> PathBuf {
    if let Ok(env_dir) = std::env::var("ANDRO_VPHONE_DIR") {
        let p = PathBuf::from(env_dir);
        if has_scripts(&p) || has_scripts(&p.join("app")) { return p; }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let installed = PathBuf::from(local).join("Programs").join("vphone-windows");
        if has_scripts(&installed) { return installed; }
    }
    PathBuf::from(r"D:\Proyectos_Archivo\vphone-windows")
}

fn scripts_dir(root: &PathBuf) -> PathBuf {
    if has_scripts(root) { root.clone() } else { root.join("app") }
}

/// Busca una carpeta de teléfono iOS válida (`Disk.img`, `nvram.bin`, `ecid`, `config.plist`).
pub fn resolve_vm_folder() -> Option<PathBuf> {
    let is_vm = |p: &PathBuf| ["Disk.img", "nvram.bin", "ecid", "config.plist"].iter().all(|f| p.join(f).is_file());
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let saved = PathBuf::from(appdata).join("vphone-windows").join("vm-folder.txt");
        if let Ok(raw) = std::fs::read_to_string(saved) {
            let p = PathBuf::from(raw.trim());
            if is_vm(&p) { return Some(p); }
        }
    }
    [PathBuf::from(r"D:\vphone\phone"), PathBuf::from(r"D:\vphone-ios")].into_iter().find(is_vm)
}

fn recommended_smp() -> &'static str {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    if threads <= 12 { "4" } else { "8" }
}

/// Estado detallado de `vphone-windows` (versión instalada, carpeta VM y SMP recomendado).
pub fn status() -> Value {
    let root = vphone_root();
    let dir = scripts_dir(&root);
    let vm = resolve_vm_folder();
    let ver = std::fs::read_to_string(dir.join("VERSION")).ok().map(|s| s.trim().to_string()).unwrap_or_default();
    json!({
        "available": has_scripts(&dir),
        "path": root.to_string_lossy(),
        "version": ver,
        "vmReady": vm.is_some(),
        "vmPath": vm.map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
        "smpRecommended": recommended_smp()
    })
}

async fn exec_silent(program: &str, args: &[&str], cwd: &PathBuf, secs: u64) -> (bool, String, String) {
    let mut cmd = silent_cmd(program);
    cmd.args(args).current_dir(cwd).kill_on_drop(true)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    match tokio::time::timeout(Duration::from_secs(secs), cmd.output()).await {
        Ok(Ok(out)) => (out.status.success(), String::from_utf8_lossy(&out.stdout).trim().into(), String::from_utf8_lossy(&out.stderr).trim().into()),
        Ok(Err(e)) => (false, String::new(), e.to_string()),
        Err(_) => (false, String::new(), format!("Timeout tras {secs}s")),
    }
}

/// Ejecuta acciones de ciclo de vida (`start`, `stop`) y comandos `vphoned.py`.
pub async fn handle(action: &str, body: &Value) -> Value {
    let root = vphone_root();
    let dir = scripts_dir(&root);
    if !has_scripts(&dir) {
        return json!({ "success": false, "error": format!("vphone-windows no encontrado en {}", root.display()) });
    }
    let ps1 = dir.join("vphone.ps1").to_string_lossy().to_string();
    if action == "stop" {
        let (ok, out, err) = exec_silent("powershell", &["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &ps1, "-Stop"], &dir, 25).await;
        return json!({ "success": ok, "output": out, "error": err });
    }
    if action == "start" {
        let smp = recommended_smp();
        let mut args = vec!["-NoProfile".into(), "-ExecutionPolicy".into(), "Bypass".into(), "-WindowStyle".into(), "Hidden".into(), "-File".into(), ps1, "-Gui".into(), "-Smp".into(), smp.into()];
        if let Some(vm) = resolve_vm_folder() { args.extend(["-VM".into(), vm.to_string_lossy().to_string()]); }
        let mut cmd = silent_cmd("powershell");
        cmd.args(&args).current_dir(&dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        return match cmd.spawn() {
            Ok(_) => json!({ "success": true, "output": format!("vphone-windows iniciado (SMP {smp})") }),
            Err(e) => json!({ "success": false, "error": e.to_string() }),
        };
    }

    let mut owned = vec![dir.join("vphoned.py").to_string_lossy().to_string()];
    match action {
        "health" | "unlock" | "clock" | "apps" | "top" | "methods" => owned.push(action.into()),
        "services_trim" => owned.extend(["services".into(), "trimmed".into()]),
        "services_none" => owned.extend(["services".into(), "none".into()]),
        "rpc" => {
            let m = body["method"].as_str().unwrap_or("").trim();
            if m.is_empty() { return json!({ "success": false, "error": "Falta method RPC" }); }
            owned.extend(["rpc".into(), m.into()]);
            if !body["params"].is_null() { owned.push(body["params"].to_string()); }
        }
        "screenshot" => owned.extend(["screenshot".into(), captures_dir().join("vphone_screen.jpg").to_string_lossy().into()]),
        "location" => owned.extend(["location".into(), body["lat"].as_str().unwrap_or("6.2442").trim().into(), body["lon"].as_str().unwrap_or("-75.5812").trim().into()]),
        "install" => {
            let ipa = body["ipaPath"].as_str().unwrap_or("").trim();
            if ipa.is_empty() || !PathBuf::from(ipa).is_file() { return json!({ "success": false, "error": "Archivo .ipa no encontrado" }); }
            owned.extend(["install".into(), ipa.into()]);
            if let Some(bid) = body["bundleId"].as_str().map(str::trim).filter(|s| !s.is_empty()) { owned.extend(["--launch".into(), bid.into()]); }
        }
        "put" => {
            let (l, g) = (body["localPath"].as_str().unwrap_or("").trim(), body["guestPath"].as_str().unwrap_or("").trim());
            if l.is_empty() || g.is_empty() || !PathBuf::from(l).is_file() { return json!({ "success": false, "error": "Indica archivo local y ruta en guest" }); }
            owned.extend(["put".into(), l.into(), g.into()]);
        }
        _ => return json!({ "success": false, "error": format!("Acción vphone no soportada: {action}") }),
    }
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    let (ok, out, err) = exec_silent("python", &refs, &dir, 60).await;
    json!({ "success": ok, "output": out, "error": err })
}
