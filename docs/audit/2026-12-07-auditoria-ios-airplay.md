# Auditoría Integral — Manejo iOS vía AirPlay en Windows (2026-12-07)

## 1. Resumen ejecutivo

Objetivo: auditar y volver a aplicar el manejo de iOS desde AirPlay en Windows dentro de ANDRO-IOS (Tauri + Rust/Axum + Next.js export).

Estado general: **FUNCIONAL tras auditoría**. El backend Rust compila (`cargo check` OK) con los 5 módulos iOS nuevos sin commitear (`ios_device`, `ios_devtools`, `ios_live_session`, `ios_studio`, `ios_vphone`) y el frontend exporta (`npm run build` OK). Se encontraron y corrigieron 2 defectos de cableado reales (nombre/PIN AirPlay ignorados, puerto inconsistente) y 1 defecto de toolchain de máquina (sccache shim roto). El flujo completo queda: iPhone → AirPlay → uxplay-windows.exe en PC; y iPhone USB → pymobiledevice3 → control táctil HID en vivo.

## 2. Tabla maestra de hallazgos

| ID | Prioridad | Archivo | Componente | Error | Evidencia | Causa raíz | Impacto | Solución |
|----|-----------|---------|------------|-------|-----------|------------|---------|----------|
| B1 | P1 CRÍTICO | `src-tauri/src/server/system_api.rs` | POST /api/airplay | `serverName`, `set_name`, `set_pin` enviados por el frontend eran ignorados; `set_name`/`set_pin` devolvían "Acción AirPlay no soportada" | `useAirPlayServer.ts:54-60,78-97` envía `serverName`/`name`/`pin`; `system_api.rs` (HEAD) llamaba `action()` sin nombre y `action_named` solo soportaba start/stop/fix_network | Refactor parcial: el hook se actualizó pero el endpoint no | Nombre editable y PIN no aplicaban; UX rota | CORREGIDO: `post_airplay` reenvía nombre/PIN a `action_named`; `set_name`/`set_pin` guardan en `CUSTOM_NAME`/`CUSTOM_PIN` y start los aplica (`-n`, `-pin`) |
| B2 | P2 IMPORTANTE | `src-tauri/src/server/airplay_process.rs` | status() | `port: 7001` reportado vs `-p 7000` real en args de arranque | `airplay_process.rs` (diff): args `-p 7000`, status hardcodeaba 7001 | Inconsistencia introducida en el diff sin commitear | UI mostraba puerto falso | CORREGIDO: status reporta 7000 |
| B3 | P1 CRÍTICO | Toolchain máquina | sccache (WinGet) | `cargo` fallaba: "could not execute process sccache ... program not found" | `cargo check` fallaba; `cmd /c sccache --version` fallaba; el shim `WinGet\Links\sccache.exe` es symlink 0-byte que CreateProcess no resuelve (PowerShell sí) | Instalación WinGet con symlink roto para llamadas nativas | Ningún build Rust posible en esta máquina | CORREGIDO: copiado binario real a `%USERPROFILE%\.cargo\bin\sccache.exe` (primero en PATH). Sugerencia: `winget repair Mozilla.sccache` para sanear el shim |
| H1 | HIPÓTESIS | `airplay_process.rs:87` | fix_network | `-InterfaceAlias 'Wi-Fi'` falla silenciosamente si el adaptador se llama distinto (p.ej. "WLAN") | Uso de alias fijo con `-ErrorAction SilentlyContinue` | Supuesto de nombre de interfaz | Las reglas de firewall sí se crean; el cambio a red Privada no | A VALIDAR en la máquina: `Get-NetConnectionProfile` |
| H2 | HIPÓTESIS | `ios_worker.py` | Worker CoreDevice | Requiere iPhone real con Developer Mode + DDI montado; sin teléfono no se puede validar runtime | Documentación pymobiledevice3 CoreDevice (iOS 17+/26) | Hardware no disponible en sesión | N/A | A VALIDAR con iPhone USB conectado |

## 3. Arquitectura encontrada (real)

- **Frontend** (Next.js 16, export estático a `out/`, servido por Rust): `/ios-mirror` (página dedicada), `IosStudioPanel` (Herramientas), `AirPlayStudioCard` (Proyección), hook `useAirPlayServer`.
- **Backend** (Tauri 2 + Axum embebido en 127.0.0.1:3000): `GET/POST /api/airplay` (estado/control receptor), `GET/POST /api/ios-studio` (3 motores: USB pymobiledevice3 / AirPlay uxplay / vphone-windows), `GET /api/ios`, `GET /api/device` (incluye iPhones USB como `apple-<udid>`), `GET /api/device-image` (frame JPEG iOS), `POST /api/actions` (tap/swipe/keyevent iOS → `ios_live_session::dispatch_action`).
- **Receptores**: `uxplay-windows.exe` (prioridad, Qt6, args vía `%APPDATA%\leapbtw\uxplay-windows\arguments.txt`, D3D11, 30 FPS) con respaldo `AirPlayServer.exe`; ambos en `androproject-gui/bin/airplay/`.
- **Legacy**: `scripts/legacy-windows/*.ps1` (launch/install/shortcut del proyector nativo) siguen disponibles como fallback manual; el flujo nuevo integrado los reemplaza.

## 4. Flujo real de ejecución

