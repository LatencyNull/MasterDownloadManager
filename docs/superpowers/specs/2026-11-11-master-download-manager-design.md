# Master Download Manager — Documento de Diseño

**Fecha:** 2026-11-11  
**Estado:** Borrador para revisión  
**Base técnica:** Fork de `anefzaoui/misterdownloadmanager` (Rust 2024, `rust-version = 1.98`, licencia GPL-3.0-or-later)  
**Ubicación del repositorio:** `j:\Proyectos IA\Master Download Manager`

---

## 1. Intención y Propósito ("The Why")

Internet Download Manager (IDM) y gestores tradicionales sufren de varios problemas de experiencia de usuario:
1. **Interrupciones constantes**: Ventanas emergentes invasivas que roban el foco de Windows cada vez que hay una actualización.
2. **Tedio al guardar y desorden por extensiones**: Reglas forzadas que dividen las descargas en múltiples subcarpetas (`Compressed`, `Documents`, `Video`, etc.) con diálogos continuos que obligan a confirmar rutas cada vez.
3. **Interfaz anticuada y fragmentada**: Menús estilo Windows 98/XP, tablas rígidas y ventanas flotantes separadas para cada progreso.
4. **Descompresión caótica**: Descomprimir archivos suele esparcir decenas de archivos sueltos en la carpeta de descargas principal.

**Master Download Manager** nace como un fork independiente y moderno de *Mister Download Manager*, manteniendo su potente motor en Rust puro (descargas multi-hilo segmentadas, soporte BitTorrent, Debrid, yt-dlp y extensiones de navegador) pero transformando por completo la experiencia de usuario hacia una herramienta **minimalista, limpia, sin interrupciones y orientada a una carpeta única de descarga**.

---

## 2. Objetivos, No-Objetivos y Anti-Objetivos

### Objetivos (Goals)
1. **Carpeta única sin fricción**: Por defecto, todas las descargas van directamente a una única carpeta configurada por el usuario (ej. `D:\Descargas`), sin crear subcarpetas por extensión ni mostrar diálogos repetitivos de confirmación de ruta.
2. **Interfaz Moderna y Minimalista (Diseño A)**:
   - Ventana única limpia sin barra lateral clásica de categorías.
   - Barra superior con entrada directa para pegar URLs/magnets/videos.
   - Tarjetas de descarga aireadas con barra de progreso moderna con gradiente y panel de detalles integrado (*sparkline* de velocidad e hilos en tiempo real desplegables *inline*, sin ventanas flotantes separadas).
   - Selector rápido de límite de velocidad en 1 clic.
   - Soporte para arrastrar y soltar (dropzone) enlaces o archivos torrent directamente sobre la ventana.
3. **Actualizaciones y notificaciones no invasivas**:
   - Desacoplar el chequeo de actualizaciones del repositorio upstream.
   - Comprobación en segundo plano que solo muestra un aviso discreto en la barra superior (`● v0.5.3 disponible`), sin diálogos modales ni robo de foco.
   - **Aviso visual al terminar descarga**: Si la ventana está minimizada o en segundo plano cuando finaliza una descarga, hacer titilar el icono en la barra de tareas de Windows (mediante la API nativa `FlashWindowEx` con `FLASHW_TRAY | FLASHW_TIMERNOFG`). El titileo alerta al usuario sin robar el foco de lo que esté haciendo y se detiene en cuanto hace clic o activa la ventana.
4. **Historial Inteligente**:
   - Botón accesible `🕘 Historial` para consultar descargas anteriores, pausadas o fallidas.
   - Indicador claro de si el servidor permite reanudar (*HTTP Range*).
   - Capacidad de **Actualizar URL** (`RefreshAddress`) cuando un enlace temporal o token de descarga (Drive, Debrid, hosts de 1 archivo) haya caducado, para continuar la descarga desde el porcentaje actual sin empezar de cero.
