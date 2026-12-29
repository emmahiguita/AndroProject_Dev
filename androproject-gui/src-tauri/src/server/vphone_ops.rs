// ============================================================================
// ARCHIVO: server/vphone_ops.rs
// QUÉ HACE: Operaciones compuestas de alto nivel sobre `vphoned` en Rust puro
//           (capturas PNG/JPG, muestreo de CPU `top` e instalación de `.ipa`).
// CÓMO FUNCIONA: Usa el transporte TCP/vsock (`vphone_vsock.rs`) para ejecutar
//           RPCs, decodificar Base64 en memoria, calcular deltas de CPU y subir
//           paquetes `.ipa` sin invocar subprocesos Python.
// POR QUÉ: Mantener SRP y cumplir el límite estricto < 200 líneas separando el
//          transporte HTTP/vsock de las operaciones de negocio de `vphone`.
// ============================================================================

use serde_json::{json, Value};
use std::{collections::HashMap, path::Path, time::Duration};

use super::vphone_vsock;

fn decode_b64(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let (mut buf, mut bits) = (0u32, 0u8);
    for b in input.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63,
            b'=' | b'\r' | b'\n' | b' ' => continue,
            _ => return Err("Base64 inválido en captura".into()),
        };
        buf = (buf << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 { bits -= 8; out.push(((buf >> bits) & 0xff) as u8); }
    }
    Ok(out)
}

/// Toma captura de pantalla del guest iOS y la guarda en disco sin Python.
pub async fn save_screenshot(out_path: &Path) -> Result<Value, String> {
    let mut res = vphone_vsock::rpc("screen.screenshot", json!({}), 20_000).await?;
    let b64 = res["data"].as_str().ok_or("Captura sin campo data")?;
    let bytes = decode_b64(b64)?;
    if let Some(p) = out_path.parent() { let _ = tokio::fs::create_dir_all(p).await; }
    tokio::fs::write(out_path, bytes).await.map_err(|e| e.to_string())?;
    if let Some(obj) = res.as_object_mut() { obj.remove("data"); }
    Ok(res)
}

async fn list_proc_map() -> Result<HashMap<i64, (String, f64)>, String> {
    let r = vphone_vsock::rpc("processes.list", json!({ "limit": 500 }), 12_000).await?;
    let mut map = HashMap::new();
    if let Some(arr) = r["processes"].as_array() {
        for p in arr {
            if let Some(pid) = p["pid"].as_i64() {
                map.insert(pid, (p["name"].as_str().unwrap_or("?").to_string(), p["cpu_seconds"].as_f64().unwrap_or(0.0)));
            }
        }
    }
    Ok(map)
}

/// Calcula uso real de CPU por proceso en 2.5s usando `processes.list` nativo.
pub async fn top_processes() -> Result<String, String> {
    let a = list_proc_map().await?;
    let t0 = std::time::Instant::now();
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let b = list_proc_map().await?;
    let dt = t0.elapsed().as_secs_f64().max(0.1);
    let mut rows: Vec<(f64, String, i64)> = b.into_iter().filter_map(|(pid, (name, c2))| {
        a.get(&pid).map(|(_, c1)| (((c2 - c1) / dt) * 100.0, name, pid))
    }).collect();
    rows.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = rows.iter().map(|r| r.0).sum();
    let mut out = format!("CPU guest en {dt:.1}s (100 = 1 core) · Total: {total:.1}%\n");
    for (pct, name, pid) in rows.into_iter().take(12) {
        out.push_str(&format!("{pct:6.1}%  {name:<28} pid {pid}\n"));
    }
    Ok(out)
}

/// Sube e instala un `.ipa` en `vphone` vía Rust puro, con lanzamiento opcional.
pub async fn install_ipa(ipa: &Path, bundle_id: Option<&str>) -> Result<Value, String> {
    let name = ipa.file_name().and_then(|n| n.to_str())
        .filter(|n| n.to_ascii_lowercase().ends_with(".ipa"))
        .ok_or("Se esperaba un archivo .ipa")?;
    let guest = format!("/var/root/Library/Caches/{name}");
    vphone_vsock::put_file(ipa, &guest).await?;
    let mut out = vphone_vsock::rpc("apps.install", json!({ "path": guest }), 300_000).await?;
    if let Some(bid) = bundle_id.map(str::trim).filter(|s| !s.is_empty()) {
        let _ = vphone_vsock::rpc("screen.unlock", json!({}), 10_000).await;
        tokio::time::sleep(Duration::from_secs(2)).await;
        out = vphone_vsock::rpc("apps.launch", json!({ "bundle_id": bid }), 15_000).await?;
    }
    Ok(out)
}
