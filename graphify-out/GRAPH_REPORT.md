# Graph Report - AndroProject_Dev  (2026-12-29)

## Corpus Check
- 251 files · ~407,705 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1633 nodes · 3140 edges · 153 communities (135 shown, 18 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 137 edges (avg confidence: 0.79)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `db5deb84`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- types.ts
- safeExec
- devDependencies
- config.ts
- CommandResult
- DashboardAppsPanel.tsx
- webrtc.py
- tools
- validation.ts
- compilerOptions
- andro.ps1
- main.js
- route.ts
- route.ts
- FeatureErrorBoundary
- page.tsx
- IDeviceService
- layout.tsx
- route.ts
- eslint.config.mjs
- next.config.ts
- next-env.d.ts
- postcss.config.mjs
- tailwind.config.ts
- auto-install-kali-complete.sh
- check-mobile.sh
- create-shortcuts.sh
- AppShell.tsx
- INSTALL-OPPO-DIRECTO.sh
- setup-vnc-password.sh
- start-desktop.sh
- start-kali-vnc.sh
- transfer-to-phone.sh
- NavSection
- create_shortcut.ps1
- hashcat.ps1
- payload.ps1
- phone_status.ps1
- scan.ps1
- start.ps1
- stop.ps1
- 📱 Instrucciones para Descargar e Instalar en Oppo
- route.ts
- samsung-watchdog.ps1
- detect.ts
- debloat-driver.ps1
- AndroidProject 📱⚡
- apps_catalog.rs
- AndroProject - Instalador Oficial
- samsung-adb.ps1
- AGENTS.md
- route.ts
- paths.rs
- Button.tsx
- page.tsx
- 🔧 Solución de Problemas
- Header.tsx
- useAdbConnection.ts
- 📱 Crear Accesos Directos en Android
- stream-diagnostic.mjs
- route.ts
- 📋 Requisitos Previos
- AirPlayReceiverEngine
- index.ts
- 🚀 Instalación Rápida
- build
- ProjectionCanvas.tsx
- scripts
- DeviceInfo
- DeviceInfo
- package.json
- 🎮 Modos de Uso
- 🔧 Solución de Problemas
- samsung-watchdog.ps1
- Capability
- execute
- 🔧 Solución de Problemas
- scrcpy-engine.ts
- scrcpy-engine.ts
- DashboardView.tsx
- useRescueSync.ts
- Value
- windows-schema.json
- ViewShell.tsx
- tauri-bridge.ts
- stream.ts
- run
- navigation.rs
- 📋 Requisitos Previos
- PermissionEntry
- route.ts
- dashboard-components.tsx
- getLockFile
- apps_catalog.rs
- NavSection
- 🔧 Solución de Problemas
- apps_catalog.rs
- fetch_telemetry
- ProjectionToolbar.tsx
- 📱 Crear Accesos Directos en Android
- Value
- Value
- DeviceFrame.tsx
- run_adb
- threat_forensics.rs
- 🔧 Solución de Problemas
- .resolve
- 🚀 Instalación Rápida
- 🎮 Modos de Uso
- action_named
- query
- Header.tsx
- AppShell.tsx
- useAdbConnection.ts
- extract
- useSystemLogs.ts
- tauri-bridge.ts
- A30WifiRadio.tsx
- get_or_start_session
- IosStudioPanel.tsx
- useRescueSync.ts
- telemetry.rs
- ProjectionToolbar.tsx
- useProjectionActions.ts
- build_router
- Capability

## God Nodes (most connected - your core abstractions)
1. `apiUrl()` - 90 edges
2. `DeviceInfo` - 53 edges
3. `useTheme()` - 39 edges
4. `useAppStore` - 36 edges
5. `silent_cmd()` - 30 edges
6. `adb_shell()` - 28 edges
7. `Button()` - 28 edges
8. `run_adb()` - 22 edges
9. `safe_serial()` - 20 edges
10. `useActions()` - 19 edges

## Surprising Connections (you probably didn't know these)
- `rust_app_action_fast()` --calls--> `is_critical_system_package()`  [INFERRED]
  androproject-gui/src-tauri/src/apps_native.rs → androproject-gui/src-tauri/src/apps_policy.rs
- `rust_app_action_fast()` --calls--> `is_valid_package()`  [INFERRED]
  androproject-gui/src-tauri/src/apps_native.rs → androproject-gui/src-tauri/src/apps_policy.rs
- `post_actions()` --calls--> `handle_get_adb_status()`  [INFERRED]
  androproject-gui/src-tauri/src/server/actions_api.rs → androproject-gui/src-tauri/src/server/extra_actions.rs
- `post_actions()` --calls--> `adb_bin()`  [INFERRED]
  androproject-gui/src-tauri/src/server/actions_api.rs → androproject-gui/src-tauri/src/server/paths.rs
- `post_actions()` --calls--> `adb_shell()`  [INFERRED]
  androproject-gui/src-tauri/src/server/actions_api.rs → androproject-gui/src-tauri/src/server/paths.rs

## Import Cycles
- None detected.

## Communities (153 total, 18 thin omitted)

### Community 0 - "types.ts"
Cohesion: 0.11
Nodes (17): app, security, windows, withGlobalTauri, build, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 1 - "safeExec"
Cohesion: 0.23
Nodes (13): DeviceInfoPanel(), DeviceInfoPanelProps, ToggleRow(), ToolButton(), formatTime(), ProjectionToolsCard(), ProjectionToolsCardProps, VisionNanoStudioCard() (+5 more)

### Community 2 - "devDependencies"
Cohesion: 0.13
Nodes (14): anyOf, definitions, Number, Target, Value, description, anyOf, description (+6 more)

### Community 3 - "config.ts"
Cohesion: 0.19
Nodes (10): fastboot(), Drop, Json, Multipart, PathBuf, String, Value, run() (+2 more)

### Community 4 - "CommandResult"
Cohesion: 0.19
Nodes (24): capture_frame(), dispatch_action(), ensure_worker(), keyevent(), LiveWorker, log_diag(), pmd3_python(), request() (+16 more)

### Community 5 - "DashboardAppsPanel.tsx"
Cohesion: 0.17
Nodes (13): DeviceFrame(), EmptyState(), EmptyStateProps, MobileProjection(), MobileProjectionProps, SplitDivider(), SplitDividerProps, ProjectionView() (+5 more)

### Community 6 - "webrtc.py"
Cohesion: 0.06
Nodes (35): BaseModel, FastAPI, MediaStreamTrack, ndarray, RTCConfiguration, RTCSessionDescription, offer(), OfferParameters (+27 more)

### Community 7 - "tools"
Cohesion: 0.07
Nodes (29): agent, linux, instructions, model, permission, prompt, steps, bash (+21 more)

### Community 8 - "validation.ts"
Cohesion: 0.36
Nodes (11): diagnose(), Value, adb_bin(), captures_dir(), fastboot_bin(), home_dir(), PathBuf, scrcpy_bin() (+3 more)

### Community 9 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowJs, esModuleInterop, incremental, isolatedModules, jsx, lib, module (+11 more)

### Community 10 - "andro.ps1"
Cohesion: 0.10
Nodes (38): Badge(), Button(), ButtonProps, ButtonSize, ButtonVariant, sizeClasses, variantClasses, Card() (+30 more)

### Community 11 - "main.js"
Cohesion: 0.15
Nodes (13): definitions, Number, PermissionEntry, Target, Value, anyOf, description, anyOf (+5 more)

### Community 12 - "route.ts"
Cohesion: 0.21
Nodes (12): engineAvailable(), PRESETS, CliEngineSelector(), CliEngineSelectorProps, DiscoveryState, InjectorMode, SkillSummary, CliResponseViewer() (+4 more)

### Community 13 - "route.ts"
Cohesion: 0.10
Nodes (37): adb_bin(), adb_key_fast(), adb_list_devices_fast(), FastDevice, launch_multi_scrcpy_native(), PathBuf, Result, String (+29 more)

### Community 14 - "FeatureErrorBoundary"
Cohesion: 0.22
Nodes (3): FeatureErrorBoundary, Props, State

### Community 15 - "page.tsx"
Cohesion: 0.13
Nodes (29): CameraRefsBundle, captureVideoSnapshot(), disposeCameraResources(), listVideoInputs(), requestCameraStream(), resetCameraZoom(), startWebmRecording(), CameraActivityLogs() (+21 more)

### Community 17 - "IDeviceService"
Cohesion: 0.07
Nodes (27): 1. Interfaz Gráfica (Recomendado), 2. Línea de Comandos, 3. VNC (Conexión Remota), 🔄 Actualización, ⌨️ Comandos Rápidos, 📱 Crear Accesos Directos en Android, "Dependencias no instaladas", En tu dispositivo Android: (+19 more)

### Community 18 - "layout.tsx"
Cohesion: 0.29
Nodes (18): adb(), adb-sh(), Connect-Phone(), Ensure-Connected(), Enter-MSF(), Enter-Shell(), Invoke-Tool(), Open-VNC() (+10 more)

### Community 19 - "route.ts"
Cohesion: 0.16
Nodes (27): LogcatConsoleView(), LogcatConsoleViewProps, LogcatCrashVault(), LogcatCrashVaultProps, LogcatHeaderBar(), LogcatHeaderBarProps, buildActiveAppDiagnosis(), DeduplicatedCrash (+19 more)

### Community 26 - "auto-install-kali-complete.sh"
Cohesion: 0.17
Nodes (10): Get-DeviceWifiIp(), Get-MdnsTargets(), Get-WirelessAttachedDevices(), Invoke-Adb(), Invoke-DeviceHardening(), Start-Projection(), Stop-ScrcpyIfRunning(), Test-AdbHealth() (+2 more)

### Community 27 - "check-mobile.sh"
Cohesion: 0.13
Nodes (14): 1. Conectar tu Oppo a la misma red WiFi, 2. Abrir Termux en tu Oppo, 3. Dar permisos de almacenamiento, 4. Descargar el script de instalación, 5. Dar permisos de ejecución, 6. Ejecutar la instalación, 📦 Archivos Disponibles para Descargar:, 🚀 Después de la Instalación: (+6 more)

### Community 28 - "create-shortcuts.sh"
Cohesion: 0.15
Nodes (13): Acceso Directo Manual, 🔄 Actualización, ⌨️ Comandos Rápidos (Aliases), 🤝 Contribuciones, 📱 Crear Accesos Directos en Android, Kali Linux en Termux - Instalación Automatizada, ⚖️ Licencia, ⚠️ Notas Importantes (+5 more)

### Community 29 - "AppShell.tsx"
Cohesion: 0.19
Nodes (14): FileListQuery, get_app_icon(), get_upload_file(), post_apps(), IntoResponse, Json, Option, Query (+6 more)

### Community 30 - "INSTALL-OPPO-DIRECTO.sh"
Cohesion: 0.32
Nodes (3): Get-Category(), Get-PackageSnapshot(), Invoke-Adb()

### Community 31 - "setup-vnc-password.sh"
Cohesion: 0.39
Nodes (6): Get-OnlineDevices(), Get-WifiIp(), Invoke-Adb(), Invoke-Hardening(), Start-RescueScrcpy(), Stop-Scrcpy()

### Community 32 - "start-desktop.sh"
Cohesion: 0.17
Nodes (18): is_dangerous_shell(), json_ok(), post_actions(), IntoResponse, Json, StatusCode, Value, build_screen_args() (+10 more)

### Community 34 - "transfer-to-phone.sh"
Cohesion: 0.17
Nodes (25): decode_b64(), install_ipa(), list_proc_map(), HashMap, Option, Path, Result, String (+17 more)

### Community 36 - "NavSection"
Cohesion: 0.24
Nodes (13): canonical_file(), delete(), download(), FileRequest, PartialFile, quote(), Drop, Json (+5 more)

### Community 37 - "create_shortcut.ps1"
Cohesion: 0.22
Nodes (14): get_config(), get_device(), get_device_image(), list_adb_devices(), Json, Option, Query, Response (+6 more)

### Community 38 - "hashcat.ps1"
Cohesion: 0.18
Nodes (13): RealAppIcon(), RealAppIconProps, APP_COLORS, AppsFilterDash, computeDeviceTelemetry(), DeviceTelemetrySummary, getAppColor(), parseTempNum() (+5 more)

### Community 49 - "route.ts"
Cohesion: 0.12
Nodes (31): CachedList, CachedScreen, CachedTelemetry, capture_screen_png(), fetch_telemetry(), list_apps(), list_devices(), resolve_pmd3() (+23 more)

### Community 51 - "detect.ts"
Cohesion: 0.26
Nodes (10): metadata, applyTheme(), getServerTheme(), getTheme(), subscribeToTheme(), Theme, ThemeContext, ThemeContextValue (+2 more)

### Community 53 - "AndroidProject 📱⚡"
Cohesion: 0.29
Nodes (6): AndroidProject 📱⚡, 🚀 Características Principales, ⚙️ Instalación (Entorno de Desarrollo), 🛡️ Seguridad y Arquitectura, 💻 Tecnologías Utilizadas, 📸 Vistazo al Dashboard

### Community 54 - "apps_catalog.rs"
Cohesion: 0.28
Nodes (11): action(), finalized(), finished(), Recording, request_close(), Child, Path, PathBuf (+3 more)

### Community 55 - "AndroProject - Instalador Oficial"
Cohesion: 0.20
Nodes (8): Archivos del constructor, Compilar desde el repositorio, Instalador de ANDRO-IOS para Windows, ANDRO-IOS para Windows · 23 de noviembre de 2026, Archivos de la edición, Cambios y comprobaciones, Código del proyecto, Firma de esta compilación

### Community 59 - "route.ts"
Cohesion: 0.18
Nodes (10): name, private, scripts, build, dev, electron, electron:build, electron:dev (+2 more)

### Community 60 - "paths.rs"
Cohesion: 0.29
Nodes (11): inspect_ui(), parse_center(), parse_ui_nodes(), Json, Option, Query, StatusCode, Value (+3 more)

### Community 61 - "Button.tsx"
Cohesion: 0.04
Nodes (46): dependencies, lucide-react, multicast-dns, next, react-dom, @yume-chan/adb, @yume-chan/adb-scrcpy, @yume-chan/adb-server-node-tcp (+38 more)

### Community 62 - "page.tsx"
Cohesion: 0.14
Nodes (22): AnimScales, DeviceData, DeviceListItem, DiagnosticsData, DiagnosticsStorage, GpuTweaks, AppsFilter, AppsSlice (+14 more)

### Community 63 - "🔧 Solución de Problemas"
Cohesion: 0.47
Nodes (5): DriverRequest, Json, String, Value, run()

### Community 64 - "Header.tsx"
Cohesion: 0.42
Nodes (10): parse_colon_components(), parse_device_admins(), parse_launcher_packages(), parse_pkg_lines(), parse_third_party_packages(), HashSet, String, Value (+2 more)

### Community 65 - "useAdbConnection.ts"
Cohesion: 0.36
Nodes (8): connect(), open(), Child, Option, Result, String, TcpStream, Transport

### Community 66 - "📱 Crear Accesos Directos en Android"
Cohesion: 0.31
Nodes (14): handle(), has_scripts(), recommended_smp(), resolve_vm_folder(), rpc_json(), Option, PathBuf, Result (+6 more)

### Community 67 - "stream-diagnostic.mjs"
Cohesion: 0.33
Nodes (12): install_apk_native(), launch_avd(), launch_scrcpy_native(), list_avds(), resolve_adb_bin(), resolve_emulator_bin(), resolve_scrcpy_bin(), Option (+4 more)

### Community 68 - "route.ts"
Cohesion: 0.36
Nodes (6): key_code(), Option, Result, String, send(), validate()

### Community 69 - "📋 Requisitos Previos"
Cohesion: 0.16
Nodes (17): clamp_output(), discover(), execute(), Json, StatusCode, String, Value, is_safe_skill_id() (+9 more)

### Community 72 - "AirPlayReceiverEngine"
Cohesion: 0.20
Nodes (10): properties, type, default, description, type, identifier, local, remote (+2 more)

### Community 73 - "index.ts"
Cohesion: 0.15
Nodes (17): filterAndSortApps(), formatBytes(), formatDate(), getErrorMessage(), AppInstallerPanel(), AppInstallerPanelProps, AppCard(), AppItemProps (+9 more)

### Community 74 - "🚀 Instalación Rápida"
Cohesion: 0.12
Nodes (15): 10. Código duplicado / deuda, 11. Matriz SOLID (resumen), 12. Plan de corrección aplicado, 13. Validación en vivo (iPhone 15 Pro · iOS 26.6 · USB) — 2026-12-07, 14. Validación final (binario release nuevo) — 2026-12-07 21:26, 1. Resumen ejecutivo, 2. Tabla maestra de hallazgos, 3. Arquitectura encontrada (real) (+7 more)

### Community 75 - "build"
Cohesion: 0.20
Nodes (10): $ref, description, items, type, uniqueItems, description, items, type (+2 more)

### Community 76 - "ProjectionCanvas.tsx"
Cohesion: 0.20
Nodes (10): type, webviews, windows, items, description, items, type, description (+2 more)

### Community 77 - "scripts"
Cohesion: 0.20
Nodes (10): properties, type, default, description, type, identifier, local, remote (+2 more)

### Community 78 - "DeviceInfo"
Cohesion: 0.31
Nodes (8): cleanup_zombie_andro_ios(), focus_existing_window(), main(), open_device_popout(), report_startup_error(), Result, String, AppHandle

### Community 79 - "DeviceInfo"
Cohesion: 0.10
Nodes (32): IOSMirrorPage(), PopoutContent(), AirPlayStudioCard(), buildDragSwipePayload(), buildWheelSwipePayload(), clamp(), clamp01(), DevicePoint (+24 more)

### Community 80 - "package.json"
Cohesion: 0.20
Nodes (10): $ref, description, items, type, uniqueItems, description, items, type (+2 more)

### Community 81 - "🎮 Modos de Uso"
Cohesion: 0.50
Nodes (4): 1. Proyección Multi-Pantalla Concurrente (60 FPS WebCodecs H.264), 2. Panel Principal y Telemetría en Tiempo Real, 3. Gestor de Arranque, Bootloader, Particiones Fastboot y Sideload, Capturas Reales Actualizadas

### Community 82 - "🔧 Solución de Problemas"
Cohesion: 0.29
Nodes (6): Auditoría de ANDRO-IOS para Windows · 25 de noviembre de 2026, Certificado, Hallazgos que conviene corregir primero, Qué se comprobó, Referencias del código, Resultados por módulo

### Community 83 - "samsung-watchdog.ps1"
Cohesion: 0.20
Nodes (10): type, webviews, windows, items, description, items, type, description (+2 more)

### Community 84 - "Capability"
Cohesion: 0.23
Nodes (9): FlashPartitionSpec, PARTITIONS, FlasherBootloaderPanel(), FlasherBootloaderPanelProps, BOOTABLE_PARTITIONS, FlasherImagePanel(), FlasherImagePanelProps, FlasherLiveMonitor() (+1 more)

### Community 85 - "execute"
Cohesion: 0.15
Nodes (13): BadgeProps, BadgeSize, BadgeTone, sizeClasses, toneClasses, Input(), InputProps, DriverScanReport (+5 more)

### Community 86 - "🔧 Solución de Problemas"
Cohesion: 0.43
Nodes (7): control(), disconnect(), discover(), enumerate(), String, Value, run_adb()

### Community 87 - "scrcpy-engine.ts"
Cohesion: 0.25
Nodes (8): description, properties, required, type, CapabilityRemote, urls, description, type

### Community 88 - "scrcpy-engine.ts"
Cohesion: 0.25
Nodes (8): description, properties, required, type, CapabilityRemote, urls, description, type

### Community 91 - "DashboardView.tsx"
Cohesion: 0.21
Nodes (13): info(), Value, run(), AsRef, OsStr, silent_cmd(), attend_boot(), launch_direct() (+5 more)

### Community 94 - "useRescueSync.ts"
Cohesion: 0.27
Nodes (7): ViewShell(), ConfigRow(), QuickNavBtn(), DeviceSettingsPanel(), DeviceSettingsPanelProps, LiveAndroidSettings, ConfigViewProps

### Community 95 - "Value"
Cohesion: 0.32
Nodes (12): check(), last_spawn(), Child, HashMap, Instant, Mutex, String, Value (+4 more)

### Community 97 - "windows-schema.json"
Cohesion: 0.40
Nodes (4): anyOf, description, $schema, title

### Community 98 - "ViewShell.tsx"
Cohesion: 0.50
Nodes (4): default, description, type, description

### Community 99 - "tauri-bridge.ts"
Cohesion: 0.50
Nodes (4): description, required, type, Capability

### Community 100 - "stream.ts"
Cohesion: 0.67
Nodes (3): Identifier, description, oneOf

### Community 101 - "run"
Cohesion: 0.27
Nodes (8): discovery_reports_adb_executable_status(), missing_api_returns_json(), rejects_missing_key_and_invalid_android_settings(), Request, StatusCode, Vec, send(), Body

### Community 102 - "navigation.rs"
Cohesion: 0.23
Nodes (12): install(), receive(), Drop, Json, Multipart, PathBuf, Result, StatusCode (+4 more)

### Community 104 - "📋 Requisitos Previos"
Cohesion: 0.32
Nodes (12): cli_exists(), decode_chunked(), discover_engines(), local_http_json(), resolve_claude_cmd(), Option, Result, String (+4 more)

### Community 106 - "PermissionEntry"
Cohesion: 0.18
Nodes (12): DeviceScreenTile, DeviceScreenTileProps, MultiScreenGridProps, AppsViewProps, CurarViewProps, FlasherViewProps, TurboBoostPanelProps, OptimizerViewProps (+4 more)

### Community 115 - "route.ts"
Cohesion: 0.20
Nodes (9): 1. Vistas Reales Actualizadas (Hardware Físico), 2. Mapa de Flujo: Proyección Android 60 FPS + Multi-Pantalla, 3. Mapa de Flujo: Ecosistema iOS desde Windows, 4. Mapa de Flujo: Root, Bootloader y Seguridad de Apps (Android), 5. Grafo de Conocimiento del Repositorio, Flasheador Fastboot, Bootloader y Estado Root, Mapa de Arquitectura y Flujos — AndroProject, Multi-Pantalla en Vivo (`SM-A307G` + `CPH2557` a 60 FPS WebCodecs H.264) (+1 more)

### Community 116 - "dashboard-components.tsx"
Cohesion: 0.24
Nodes (12): apply(), Value, status(), foreground(), read(), Value, apply(), apply_perf_profile() (+4 more)

### Community 117 - "getLockFile"
Cohesion: 0.20
Nodes (8): Code signing policy, Compilación de Windows del 23 de noviembre de 2026, Demos en Video (Transmisión Móvil & Suite Dark/Light), Demos en Vivo (Reproducción Automática en GitHub), Documentación Completa, Explicación de Funciones por Módulo (100% Rust Nativo), Mapa de Arquitectura y Flujos (100% Rust Backend · Cero Node.js / Cero Python), Modo Oscuro 2026 vs Modo Claro

### Community 118 - "apps_catalog.rs"
Cohesion: 0.67
Nodes (3): PermissionEntry, anyOf, description

### Community 120 - "NavSection"
Cohesion: 0.19
Nodes (10): groups, NavItemDef, Sidebar(), SidebarProps, UseStreamTrackerProps, ViewShellProps, DashboardViewProps, NavSection (+2 more)

### Community 121 - "🔧 Solución de Problemas"
Cohesion: 0.39
Nodes (7): detect_gpu_family(), get_gpu_info(), post_gpu_action(), Json, Query, StatusCode, Value

### Community 122 - "apps_catalog.rs"
Cohesion: 0.31
Nodes (12): fetch_apk_stats(), friendly_name(), list_apps(), parse_launcher_set(), parse_overlay_set(), parse_pkg_paths(), parse_pkg_set(), HashMap (+4 more)

### Community 123 - "fetch_telemetry"
Cohesion: 0.67
Nodes (3): Identifier, description, oneOf

### Community 124 - "ProjectionToolbar.tsx"
Cohesion: 0.17
Nodes (23): react, Page(), MultiScreenGrid(), QuickAction(), QuickActionProps, ThemeProps, ArchivosView(), CliInjectorView() (+15 more)

### Community 125 - "📱 Crear Accesos Directos en Android"
Cohesion: 0.50
Nodes (7): do_hid(), emit(), encode_frame(), grab_png(), main(), press_btn(), run_one()

### Community 126 - "Value"
Cohesion: 0.43
Nodes (6): clean_safe_whitespace(), collect_paths(), list_srp_symbols(), main(), Elimina trailing spaces y >2 líneas en blanco seguidas sin alterar código., Identifica símbolos principales para guiar extracción modular SRP.

### Community 127 - "Value"
Cohesion: 0.50
Nodes (4): default, description, type, description

### Community 128 - "DeviceFrame.tsx"
Cohesion: 0.27
Nodes (7): DeviceFrameProps, KEY_TO_ANDROID, DeviceFrameHeader(), DeviceFrameHeaderProps, fmtTime(), DeviceNavControls(), DeviceNavControlsProps

### Community 129 - "run_adb"
Cohesion: 0.18
Nodes (18): get_airplay(), get_drivers(), get_ios(), get_logcat(), get_security_scan(), post_airplay(), post_flash(), IntoResponse (+10 more)

### Community 130 - "threat_forensics.rs"
Cohesion: 0.28
Nodes (14): collect_forensics(), explain_forensics_ai(), extract_field(), extract_line_val(), ForensicsQuery, get_forensics(), Json, Option (+6 more)

### Community 131 - "🔧 Solución de Problemas"
Cohesion: 0.40
Nodes (5): El script no se ejecuta, Error de conexión VNC, Espacio insuficiente, La interfaz gráfica no inicia, 🔧 Solución de Problemas

### Community 134 - "🚀 Instalación Rápida"
Cohesion: 0.50
Nodes (4): 🚀 Instalación Rápida, Paso 1: Dar permisos de almacenamiento a Termux, Paso 2: Copiar el script de instalación, Paso 3: Ejecutar el script de instalación

### Community 135 - "🎮 Modos de Uso"
Cohesion: 0.50
Nodes (4): 🎮 Modos de Uso, Opción 1: Interfaz Gráfica (termux-x11) - Recomendado, Opción 2: Interfaz Gráfica (VNC), Opción 3: Línea de Comandos

### Community 136 - "action_named"
Cohesion: 0.36
Nodes (11): action(), action_named(), cleanup_stale_uxplay(), fix_windows_network(), receiver_path(), Option, PathBuf, String (+3 more)

### Community 137 - "query"
Cohesion: 0.29
Nodes (9): ios_usb(), query(), AsRef, OsStr, Result, String, Value, Vec (+1 more)

### Community 138 - "Header.tsx"
Cohesion: 0.36
Nodes (8): DeviceManagerDropdown(), DeviceManagerDropdownProps, Header(), HeaderProps, useAppTheme(), RegisteredDevice, RescueSyncConfig, RescueSyncStatus

### Community 139 - "AppShell.tsx"
Cohesion: 0.31
Nodes (6): AppShell(), AutoDetectionToast(), AutoDetectionToastProps, useStreamTracker(), WirelessConnectModal(), WirelessConnectModalProps

### Community 140 - "useAdbConnection.ts"
Cohesion: 0.54
Nodes (6): AdbDevice, AdbStatusResponse, loadRegisteredDevices(), postAdbAction(), saveRegisteredDevices(), useAdbConnection()

### Community 141 - "extract"
Cohesion: 0.25
Nodes (6): extract(), Extraction, Drop, PathBuf, Value, Vec

### Community 142 - "useSystemLogs.ts"
Cohesion: 0.38
Nodes (6): AppShellProps, SystemLogs, createSystemLogEntry(), SystemLogType, useSystemLogs(), UseSystemLogsResult

### Community 143 - "tauri-bridge.ts"
Cohesion: 0.38
Nodes (6): getTauri(), invokeRust(), isTauriDesktop(), NativeAppInfo, NativeDeviceMetrics, TauriInternals

### Community 144 - "A30WifiRadio.tsx"
Cohesion: 0.47
Nodes (5): A30WifiRadio(), A30WifiRadioProps, postAction(), RadioState, readSaved()

### Community 145 - "get_or_start_session"
Cohesion: 0.13
Nodes (26): ControlPayload, post_control(), Json, Option, Query, Response, String, Value (+18 more)

### Community 146 - "IosStudioPanel.tsx"
Cohesion: 0.53
Nodes (4): IosStudioState, Props, VphoneQuickControls(), VphoneState

### Community 147 - "useRescueSync.ts"
Cohesion: 0.53
Nodes (5): DEFAULT_CONFIG, extractIp(), loadConfig(), postAction(), useRescueSync()

### Community 148 - "telemetry.rs"
Cohesion: 0.33
Nodes (4): cpu_percent(), fetch_telemetry(), Option, Value

### Community 149 - "ProjectionToolbar.tsx"
Cohesion: 0.67
Nodes (3): fmtTime(), ProjectionToolbar(), ProjectionToolbarProps

### Community 158 - "build_router"
Cohesion: 0.50
Nodes (4): build_router(), Result, start_embedded_server(), Router

### Community 168 - "Capability"
Cohesion: 0.50
Nodes (4): description, required, type, Capability

## Knowledge Gaps
- **376 isolated node(s):** `eslintConfig`, `nextConfig`, `name`, `version`, `description` (+371 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `silent_cmd()` connect `DashboardView.tsx` to `start-desktop.sh`, `useAdbConnection.ts`, `📱 Crear Accesos Directos en Android`, `config.ts`, `CommandResult`, `create_shortcut.ps1`, `run_adb`, `validation.ts`, `action_named`, `query`, `📋 Requisitos Previos`, `route.ts`, `route.ts`, `🔧 Solución de Problemas`, `apps_catalog.rs`, `Value`, `🔧 Solución de Problemas`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Why does `dependencies` connect `Button.tsx` to `ProjectionToolbar.tsx`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **Why does `react` connect `ProjectionToolbar.tsx` to `Button.tsx`?**
  _High betweenness centrality (0.018) - this node is a cross-community bridge._
- **Are the 25 inferred relationships involving `silent_cmd()` (e.g. with `post_actions()` and `action_named()`) actually correct?**
  _`silent_cmd()` has 25 INFERRED edges - model-reasoned connections that need verification._
- **What connects `eslintConfig`, `NOTE: This file should not be edited`, `nextConfig` to the rest of the system?**
  _392 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `types.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.1111111111111111 - nodes in this community are weakly interconnected._
- **Should `devDependencies` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._