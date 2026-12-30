<div align="center">
  <img src="./androproject-gui/public/logo.png" alt="ANDRO-IOS Logo" width="88" />
  <h1>ANDRO-IOS</h1>
  <p><strong>Suite Nativa 100% Rust para Proyección 60 FPS (Android &amp; iOS), Control Total desde Windows, Telemetría en Vivo, Flasheador Fastboot y Auditoría</strong></p>

  <p>
    <a href="https://github.com/emmahiguita/AndroProject_Dev/releases/latest">
      <img src="https://img.shields.io/github/v/release/emmahiguita/AndroProject_Dev?style=for-the-badge&color=10b981&label=Release" alt="Latest Release" />
    </a>
    <a href="#instalación-rápida-en-windows">
      <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=for-the-badge&logo=windows" alt="Windows" />
    </a>
    <a href="#arquitectura-del-sistema-100-rust-nativo">
      <img src="https://img.shields.io/badge/Backend-Rust%20%2B%20Tauri%20v2%20%2B%20Axum-f97316?style=for-the-badge&logo=rust" alt="Rust Tauri" />
    </a>
    <a href="#módulos-principales">
      <img src="https://img.shields.io/badge/Frontend-Next.js%2016%20%2B%20WebCodecs-111827?style=for-the-badge&logo=nextdotjs" alt="Next.js" />
    </a>
    <a href="./LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-3b82f6?style=for-the-badge" alt="License MIT" />
    </a>
  </p>

  <p>
    <a href="https://github.com/emmahiguita/AndroProject_Dev/releases/latest/download/Instalador_ANDRO-IOS.exe"><strong>Descargar Instalador (.exe)</strong></a> ·
    <a href="./docs/ARCHITECTURE_MAP.md"><strong>Arquitectura</strong></a> ·
    <a href="./INSTRUCCIONES-USO.md"><strong>Guía de Uso</strong></a> ·
    <a href="./AndroProject_Installer/README.md"><strong>Instalador</strong></a>
  </p>
</div>

---

## Instalación Rápida en Windows

