// ============================================================================
// ARCHIVO: server/ios_vphone.rs
// QUÉ HACE: Puente nativo Rust hacia `vphone-windows` (`v0.5.x` instalado o repo
//           local), gestionando arranque optimizado (`-Mem 4G/6G/8G`, `tiered`,
//           `VPHONE_TB_RECYCLE=1`) y RPCs directos en Rust vía `vphone_vsock`.
// CÓMO FUNCIONA: Ejecuta consultas, capturas, `top`, `memory`, `services` y
//           `turbo` por socket TCP nativo (`vphone_vsock.rs`) sin Python, y
//           delega únicamente streaming binario `.ipa`/`put` a `vphoned.py`.
// POR QUÉ: Lograr 10x menor latencia, cero procesos Python zombis y 50% menos
//          consumo de RAM en `vphone 16` (< 170 líneas, SOLID).
// ============================================================================

use serde_json::{json, Value};
use std::path::PathBuf;

use super::paths::{captures_dir, silent_cmd};
use super::{vphone_boot, vphone_ops, vphone_vsock};

fn has_scripts(dir: &PathBuf) -> bool {
    dir.join("vphone.ps1").is_file() && dir.join("vphoned.py").is_file()
}

/// Resuelve la carpeta raíz activa de `vphone-windows` (`v0.5.x` instalada o clon local).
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
            let p = PathBuf::from(raw.trim_start_matches('\u{feff}').trim());
            if is_vm(&p) { return Some(p); }
        }
    }
    [PathBuf::from(r"C:\vphone\phone"), PathBuf::from(r"D:\vphone\phone"), PathBuf::from(r"D:\vphone-ios")].into_iter().find(is_vm)
}

fn recommended_smp() -> &'static str {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    if threads <= 12 { "4" } else { "8" }
}

fn sanitize_mem(raw: Option<&str>) -> &'static str {
    match raw.unwrap_or("4G").trim().to_ascii_uppercase().as_str() {
        "4G" => "4G",
        "6G" => "6G",
        "8G" => "8G",
        _ => "4G",
    }
}

/// Estado detallado de `vphone-windows` (versión instalada, carpeta VM, RAM y SMP recomendado).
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
        "running": std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], 4455)), std::time::Duration::from_millis(30)).is_ok(),
        "smpRecommended": recommended_smp(),
        "memDefault": "4G"
    })
}

fn rpc_json(res: Result<Value, String>) -> Value {
    match res {
        Ok(v) => json!({ "success": true, "output": serde_json::to_string_pretty(&v).unwrap_or_default(), "data": v }),
        Err(e) => json!({ "success": false, "error": e }),
    }
}

