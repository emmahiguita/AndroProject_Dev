// ============================================================================
// ARCHIVO: server/vphone_boot.rs
// QUÉ HACE: Arranca y detiene `qemu-system-aarch64.exe` directamente desde Rust
//           sin pasar por PowerShell (`vphone.ps1` / `vphone-ctl.ps1`) ni C# JIT.
// CÓMO FUNCIONA: Lee `ecid`, `gfx-res` y `config.plist` del VM, inyecta las
//           variables de entorno de optimización (`VPHONE_TB_RECYCLE=1`,
//           `VPHONE_CPUS=tiered`, `REIMS_VGPU_WINDOW=1`) y lanza un watcher
//           Tokio que sincroniza reloj, desbloquea pantalla y activa Low Power.
// POR QUÉ: Eliminar ~2s de arranque de doble PowerShell + `Add-Type` C# y evitar
//          procesos `powershell.exe` residentes en memoria (< 150 líneas).
// ============================================================================

use serde_json::json;
use std::{fs, path::Path, process::Stdio, time::{Duration, SystemTime, UNIX_EPOCH}};

use super::{paths::silent_cmd, vphone_vsock};

fn plist_value(xml: &str, key: &str, default: &str) -> String {
    let needle = format!("<key>{key}</key>");
    let Some(pos) = xml.find(&needle) else { return default.into(); };
    let rest = &xml[pos + needle.len()..];
    let (Some(a), Some(b)) = (rest.find("<string>"), rest.find("</string>")) else { return default.into(); };
    let val = rest[a + 8..b].trim();
    if val.is_empty() { default.into() } else { val.into() }
}

async fn attend_boot() {
    for _ in 0..45 {
        tokio::time::sleep(Duration::from_secs(2)).await;
        if vphone_vsock::http_json("GET", "/v1/health", None, 2_500).await.is_ok() {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            let _ = vphone_vsock::rpc("time.clock", json!({ "time": now }), 8_000).await;
            let _ = vphone_vsock::rpc("power.low_power_mode", json!({ "enabled": true }), 8_000).await;
            if vphone_vsock::rpc("screen.unlock", json!({}), 12_000).await.is_err() {
                let _ = vphone_vsock::rpc("input.button", json!({ "name": "home" }), 8_000).await;
            }
            return;
        }
    }
}

/// Lanza `qemu-system-aarch64.exe` directamente desde Rust con ventana nativa y perfil Eco.
pub fn launch_direct(dir: &Path, vm: &Path, smp: &str, mem: &str) -> Result<String, String> {
    let bin = dir.join("bin");
    let qemu = bin.join("qemu-system-aarch64.exe");
    if !qemu.is_file() { return Err("qemu-system-aarch64.exe no encontrado en bin/".into()); }
    let ecid = fs::read_to_string(vm.join("ecid")).map_err(|e| format!("Sin ecid: {e}"))?.trim().to_string();
    let plist = fs::read_to_string(vm.join("config.plist")).unwrap_or_default();
    let rom = plist_value(&plist, "avpBooter", "AVPBooter.vresearch1.bin");
    let seprom = plist_value(&plist, "avpSEPBooter", "AVPSEPBooter.vresearch1.bin");
    let res = fs::read_to_string(vm.join("gfx-res")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "860x1864".into());

    let vm_s = vm.to_string_lossy().replace('\\', "/");
    let smp_n: u32 = smp.parse().unwrap_or(8);
    let machine = format!("vresearch101,ecid={ecid},sep-rom={vm_s}/{seprom},gfx-device=apple-gfx-mmio,memory-backend=ram0,gfx-modes={res}@60");
    let tb = if mem == "4G" { "4096" } else { "6144" };
    let mut args = vec![
        "-M".into(), machine, "-accel".into(), format!("tcg,tb-size={tb}"),
        "-smp".into(), format!("{smp_n},maxcpus={}", smp_n + 1), "-m".into(), mem.into(),
        "-bios".into(), format!("{vm_s}/{rom}"),
        "-drive".into(), format!("file={vm_s}/nvram.bin,if=pflash,format=raw,offset=16384,file.locking=off"),
        "-drive".into(), format!("file={vm_s}/Disk.img,if=pflash,format=raw,file.locking=off"),
        "-drive".into(), format!("file={vm_s}/Disk.img,if=none,id=root-pci,format=raw,file.locking=off"),
        "-drive".into(), format!("file={vm_s}/nvram.bin,if=none,id=aux-pci,format=raw,offset=16384,file.locking=off"),
        "-object".into(), format!("memory-backend-ram,id=ram0,size={mem},share=on"),
        "-global".into(), format!("apple-gfx-mmio.resolution={res}"),
        "-serial".into(), format!("file:{vm_s}/serial.log"), "-monitor".into(), "none".into(), "-display".into(), "none".into(),
        "-qmp".into(), "tcp:127.0.0.1:4455,server=on,wait=off".into(),
    ];
    if vm.join("SEPStorage").is_file() {
        args.extend(["-drive".into(), format!("file={vm_s}/SEPStorage,if=none,id=sep-storage,format=raw,file.locking=off")]);
    }
    let bios = dir.join("share");
    if bios.is_dir() { args.extend(["-L".into(), bios.to_string_lossy().replace('\\', "/")]); }
    args.extend(["-device".into(), "virtio-vsock-user-pci,guest-cid=3,host-port=4456".into()]);

    let old_path = std::env::var("PATH").unwrap_or_default();
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into());
    let mut cmd = silent_cmd(&qemu);
    cmd.env("PATH", format!("{};{old_path}", bin.display()))
        .env("HOME", home)
        .env("REIMS_VGPU_WINDOW", "1").env("REIMS_VGPU_WINDOW_TITLE", "vphone-windows")
        .env("VPHONE_CPUS", "tiered").env("VPHONE_LONG_TB", "3").env("VPHONE_TB_ARENA", "1")
        .env("VPHONE_TARGET_PAGE_BITS", "14").env("VPHONE_TLB_RANGE_PAGES", "1")
        .env("VPHONE_XPAGE_LINKS", "1").env("VPHONE_RET_PREFETCH", "0")
        .env("QEMU_TLB_UNSYNCED", "2").env("VPHONE_XHCI_NONREMOVABLE", "0x1fe")
        .args(&args).current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let child = cmd.spawn().map_err(|e| format!("Error iniciando QEMU directo: {e}"))?;
    tokio::spawn(attend_boot());
    Ok(format!("vphone 16 iniciado directo en Rust (PID {}, SMP {smp}, RAM {mem}, TB {tb}M + LongTB3)", child.id().unwrap_or(0)))
}

/// Apaga `vphone` vía vsock RPC y fuerza cierre limpio si QEMU sigue activo.
pub async fn stop_fast() -> Result<String, String> {
    let _ = vphone_vsock::rpc("system.shutdown", json!({ "force": true }), 3_500).await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    let mut cmd = silent_cmd("taskkill");
    cmd.args(["/IM", "qemu-system-aarch64.exe", "/F"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let _ = tokio::time::timeout(Duration::from_secs(5), cmd.output()).await;
    Ok("vphone detenido".into())
}