5. **Tuerquita de Opciones Rápidas (`⚙`)**:
   - Reemplazar las 12 pestañas abrumadoras de `options.rs` por un panel/drawer accesible con 4 ajustes clave: Carpeta única, Idioma (86 idiomas), Tema (Fluent Dark / Claro), y "Usar como gestor por defecto" (iniciar con Windows + integración de navegadores con estado en vivo de Chrome/Edge/Firefox).
   - Botón secundario `Avanzado` para configuración profunda (Proxy, Debrid, Torrents) solo cuando se requiera.
6. **Descompresión Automática Higiénica**:
   - Botón visible para activar/desactivar la auto-descompresión.
   - Cuando esté activa, forzar siempre la extracción en una carpeta nueva nombrada con el nombre base del archivo (`<carpeta_descargas>\<nombre_archivo>\`), impidiendo que se rieguen archivos sueltos en la carpeta principal.
   - Opción para enviar el archivo comprimido a la Papelera de reciclaje tras descomprimir exitosamente.
7. **Optimización de Disco para Archivos Enormes (40–80 GB)**:
   - Afinar la política de escrituras/flushes en NTFS para descargas gigantescas (juegos, imágenes ISO), reduciendo la presión en la caché de RAM de Windows y minimizando micro-congelamientos durante flushes concurrentes.

### No-Objetivos (Non-Goals)
- No reescribir desde cero el motor de red ni los protocolos (BitTorrent con `mdm-torrent`, debrid con `mdm-debrid`, Native Messaging IPC con `mdm-ipc`/`mdm-nmhost`, extractor seguro con `mdm-extract`). Se preserva y reutiliza el motor probado.
- No mantener fidelidad pixel-a-pixel con el IDM original de 1999 (la interfaz clásica de `winui.rs` se sustituye por la nueva arquitectura visual).
- No admitir arquitecturas web/Electron: se mantiene Rust nativo con `egui 0.37` + `storytold/craft-libs`.

### Anti-Objetivos (Anti-Goals)
- Cero ventanas emergentes automáticas que roben el foco del usuario.
- Cero dispersión de archivos sueltos al descomprimir.
- Cero dependencias de servidores propietarios externos o telemetría invasiva.

---

## 3. Decisiones de Arquitectura y Módulos

### 3.1. Almacenamiento y Rutas (`crates/app/src/model.rs` & `settings.rs`)
- Agregar a `Settings` la opción `single_folder_mode: bool` (por defecto `true`).
- Cuando `single_folder_mode` esté activo:
  - `Category::default_folder(self, downloads: &Path)` retorna siempre `downloads.to_owned()`, ignorando las subcarpetas por tipo (`Compressed`, `Documents`, etc.).
  - El diálogo de descarga simplificado usa directamente la carpeta única.
  - La tuerquita de opciones modifica directamente la carpeta base (`settings.download_dir`).

### 3.2. Experiencia de Usuario y Rediseño Visual (`crates/app/src/`)
- **Ventana Principal (`app.rs`, `chrome.rs`, `winui.rs`)**:
  - Reemplazar la barra de menú superior rígida y la barra de herramientas de iconos antiguos por una cabecera fluida con:
    - Indicador de carpeta única (`📁 D:\Descargas ▾`).
    - Botón de cambio a vista `🕘 Historial`.
    - Selector de límite de velocidad (Normal / 50% / Personalizado).
    - Badge sutil de actualización (`● Update`).
    - Botón de opciones rápidas `⚙`.
  - Caja de captura de URL superior con botón "+ Descargar" y soporte de *drag-and-drop* sobre la ventana.
  - Listado de tarjetas de descarga activas (`dl-card`) con barras de progreso redondeadas con gradiente y acordeón para desplegar el *sparkline* de velocidad y los bloques de hilos en tiempo real (`write_all_at` / conexiones activas).
- **Flujo de Nueva Descarga desde Navegador / Portapapeles**:
  - En lugar de abrir el diálogo modal intrusivo `FileInfo`, mostrar una barra o tarjeta rápida en la parte superior de la ventana principal para confirmar o renombrar el archivo, iniciando automáticamente o con `Enter`.
- **Vista de Historial (`history.rs` / `app.rs`)**:
  - Panel o vista conmutable que lista descargas finalizadas, pausadas o archivadas.
  - Cada elemento muestra tamaño, estado de completitud, indicador de si el servidor admite *Range* y botones de acción rápida: *Reanudar*, *Actualizar URL* (abre diálogo compacto para pegar nuevo enlace cuando el token expire), *Abrir carpeta* o *Limpiar registro*.
- **Tuerquita de Opciones (`winui.rs` / `options.rs`)**:
  - Panel deslizante o diálogo compacto con:
    1. Selector de Carpeta Única de Descargas.
    2. Selector de Idioma (86 idiomas ya disponibles en `i18n/`) y Tema visual.
    3. Switch "Usar como gestor por defecto" (habilita inicio con Windows en bandeja y captura de navegadores).
    4. Diagnóstico visual de navegadores (Chrome, Edge, Firefox) con botón para abrir la tienda de extensiones correspondiente.
    5. Botón `Avanzado...` para acceder a la configuración clásica completa cuando sea indispensable.

### 3.3. Descompresión Automática (`crates/extract/` & `crates/app/src/extractq.rs`)
- En `settings.rs`, configurar por defecto `extract_subfolder = 1` (`mdm_extract::Subfolder::Always`).
- Usar [`base_name`](file:///j:/Proyectos%20IA/Master%20Download%20Manager/crates/extract/src/lib.rs#L190) para que cualquier archivo (`.zip`, `.rar`, `.tar.gz`, `.7z`, divididos `.7z.001` / `.part1.rar`) se extraiga siempre en una carpeta exclusiva `<carpeta_descargas>\<base_name>\`.
- Exponer un botón switch visible para activar/desactivar la auto-extracción fácilmente, con opción para mover el comprimido original a la Papelera tras extraer.

### 3.4. Actualizaciones Silenciosas (`crates/app/src/update.rs` & `help.rs`)
- Modificar `auto_update_check` en `app.rs` para que nunca invoque `self.raise_updates = true` ni cree diálogos modales automáticos.
- Cuando haya una nueva versión disponible, encender un badge discreto en la barra superior. Solo al hacer clic en dicho badge se abrirá la información de actualización.
- Desacoplar la URL de releases hacia los futuros releases propios de nuestro fork.

### 3.5. Optimización de Disco para Archivos Gigantes (`crates/engine/src/sparse.rs` & `download.rs`)
- Mantener la creación de archivos *sparse* (`FSCTL_SET_SPARSE` para archivos ≥ 5 MiB).
- Ajustar el intervalo y la política de sincronización de estado (`flush_gap`) en `download.rs` para evitar que el flush bloquee concurrentemente las escrituras en discos NVMe/SATA bajo descargas pesadas de 40–80 GB.
- Evaluar escrituras directas alineadas con buffers ampliados para saturar conexiones de alta velocidad sin sobrecargar la caché de memoria de Windows.

---

## 4. Requisitos de Entorno y Compilación

Para compilar el fork localmente en Windows según [CONTRIBUTING.md](file:///j:/Proyectos%20IA/Master%20Download%20Manager/CONTRIBUTING.md):
- **Rust stable ≥ 1.98** con herramienta MSVC (`x86_64-pc-windows-msvc`).
- **Visual Studio Build Tools / C++ build environment**.
- **CMake** (vía `winget install Kitware.CMake`).
- **LLVM / Clang** (vía `winget install LLVM.LLVM`).
- **NASM** (vía `winget install NASM.NASM`).
*(Estos últimos 3 son requeridos por BoringSSL dentro de `wreq` para conexiones seguras con huella de navegador).*

---

## 5. Lo que queda en manos del desarrollador / constructor

- Coordenadas exactas, tamaños de fuente y paleta de colores para los widgets de `egui`.
- Estructuración interna de los subcomponentes del nuevo layout en `crates/app/src/`.
- Mapeo de atajos de teclado rápidos (Ctrl+V para pegar URL, Espacio para pausar/reanudar).
- Gestión de transiciones visuales (colapsar/expandir el drawer de detalles de la tarjeta).