1. **Instalador de 1 clic**: Descarga **[`Instalador_ANDRO-IOS.exe`](https://github.com/emmahiguita/AndroProject_Dev/releases/latest/download/Instalador_ANDRO-IOS.exe)** y ejecútalo (instala en `C:\AndroProject` y crea el acceso directo en el Escritorio).
2. **Compilar desde código fuente**:
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\AndroProject_Installer\build.ps1
   ```
3. **Desinstalación limpia**: Ejecuta [`uninstall.bat`](./AndroProject_Installer/uninstall.bat) o elimina `C:\AndroProject` y el acceso directo `ANDRO-IOS.lnk`.

---

## Capacidades Principales

| Plataforma | Motor &amp; Transporte | Qué ofrece |
|---|---|---|
| **Android (USB / Wi-Fi)** | `scrcpy 4.1` + WebCodecs GPU | Proyección multi-pantalla 60 FPS, control táctil `< 2 ms`, cámara Android 12+, telemetría de kernel, apps/APK, archivos y flasheador ADB/Fastboot. |
| **iOS (AirPlay 2 + USB)** | `uxplay-windows` + `IndigoHIDService` | Video AirPlay a **60 FPS Direct3D11** con **control 100% interactivo desde Windows** (clic, arrastre, rueda, flechas, `Esc`, `F1`-`F5`, `Ctrl+V`), espejo USB en **Espejo iOS**, panel de 16 botones y auto-montaje DDI. |

### Controles Interactivos en AirPlay 60 FPS (`Espejo iOS`)
- **Ratón**: Clic izquierdo (`Tap`), arrastre (`Swipe`), rueda (`Scroll`), clic derecho (`Atrás`), clic central (`Inicio`).
- **Teclado**: `Esc` / `Inicio` (Home), `F1` (Atrás), `F2` (Apps), `F3` (Bloqueo), `F4` (Centro de Control), `F5` (Notificaciones), `Flechas` / `RePág` / `AvPág` (Scroll/Páginas), `Vol +/-` y `Ctrl+V` (Pegar al portapapeles del iPhone).

---

## Demos en Vivo

| Recorrido Completo (Oscuro &amp; Claro) | Transmisión Móvil (`scrcpy 4.1`) |
|---|---|
| <img src="./docs/images/androproject-walkthrough.gif" alt="Recorrido Completo Modo Oscuro y Claro" height="320" /> | <img src="./docs/images/mobile-transmission-record.gif" alt="Grabación Real de Transmisión Móvil" height="320" /> |
| [Descargar MP4 HD (`androproject-walkthrough.mp4`)](./docs/images/androproject-walkthrough.mp4) | [Descargar MP4 HD (`mobile-transmission-record.mp4`)](./docs/images/mobile-transmission-record.mp4) |

---

## Arquitectura del Sistema (100% Rust Nativo)

```mermaid
flowchart LR
  ANDROID["Android USB / Wi-Fi<br/>scrcpy-server v4.1"] -->|H.264 60 FPS| RUST["ANDRO-IOS.exe<br/>(Tauri v2 + Axum + Tokio)"]
  IPHONE["iPhone USB / AirPlay 2<br/>CoreDevice + UxPlay"] -->|Video 60 FPS D3D11| AIRIN["airplay_input.rs<br/>(Hooks Win32 Mouse/KB)"]
  AIRIN -->|Tap / Swipe / Keys / Paste| RUST
  RUST -->|/api/scrcpy-video| WEBCODECS["WebCodecsCanvas (GPU)"]
  RUST -->|/api/device-image · /api/actions| IOSUI["Espejo iOS (16 controles)"]
  WEBCODECS --> GRID["MultiScreenGrid · Popout · Cámara"]
  RUST -->|/api/apps · /api/upload-file · /api/flash| TOOLS["Apps · Archivos · Logcat · Fastboot"]
```

---

## Módulos Principales

| Módulo | Función | Implementación |
|---|---|---|
| **Servidor Embebido Rust** | Sirve la UI estática (`www/`) y toda la API en `127.0.0.1:3000` | [mod.rs](./androproject-gui/src-tauri/src/server/mod.rs) · [main.rs](./androproject-gui/src-tauri/src/main.rs) |
| **AirPlay 60 FPS Interactivo** | Receptor `uxplay-windows.exe` + firewall Wi-Fi + puente Win32 mouse/teclado 1:1 | [airplay_process.rs](./androproject-gui/src-tauri/src/server/airplay_process.rs) · [airplay_input.rs](./androproject-gui/src-tauri/src/server/airplay_input.rs) |
| **Sesión iOS CoreDevice &amp; UI** | Worker HID/capturas con auto-montaje DDI y vista **Espejo iOS** con 16 controles | [ios_live_session.rs](./androproject-gui/src-tauri/src/server/ios_live_session.rs) · [ios-mirror/page.tsx](./androproject-gui/src/app/ios-mirror/page.tsx) |
| **Hub Scrcpy 4.1 (60 FPS)** | Streams H.264 paralelos por serial e inyección táctil binaria `< 1 ms` | [scrcpy_hub.rs](./androproject-gui/src-tauri/src/server/scrcpy_hub.rs) · [scrcpy_api.rs](./androproject-gui/src-tauri/src/server/scrcpy_api.rs) |
| **Player GPU WebCodecs** | Decodificación H.264 por hardware en `<canvas desynchronized>` | [webcodecs-h264-player.ts](./androproject-gui/src/lib/services/webcodecs-h264-player.ts) |
| **Telemetría, Apps &amp; Flasheador** | Kernel Android en vivo, gestor de apps/archivos, Logcat SSE y Fastboot A/B | [telemetry.rs](./androproject-gui/src-tauri/src/server/telemetry.rs) · [apps_api.rs](./androproject-gui/src-tauri/src/server/apps_api.rs) · [actions_api.rs](./androproject-gui/src-tauri/src/server/actions_api.rs) |

---

## Comparativa Visual (Modo Oscuro 2026 vs Modo Claro)

<details>
<summary><strong>Ver capturas por módulo (Modo Oscuro 2026 y Modo Claro)</strong></summary>

| Módulo | Modo Oscuro 2026 | Modo Claro |
|---|---|---|
| **Aplicaciones (407 apps)** | ![Apps Dark](./docs/images/apps-manager-live.png) | ![Apps Light](./docs/images/apps-manager-light.png) |
| **Optimizador &amp; Modo Desarrollador** | ![Optimizer Dark](./docs/images/optimizer-developer-mode.png) | ![Optimizer Light](./docs/images/optimizer-developer-light.png) |
| **Seguridad &amp; Capturas** | ![Security Dark](./docs/images/security-audit.png) | ![Security Light](./docs/images/security-audit-light.png) |
| **Herramientas &amp; Drivers USB** | ![Tools Dark](./docs/images/tools-drivers.png) | ![Tools Light](./docs/images/tools-drivers-light.png) |
| **Flasheador &amp; Bootloader** | ![Flasher Dark](./docs/images/flasher-root.png) | ![Flasher Light](./docs/images/flasher-root-light.png) |

</details>

### Capturas Destacadas

![Proyección Multi-Pantalla en Vivo](./docs/images/multiscreen-live.png)
![Panel Principal y Telemetría](./docs/images/dashboard-telemetry.png)

---

## Estructura del Repositorio

```text
AndroProject_Dev/
├── androproject-gui/        # App principal (Next.js 16 + Tauri v2 + servidor Rust Axum)
│   ├── src/                 # Frontend React/TypeScript (Dashboard, Espejo iOS, WebCodecs)
│   └── src-tauri/src/       # Backend 100% Rust (AirPlay, CoreDevice, scrcpy, ADB/Fastboot)
├── AndroProject_Installer/  # Scripts de empaquetado e instalador Windows (.exe)
├── docs/                    # Mapas de arquitectura, fichas de compilación y capturas
├── scripts/                 # Utilidades auxiliares (Kali/Termux, automatización)
├── vision-backend/          # Servicios auxiliares de visión
├── .github/                 # Workflows CI/CD y plantillas de Issues/PRs
├── INSTRUCCIONES-USO.md     # Manual de usuario paso a paso
└── README.md                # Documentación principal
```

---

## Documentación y Políticas

- [Mapa Técnico Detallado](./docs/ARCHITECTURE_MAP.md)
- [Instrucciones de Uso](./INSTRUCCIONES-USO.md)
- [Instalador Oficial Windows](./AndroProject_Installer/README.md)
- [Integración Kali / Termux](./scripts/kali/README-KALI-TERMUX.md)
- [Ficha de Compilación Windows (23/11/2026)](./docs/releases/windows-local-20261123.md)

<details>
<summary><strong>Code Signing &amp; Privacy Policy (SignPath.io)</strong></summary>

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **Team roles**:
  - **Committers &amp; Authors**: [@emmahiguita](https://github.com/emmahiguita)
  - **Reviewers &amp; Approvers**: [@emmahiguita](https://github.com/emmahiguita)
- **Privacy policy**: This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. Local device telemetry and screen mirroring operate strictly over the user's own USB/LAN connection.

</details>