```text
Usuario abre /ios-mirror
  └─ page.tsx:67  POST /api/airplay {action:"start"} (auto-inicio si no corre)
       └─ system_api.rs:post_airplay → airplay_process::action_named("start", nombre)
            ├─ receiver_path(): bin/airplay/uxplay-windows.exe | AirPlayServer.exe
            ├─ cleanup_stale_uxplay() (taskkill /F)
            ├─ escribe arguments.txt: -n NAME -nh -fps 30 -vs d3d11videosink -vsync no -p 7000 [-pin PIN]
            └─ spawn CREATE_NO_WINDOW, verifica vivo a 500 ms
iPhone: Centro de Control → Duplicar pantalla → NAME  (mDNS/Bonjour vía red Privada + puertos 5353/7000-7002)

iPhone USB (alternativa):
  /api/device → ios_device::list_devices (usbmux list) → serial apple-<udid>
  /api/device-image?serial=apple-… → ios_live_session::capture_frame (JPEG ~45KB, single-flight 350ms)
  /api/actions {serial, action:"tap"} → actions_api.rs:44 → ios_live_session::dispatch_action
       → worker Python persistente (ios_worker.py, CoreDevice) → IndigoHIDService tap/drag/button/type
```

## 5. Problemas bloqueantes (P0)

Ninguno demostrado.

## 6. Problemas críticos (P1)

- B1 (corregido) — nombre/PIN AirPlay ignorados.
- B3 (corregido, máquina) — sccache shim roto impedía todo build Rust.

## 7. Compatibilidad

| Componente | Versión | Estado |
|------------|---------|--------|
| Rust/rustc | 1.97.1 stable-msvc | COMPATIBLE |
| Tauri | v2 (tauri.conf schema 2) | COMPATIBLE |
| Axum + Tokio | Cargo.lock actual | COMPATIBLE (cargo check OK) |
| Next.js | 16 (output export) | COMPATIBLE (npm run build OK) |
| uxplay-windows.exe / AirPlayServer.exe | presentes en bin/airplay | COMPATIBLE (detección por archivo) |
| pymobiledevice3 | requerido para USB (CoreDevice) | NO VERIFICADO en runtime (sin iPhone en sesión) |
| vphone-windows | opcional | NO VERIFICADO (ruta D:\ o LOCALAPPDATA) |

## 8. Auditoría de procesos (receptor AirPlay)

| Proceso | Owner | Quién inicia | Quién detiene | Wait | Riesgo zombie |
|---------|-------|--------------|---------------|------|---------------|
| uxplay-windows.exe | `RECEIVER` (OnceLock<Mutex<Option<Child>>>) | action_named start | stop + RunEvent::Exit (main.rs) + taskkill stale | try_wait en status | BAJO: kill_on_drop + cleanup_stale_uxplay |
| uxplay-bluetooth-beacon.exe | — | uxplay | taskkill /F al iniciar/detener | — | BAJO |
| Worker iOS Python | `WORKER` (ios_live_session) | ensure_worker | timeout→kill; shutdown al Exit | try_wait | BAJO |
| CDP/GPS (pymobiledevice3) | CDP_PROC/GPS_PROC | spawn_slot | stop_slot + shutdown | try_wait | BAJO |

## 9. Auditoría de logs

- `captures_dir()/ios_live.log` — diagnostica WORKER_READY, CMD_ERR, CMD_TIMEOUT_RESET. Usar si el control USB no responde.
- Sin evidencia de errores actuales (builds limpios).

## 10. Código duplicado / deuda

- `sanitize_name` antes inline en start; ahora unificada (corregido en B1).
- `is_ios_serial` duplicado en `ios_device.rs` y referencia en `device_api.rs`/`apps_api.rs`/`actions_api.rs` (import único, sin duplicación real).
- Legacy `scripts/legacy-windows/` — conservar como fallback documentado; no borrar sin decisión.

## 11. Matriz SOLID (resumen)

- SRP: módulos iOS separados por motor (device/live_session/devtools/studio/vphone) — CUMPLE.
- OCP/DIP: `receiver_path()` devuelve par (ruta, motor) y el caller despacha por motor — CUMPLE.
- LSP/ISP: sin violaciones demostradas.
- Violación menor corregida: `system_api::post_airplay` ignoraba parámetros del contrato (B1).

## 12. Plan de corrección aplicado

| Fase | Cambios | Verificación |
|------|---------|--------------|
| FASE 0 Toolchain | Copiar sccache real a `.cargo\bin` | `cmd /c sccache --version` OK |
| FASE 1 Backend | system_api.rs: reenviar serverName/pin; airplay_process.rs: CUSTOM_NAME/CUSTOM_PIN, sanitize_name, port 7000 | `cargo check` OK |
| FASE 2 Frontend | Re-export `npm run build` (out/ actualizado con ios-mirror y IosStudioPanel) | `npm run build` OK |
| FASE 3 Validación hardware | Conectar iPhone: USB (tap/captura) y AirPlay (duplicar pantalla) | Pendiente — requiere dispositivo físico |

Cambios pendientes sin aplicar: ninguno. Commits: pendiente de decisión del usuario (working tree contiene WIP extenso no versionado).

## 13. Cómo verificar en caliente

1. Iniciar la app (`npm run tauri:dev` o el .exe compilado).
2. Herramientas → iOS Studio → "Iniciar 60 FPS" (AirPlay) o `/ios-mirror`.
3. En iPhone: Centro de Control → Duplicar pantalla → `ANDRO-IOS-PC`.
4. Si no aparece: botón "Red 60 FPS" (UAC), verificar `Get-NetConnectionProfile`, y que la red Wi-Fi esté en modo Privado.
5. Con USB: conectar, "Confiar en este PC", Developer Mode activado; los toques en el canvas del espejo deben responder <150 ms (revisar `captures/ios_live.log` si no).
