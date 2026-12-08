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
| H2 | HIPÓTESIS | `ios_worker.py` | Worker CoreDevice | Requiere iPhone real con Developer Mode + DDI montado; sin teléfono no se puede validar runtime | Documentación pymobiledevice3 CoreDevice (iOS 17+/26) | Hardware no disponible en sesión | N/A | VALIDADO EN VIVO: ver sección 13 |
| B4 | P0 BLOQUEANTE | `ios_worker.py` + `ios_live_session.rs` | Canal HID + capturas | El canal RemoteXPC del worker muere con el tiempo/sesiones RSD concurrentes ("Connection was terminated abruptly"); una captura colgada deja frames obsoletos en caché por horas | Log `ios_live.log`: cientos de CMD_ERR id 660-6026; `iphone_stream_live.jpg` sin reescribir desde las 8:40; hash de frame idéntico en todas las pruebas | Túneles RSD concurrentes (worker + CLI) terminados por el dispositivo (issue #1656 upstream) + captura sin timeout | Toques HID muertos y pantalla congelada en la app | CORREGIDO: worker self-healing (timeout 10s por captura, auto-salida ante canal muerto → respawn), caché de frame con TTL 10s y fallback a captura CLI |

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

## 13. Validación en vivo (iPhone 15 Pro · iOS 26.6 · USB) — 2026-12-07

Lo verificado con el dispositivo conectado:

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| Detección USB | OK | `usbmux list`: iPhone15,2, iOS 26.6, UDID 00008120-…, telemetría (batería 76%, 34.2°C, 107.2 GB) |
| Frames JPEG en vivo | OK (con wedge) | HTTP 200 image/jpeg ~53-76 KB en 7-15 ms |
| Toque HID por API | OK en worker fresco | `POST /api/actions tap` → success + hash de pantalla cambió |
| Toque HID en worker viejo | FALLA | "Connection was terminated abruptly" (cientos de CMD_ERR en log) |

**Causa raíz real (B4)**: el canal RemoteXPC del worker se degrada/termina con el tiempo y con sesiones RSD concurrentes (worker + comandos CLI de pymobiledevice3 abren túneles en paralelo y el dispositivo mata uno — mismo síntoma que el issue #1656 upstream). Además, una captura colgada ("screenshot capture is already in progress") dejó al worker sirviendo el MISMO frame cacheado durante horas (hash idéntico en todas las pruebas), falseando las verificaciones de pantalla.

**Corrección aplicada (self-healing)**:
- `ios_worker.py`: timeout duro de 10s por captura; ante error de canal ("terminated"/"closed") el worker emite el error y se auto-termina (`os._exit`); el backend Rust respawnea un worker sano en la siguiente petición. Indigo HID es el camino correcto en iOS 26.6 (el media stream/touch_session del fork exige iOS 27 y el dispositivo responde 9021 "Remote control requires iOS 27.0 or later").
- `ios_live_session.rs`: la caché de frame obsoleta se descarta tras 10s → el llamador cae a la captura CLI de túnel fresco. Añadido `tap_norm` (0..1).
- `ios_studio.rs`: la acción `tap` ya no usa el CLI (que puede fallar en silencio con exit 0) sino el worker con verificación real.
- Botones físicos (home/lock/vol/mute): Indigo, superficie autenticada (ServiceID 1026 `Authenticated=true`); hold de lock a 0.5s para evitar rechazo por rebote.

**Pendiente**: volver a probar en caliente tras el rebuild release y reinicio de `C:\AndroProject\Dashboard\ANDRO-IOS.exe`.

## 14. Validación final (binario release nuevo) — 2026-12-07 21:26

| Check | Resultado | Evidencia |
|-------|-----------|-----------|
| Build release | OK | cargo build --release 3m09s |
| Deploy | OK | androproject-desktop.exe → C:\AndroProject\Dashboard\ANDRO-IOS.exe (15.2 MB), app reiniciada |
| API + iPhone | OK | /api/ios-studio: iPhone15,2 iOS 26.6 conectado |
| AirPlay | OK | receptor running=true (uxplay-windows) |
| Tap real | OK | POST /api/actions tap → success en 89 ms; hash de pantalla cambió |
| Swipe real | OK | success:true |
| Log worker | LIMPIO | WORKER_READY sin CMD_ERR posteriores |

**Conclusión**: taps sobre el espejo funcionan (control por USB HID + visual AirPlay). AirPlay no transporta input del receptor al iPhone (protocolo unidireccional): el canal de control es el USB. Con iPhone conectado por USB y duplicando por AirPlay, el clic en el canvas del visor toca la pantalla real.