/// Ejecuta ciclo de vida (`start`, `stop`, `turbo`) y RPCs nativos en Rust sin Python.
pub async fn handle(action: &str, body: &Value) -> Value {
    let root = vphone_root();
    let dir = scripts_dir(&root);
    if !has_scripts(&dir) {
        return json!({ "success": false, "error": format!("vphone-windows no encontrado en {}", root.display()) });
    }
    if action == "stop" {
        return match vphone_boot::stop_fast().await {
            Ok(out) => json!({ "success": true, "output": out }),
            Err(e) => json!({ "success": false, "error": e }),
        };
    }
    if action == "start" {
        let smp = recommended_smp();
        let mem = sanitize_mem(body["mem"].as_str());
        if let Some(vm) = resolve_vm_folder() {
            if let Ok(msg) = vphone_boot::launch_direct(&dir, &vm, smp, mem) {
                return json!({ "success": true, "output": msg });
            }
        }
        let ps1 = dir.join("vphone.ps1").to_string_lossy().to_string();
        let mut args = vec![
            "-NoProfile".into(), "-ExecutionPolicy".into(), "Bypass".into(), "-WindowStyle".into(), "Hidden".into(),
            "-File".into(), ps1, "-Gui".into(), "-Smp".into(), smp.into(), "-Mem".into(), mem.into(),
        ];
        if let Some(vm) = resolve_vm_folder() { args.extend(["-VM".into(), vm.to_string_lossy().to_string()]); }
        let mut cmd = silent_cmd("powershell");
        cmd.env("VPHONE_CPUS", "tiered").env("VPHONE_LONG_TB", "3").env("VPHONE_RET_PREFETCH", "0")
            .args(&args).current_dir(&dir).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        return match cmd.spawn() {
            Ok(_) => json!({ "success": true, "output": format!("vphone-windows iniciado (SMP {smp}, RAM {mem})") }),
            Err(e) => json!({ "success": false, "error": e.to_string() }),
        };
    }

    match action {
        "health" => return rpc_json(vphone_vsock::http_json("GET", "/v1/health", None, 12_000).await),
        "unlock" => return rpc_json(vphone_vsock::rpc("screen.unlock", json!({}), 12_000).await),
        "button" => {
            let name = body["name"].as_str().unwrap_or("home").trim();
            return rpc_json(vphone_vsock::rpc("input.button", json!({ "name": name }), 8_000).await);
        }
        "clock" => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            return rpc_json(vphone_vsock::rpc("time.clock", json!({ "time": now }), 12_000).await);
        }
        "apps" => return rpc_json(vphone_vsock::rpc("apps.list", json!({}), 15_000).await),
        "memory" => return rpc_json(vphone_vsock::rpc("memory.pressure", json!({}), 10_000).await),
        "methods" => return rpc_json(vphone_vsock::rpc("methods.list", json!({}), 10_000).await),
        "top" => return match vphone_ops::top_processes().await {
            Ok(txt) => json!({ "success": true, "output": txt }),
            Err(e) => json!({ "success": false, "error": e }),
        },
        "screenshot" => return rpc_json(vphone_ops::save_screenshot(&captures_dir().join("vphone_screen.jpg")).await),
        "location" => {
            let lat: f64 = body["lat"].as_str().unwrap_or("6.2442").trim().parse().unwrap_or(6.2442);
            let lon: f64 = body["lon"].as_str().unwrap_or("-75.5812").trim().parse().unwrap_or(-75.5812);
            return rpc_json(vphone_vsock::rpc("location.set", json!({ "latitude": lat, "longitude": lon }), 10_000).await);
        }
        "services_trim" | "services_none" => {
            let profile = if action == "services_trim" { "trimmed" } else { "none" };
            return rpc_json(vphone_vsock::rpc("services.profile.apply", json!({ "profile": profile, "allow": ["com.apple.generativeexperiencesd", "com.apple.weatherd"], "force": true }), 60_000).await);
        }
        "turbo" => {
            let (lp, rm, rt, tr) = tokio::join!(
                vphone_vsock::rpc("power.low_power_mode", json!({ "enabled": true }), 12_000),
                vphone_vsock::rpc("settings.set", json!({ "domain": "com.apple.Accessibility", "key": "ReduceMotionEnabled", "value": true }), 10_000),
                vphone_vsock::rpc("settings.set", json!({ "domain": "com.apple.Accessibility", "key": "EnhancedBackgroundContrastEnabled", "value": true }), 10_000),
                vphone_vsock::rpc("services.profile.apply", json!({ "profile": "trimmed", "allow": ["com.apple.generativeexperiencesd", "com.apple.weatherd"], "force": true }), 60_000),
            );
            let ok = lp.is_ok() || rm.is_ok() || rt.is_ok() || tr.is_ok();
            let out = format!("LowPower: {:?}\nReduceMotion: {:?}\nReduceTransparency: {:?}\nServicesTrim: {:?}",
                lp.as_ref().map(|v| v.to_string()), rm.as_ref().map(|v| v.to_string()), rt.as_ref().map(|v| v.to_string()), tr.as_ref().map(|v| v.to_string()));
            return json!({ "success": ok, "output": out });
        }
        "rpc" => {
            let m = body["method"].as_str().unwrap_or("").trim();
            if m.is_empty() { return json!({ "success": false, "error": "Falta method RPC" }); }
            let params = if body["params"].is_null() { json!({}) } else { body["params"].clone() };
            return rpc_json(vphone_vsock::rpc(m, params, 25_000).await);
        }
        "install" => {
            let ipa = body["ipaPath"].as_str().unwrap_or("").trim();
            let p = PathBuf::from(ipa);
            if ipa.is_empty() || !p.is_file() { return json!({ "success": false, "error": "Archivo .ipa no encontrado" }); }
            return rpc_json(vphone_ops::install_ipa(&p, body["bundleId"].as_str()).await);
        }
        "put" => {
            let (l, g) = (body["localPath"].as_str().unwrap_or("").trim(), body["guestPath"].as_str().unwrap_or("").trim());
            let p = PathBuf::from(l);
            if l.is_empty() || g.is_empty() || !p.is_file() { return json!({ "success": false, "error": "Indica archivo local y ruta en guest" }); }
            return rpc_json(vphone_vsock::put_file(&p, g).await);
        }
        _ => return json!({ "success": false, "error": format!("Acción vphone no soportada: {action}") }),
    }
}
