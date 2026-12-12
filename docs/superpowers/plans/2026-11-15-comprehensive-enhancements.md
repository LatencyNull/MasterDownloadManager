# Plan de Implementación de Mejoras Integrales en Master Download Manager

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implementar de manera ordenada y modular todas las mejoras identificadas en la auditoría técnica de Master Download Manager: limpieza de código muerto y dependencias residuales, optimización drástica de binario (LTO/strip), buffers I/O en disco para alta velocidad, frame pacing de GPU, soporte para rutas largas (`MAX_PATH`), refresco de URLs expiradas (HTTP 403/410), selector/re-carrera de IPs CDN más rápidas, controles rápidos de velocidad, automatizaciones post-descarga e internacionalización completa.

**Architecture:** El trabajo se divide en 4 fases progresivas:
1. Higiene del código y eliminación de artefactos residuales (sin riesgo de rotura).
2. Optimización de compilación de binario en `Cargo.toml`, buffers I/O de disco en `crates/engine` y pacing de renderizado en `crates/app`.
3. Corrección de robustez (rutas largas de Windows `\\?\`, transición consistente de categorías y unificación i18n).
4. Nuevas capacidades del motor y UI (refresco de URL expirada, carrera forzada de IPs CDN en `dns.rs`, widget de límite de velocidad y acciones post-descarga).

**Tech Stack:** Rust (edición 2021), Tokio, Reqwest / Hyper, egui / eframe, Win32 API (`windows` crate), NTFS sparse files.

**Spec:** Auditoría técnica previa detallada en la conversación (secciones A: Qué agregar, B: Qué quitar, C: Qué optimizar, D: Fallos detectados con sentido).

---

## Global Constraints

- Compilación 100% limpia sin advertencias (`warnings`) ni regresiones en los tests existentes (`cargo test --workspace`).
- Compatibilidad estricta con Windows 10 y Windows 11 (NTFS, Win32 APIs).
- Cero dependencias rotas; mantener la estabilidad del modo portable (`MasterDownloadManager-Portable`).
- Mantener el diseño visual Fluent UI personalizado en `modern_ui.rs` con la paleta de colores azul/cian integrada.

## Review Focus

1. **Persistencia de archivos parciales al refrescar URLs:** Al actualizar un enlace caducado (403/410), el archivo `.part` existente debe conservarse íntegramente y los nuevos segmentos deben continuar desde los bytes no descargados.
2. **Concurrencia en I/O Buffering:** El buffer intermedio de disco de 1 MB no debe provocar pérdidas de datos ni carreras entre segmentos concurrentes al cerrarse o pausarse la descarga.
3. **Manejo de rutas de Windows > 260 caracteres:** Las llamadas al sistema de archivos deben anteponer `\\?\` de forma transparente sin duplicar barras ni corromper rutas relativas.
4. **Re-carrera de IPs CDN en `dns.rs`:** Invalidar la IP ganadora previa debe forzar una resolución fresca sin bloquear el hilo principal ni colgar conexiones HTTP activas de otros segmentos.
5. **Transición limpia entre Categorías y Carpeta Única:** Si una descarga se pausó en modo categorías y se reanuda en modo carpeta única, el destino final debe permanecer predecible y accesible desde el botón "Abrir carpeta".

---

## Tareas de Implementación

### Fase 1: Limpieza de Código Muerto y Artefactos Residuales

#### Task 1: Limpieza de Código Muerto y Warnings en `crates/app`
**Files:**
- Modify: `crates/app/src/win32.rs`
- Modify: `crates/app/src/dialogs.rs`
- Modify: `crates/app/src/icons.rs`
- Modify: `crates/app/src/winui.rs`

**Interfaces:**
- Consumes: Declaraciones Win32 internas.
- Produces: Módulos limpios sin advertencias de compilación (`unused`).

- [ ] **Step 1: Inspeccionar y eliminar funciones no utilizadas en `win32.rs`**
  Eliminar `own_capture`, `OwnWindow`, `DRAGGING`, `DRAG_ENDED`, `drag_file_out`, `release_button`, `drag_on_this_thread`, `with_shared_input`, `OleInitialize`, `OleUninitialize` que no tienen llamadas en el proyecto.
- [ ] **Step 2: Eliminar campo huérfano `category_open: bool` en `dialogs.rs` y variantes huérfanas en `icons.rs` y `winui.rs`**
- [ ] **Step 3: Compilar y verificar que no hay warnings**
  Run: `cargo check -p master-download-manager-app`
  Expected: Cero advertencias (`0 warnings`).
- [ ] **Step 4: Ejecutar tests existentes de app**
  Run: `cargo test -p master-download-manager-app`
  Expected: Todos los tests pasan.
- [ ] **Step 5: Commit**
  `git commit -m "refactor(app): remove unused win32 stubs and dead fields"`

#### Task 2: Eliminación de Carpetas y Scripts Residuales Upstream
**Files:**
- Remove: `website/`
- Remove: `tools/safari/`
- Remove: `tools/lab/`
- Remove: `tools/contributors.py`

**Interfaces:**
- Consumes: Ninguna.
- Produces: Árbol de repositorio limpio y sin artefactos del autor original.

- [ ] **Step 1: Enviar carpetas obsoletas a la papelera o eliminarlas de git**
- [ ] **Step 2: Verificar que el workspace compila limpiamente sin ellos**
  Run: `cargo check --workspace`
  Expected: Éxito total.
- [ ] **Step 3: Commit**
  `git commit -m "chore: remove unused legacy website, safari scripts and lab VM tools"`

---

### Fase 2: Optimización de Binario y Rendimiento

#### Task 3: Optimización del Perfil de Release en `Cargo.toml`
**Files:**
- Modify: `Cargo.toml`

**Interfaces:**
- Produces: Perfil release de Rust con LTO agresivo, abort en panic y strip de símbolos.

- [ ] **Step 1: Configurar directivas en `Cargo.toml`**
  ```toml
  [profile.release]
  opt-level = 3
  lto = "fat"
  codegen-units = 1
  panic = "abort"
  strip = "symbols"
  ```
- [ ] **Step 2: Verificar sintaxis con `cargo check --release`**
- [ ] **Step 3: Commit**
  `git commit -m "build: enable aggressive release profile optimizations (LTO, strip, panic abort)"`

#### Task 4: Buffer de Escritura I/O en Disco en `crates/engine`
**Files:**
- Modify: `crates/engine/src/download.rs`
- Modify: `crates/engine/src/disk.rs`

**Interfaces:**
- Consumes: Flujo de paquetes de red de `reqwest::Response::bytes_stream()`.
- Produces: Escrituras consolidadas de 1 MB alineadas a 4096 bytes en lugar de ráfagas de 8-16 KB.

- [ ] **Step 1: Escribir test unitario de buffer I/O**
  Verificar que los chunks pequeños se acumulan hasta el umbral de 1 MB o hasta el fin del segmento/flush.
- [ ] **Step 2: Implementar estructura de buffering por segmento en `download.rs`**
- [ ] **Step 3: Ejecutar suite de pruebas de `engine`**
  Run: `cargo test -p master-download-manager-engine`
  Expected: PASS.
- [ ] **Step 4: Commit**
  `git commit -m "perf(engine): aggregate network chunks into aligned 1MB write buffers"`

#### Task 5: Frame Pacing y Ahorro de GPU en `crates/app`
**Files:**
- Modify: `crates/app/src/modern_ui.rs`
- Modify: `crates/app/src/app.rs`

**Interfaces:**
- Consumes: `egui::Context`.
- Produces: Tasa de repintado adaptativa: 0 Hz en estado oculto/minimizado en bandeja, y máx 20 FPS durante descargas activas.

- [ ] **Step 1: Ajustar `request_repaint_after` en el ciclo principal de la UI**
- [ ] **Step 2: Verificar en ejecución que la UI sigue fluida y no consume CPU ociosa**
- [ ] **Step 3: Commit**
  `git commit -m "perf(app): throttle egui repaint frequency to 20Hz during active downloads and idle on tray"`

---

### Fase 3: Corrección de Fallos y Robustez

#### Task 6: Soporte para Rutas Largas (`MAX_PATH` > 260 caracteres) en Windows
**Files:**
- Modify: `crates/app/src/naming.rs`
- Modify: `crates/engine/src/disk.rs`

**Interfaces:**
- Consumes: `std::path::Path`, `PathBuf`.
- Produces: `ensure_long_path(path) -> PathBuf` que añade `\\?\` en rutas absolutas de Windows si superan 240 caracteres.

- [ ] **Step 1: Escribir test unitario para `ensure_long_path`**
  Probar rutas con más de 270 caracteres y rutas que ya tengan el prefijo `\\?\`.
- [ ] **Step 2: Implementar la función de normalización de ruta extendida**
- [ ] **Step 3: Ejecutar pruebas unitarias**
  Run: `cargo test -p master-download-manager-app naming`
  Expected: PASS.
- [ ] **Step 4: Commit**
  `git commit -m "fix(fs): support extended length paths exceeding MAX_PATH on Windows"`

#### Task 7: Consistencia en Transición entre Carpeta Única y Categorías
**Files:**
- Modify: `crates/app/src/single_folder.rs`
- Modify: `crates/app/src/dialogs.rs`

**Interfaces:**
- Consumes: Configuración de `single_folder_mode`.
- Produces: Resolución determinista de ruta final para descargas iniciadas antes del cambio de configuración.

- [ ] **Step 1: Escribir test unitario que verifique la preservación de la ruta asignada**
- [ ] **Step 2: Implementar verificación de existencia de ruta previa antes de reasignar**
- [ ] **Step 3: Ejecutar pruebas unitarias de `single_folder`**
  Run: `cargo test -p master-download-manager-app single_folder`
  Expected: PASS.
- [ ] **Step 4: Commit**
  `git commit -m "fix(app): ensure consistent destination path resolution when toggling categories"`

#### Task 8: Internacionalización Completa en Modern UI
**Files:**
- Modify: `crates/app/src/modern_ui.rs`

**Interfaces:**
- Consumes: Catálogo `crate::i18n::t(...)`.
- Produces: Reemplazo de `tr("en", "es")` por llamadas centralizadas al motor de idiomas.

- [ ] **Step 1: Mapear todas las cadenas hardcodeadas de `modern_ui.rs` al catálogo i18n**
- [ ] **Step 2: Verificar cambio dinámico de idioma en español e inglés**
- [ ] **Step 3: Compilar y ejecutar pruebas de i18n**
  Run: `cargo test -p master-download-manager-app`
  Expected: PASS.
- [ ] **Step 4: Commit**
  `git commit -m "i18n(modern_ui): integrate fluent interface with full 86-language catalog"`

---

### Fase 4: Nuevas Funcionalidades del Motor y UI

#### Task 9: Refrescar Enlace de Descarga Caducado (Refresh Expired URL)
**Files:**
- Modify: `crates/engine/src/download.rs`
- Modify: `crates/app/src/app.rs`
- Modify: `crates/app/src/dialogs.rs`

**Interfaces:**
- Consumes: Código de error HTTP 401/403/410 de una descarga parcial.
- Produces: Diálogo modal "Actualizar URL de descarga" y mutación del endpoint en la tarea de descarga preservando `.part`.

- [ ] **Step 1: Escribir test unitario simulando reemplazo de URL en una tarea con segmentos descargados**
- [ ] **Step 2: Implementar método `update_url(new_url)` en la estructura del motor**
- [ ] **Step 3: Agregar comando y diálogo en la UI al hacer clic derecho sobre una descarga fallida por expiración**
- [ ] **Step 4: Probar y verificar que reanuda sin reiniciar a cero**
- [ ] **Step 5: Commit**
  `git commit -m "feat: add refresh expired download URL support for 403/410 errors"`

#### Task 10: Re-carrera de IPs CDN y Selección de DNS en `dns.rs`
**Files:**
- Modify: `crates/engine/src/dns.rs`
- Modify: `crates/app/src/modern_ui.rs`

**Interfaces:**
- Consumes: Lista de IPs devueltas por DNS para un dominio.
- Produces: Método `force_rerace(domain)` que invalida el caché de 300s y re-evalúa la latencia/rendimiento entre todas las IPs del pool CDN.

- [ ] **Step 1: Escribir test unitario para invalidación y re-carrera de IPs en `dns.rs`**
- [ ] **Step 2: Implementar `force_rerace` en el Resolver**
- [ ] **Step 3: Añadir botón "Probar servidor más rápido" en el panel de detalles de descarga de la UI Moderna**
- [ ] **Step 4: Ejecutar tests de `dns`**
  Run: `cargo test -p master-download-manager-engine dns`
  Expected: PASS.
- [ ] **Step 5: Commit**
  `git commit -m "feat(engine): add CDN IP re-race and fastest server selector"`

#### Task 11: Control Rápido de Límite de Velocidad en la UI
**Files:**
- Modify: `crates/app/src/modern_ui.rs`

**Interfaces:**
- Consumes: Controlador de ancho de banda del motor.
- Produces: Control desplegable en la barra inferior con presets rápidos (`Sin límite`, `10 MB/s`, `5 MB/s`, `2 MB/s`, `500 KB/s`).

- [ ] **Step 1: Conectar el preset seleccionado con la configuración global de velocidad**
- [ ] **Step 2: Probar visualmente en la UI que el límite se aplica de inmediato**
- [ ] **Step 3: Commit**
  `git commit -m "feat(ui): add speed limiter quick widget in modern footer"`

#### Task 12: Acciones Automatizadas Post-Descarga
**Files:**
- Modify: `crates/app/src/app.rs`
- Modify: `crates/app/src/dialogs.rs`

**Interfaces:**
- Consumes: Evento `DownloadFinished(path)`.
- Produces: Ejecución condicional de escaneo de Windows Defender (`MpCmdRun.exe`), apagado programado (`shutdown /s /t 60`) o auto-extracción.

- [ ] **Step 1: Escribir test unitario de construcción de comandos de automatización**
- [ ] **Step 2: Conectar las opciones en la configuración y en el diálogo de descarga completa**
- [ ] **Step 3: Commit**
  `git commit -m "feat(app): add post-download automation (Defender scan, shutdown, auto-extract)"`

---

### Fase 5: Compilación Final, Pruebas y Empaquetado Portable

#### Task 13: Compilación Release Optimizada y Verificación Integral
**Files:**
- Output: `MasterDownloadManager-Portable\MasterDownloadManager.exe`

- [ ] **Step 1: Ejecutar toda la suite de pruebas del workspace**
  Run: `cargo test --workspace`
  Expected: 100% PASS sin fallos.
- [ ] **Step 2: Compilar en modo release optimizado con LTO y strip**
  Run: `cargo build --release --bin master-download-manager`
- [ ] **Step 3: Copiar binario a la carpeta Portable y verificar reducción de tamaño**
  Expected: Reducción de ~52.7 MB a < 25 MB.
- [ ] **Step 4: Verificar ejecución funcional del binario portable mediante prueba de humo UI**
- [ ] **Step 5: Commit final**
  `git commit -m "release: v1.1.0 portable build with comprehensive performance and feature upgrades"`
