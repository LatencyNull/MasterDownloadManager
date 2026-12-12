# Master Download Manager — Plan de Implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Transform the cloned Mister Download Manager into Master Download Manager, featuring a minimalist single-window UI (Design A), single universal download folder, non-intrusive updates with taskbar flashing on completion, smart history with URL refresh, and hygienic auto-extraction.

**Architecture:** Refactor `crates/app` settings and data model to route all downloads to a single folder by default. Replace legacy IDM toolbar/sidebar with a modern responsive header and card list. Add taskbar flashing via Win32 `FlashWindowEx` on completion. Enforce `Subfolder::Always` for auto-extraction in `crates/extract` and streamline quick settings.

**Tech Stack:** Rust 2024 (edition 2024, Rust >= 1.98), `egui 0.37` + `eframe` + `storytold/craft-libs`, `windows-sys` (Win32 API), `tokio`, `reqwest`/`wreq`.

**Spec:** `docs/superpowers/specs/2026-11-11-master-download-manager-design.md`

## Global Constraints

- Must compile cleanly with `cargo check --workspace` and `cargo test --workspace`.
- Keep clean-room compliance: zero proprietary code, binaries, or assets from Internet Download Manager.
- All user-visible strings must route through `crate::i18n`.
- Windows-specific calls must reside strictly in `crates/app/src/win32.rs` with portable or no-op counterparts in `unix.rs`.
- License is GPL-3.0-or-later.

## Review Focus

1. **Path routing without single folder mode breaking custom user categories**: Ensure turning single folder mode on does not erase custom categories stored in `Settings::category_dirs`.
2. **FlashWindowEx when window is already active**: Ensure taskbar flashing is only triggered when the window is minimized or not in foreground (`!win32::main_window_in_front()`), and stops as soon as the window is focused.
3. **Auto-extraction path collisions**: Ensure extracting to `<download_dir>\<base_name>\` does not overwrite existing folders or collide when downloading two archives with similar names.
4. **URL refresh with active connections**: Ensure `RefreshAddress` safely updates the URL and headers for a paused/failed download without corrupting partially downloaded sparse files.
5. **No focus stealing from browser downloads**: Ensure background native messaging downloads from Chrome/Edge/Firefox start directly in the single folder without popping modal dialogs.

---

### Task 1: Carpeta Única Universal por Defecto

**Files:**
- Modify: `crates/app/src/settings.rs:160-200`
- Modify: `crates/app/src/model.rs:275-325`
- Test: `crates/app/src/categories.rs` (or add unit test in `model.rs`)

**Interfaces:**
- Consumes: `Settings`, `Category`
- Produces: `settings.single_folder_mode: bool` (default `true`), `Category::folder(&self, downloads: &Path, single_mode: bool) -> PathBuf`

- [ ] **Step 1: Write test for single folder routing**

In `crates/app/src/model.rs` test module:
```rust
#[test]
fn single_folder_mode_routes_all_categories_to_root_downloads() {
    let dl = Path::new(r"D:\Descargas");
    assert_eq!(Category::Compressed.folder_with_mode(dl, true), dl);
    assert_eq!(Category::Video.folder_with_mode(dl, true), dl);
    assert_eq!(Category::Programs.folder_with_mode(dl, true), dl);
    assert_eq!(Category::Compressed.folder_with_mode(dl, false), dl.join("Compressed"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p mdm-app single_folder_mode_routes`
Expected: FAIL (method not found / field missing).

- [ ] **Step 3: Implement `single_folder_mode` in `settings.rs` and `model.rs`**

Add `pub single_folder_mode: bool` (default `true`) to `Settings`. Update `Category::folder` to return `downloads.to_owned()` when `single_folder_mode` is enabled.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p mdm-app single_folder_mode_routes`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/app/src/settings.rs crates/app/src/model.rs
git commit -m "feat: add single folder download mode by default"
```

---

### Task 2: Actualizaciones No Invasivas y Titileo de Barra de Tareas al Terminar

**Files:**
- Modify: `crates/app/src/win32.rs:400-500`
- Modify: `crates/app/src/app.rs:8865-8930` (auto update check)
- Modify: `crates/app/src/app.rs:3200-3300` (on download complete handler)

**Interfaces:**
- Consumes: `windows_sys::Win32::UI::WindowsAndMessaging::{FlashWindowEx, FLASHWINFO, FLASHW_TRAY, FLASHW_TIMERNOFG, FLASHW_STOP}`
- Produces: `win32::flash_window_notify(hwnd: isize)`, `win32::flash_window_stop(hwnd: isize)`

- [ ] **Step 1: Write Win32 wrapper functions in `crates/app/src/win32.rs`**

```rust
pub fn flash_window_notify(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FlashWindowEx, FLASHWINFO, FLASHW_TRAY, FLASHW_TIMERNOFG,
    };
    let mut info = FLASHWINFO {
        cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
        hwnd: hwnd as _,
        dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG,
        uCount: 0,
        dwTimeout: 0,
    };
    unsafe { FlashWindowEx(&mut info); }
}

pub fn flash_window_stop(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FlashWindowEx, FLASHWINFO, FLASHW_STOP};
    let mut info = FLASHWINFO {
        cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
        hwnd: hwnd as _,
        dwFlags: FLASHW_STOP,
        uCount: 0,
        dwTimeout: 0,
    };
    unsafe { FlashWindowEx(&mut info); }
}
```

Add portable stubs in `crates/app/src/unix.rs`.

- [ ] **Step 2: Trigger flash on download complete when not in foreground**

In `app.rs`, when an item transitions to `Status::Complete`:
If `!win32::main_window_in_front().unwrap_or(true)`, invoke `win32::flash_window_notify(hwnd)`. When the window gains focus, invoke `win32::flash_window_stop(hwnd)`.

- [ ] **Step 3: Decouple modal auto-update popups**

In `app.rs::auto_update_check`, remove `self.raise_updates = true;` so that finding a new update stores `self.available_update = Some(version)` without opening or focusing modal dialogs.

- [ ] **Step 4: Verify with `cargo check -p mdm-app`**

Run: `cargo check -p mdm-app`
Expected: SUCCESS with no errors.

- [ ] **Step 5: Commit**

```bash
git add crates/app/src/win32.rs crates/app/src/unix.rs crates/app/src/app.rs
git commit -m "feat: non-intrusive updates and taskbar flash on download complete"
```

---

### Task 3: Descompresión Higiénica en Carpeta Propia (`Subfolder::Always`)

**Files:**
- Modify: `crates/app/src/settings.rs:310-320, 540-548`
- Modify: `crates/app/src/extractq.rs:100-150`
- Test: `crates/extract/src/tests.rs`

**Interfaces:**
- Consumes: `mdm_extract::Subfolder::Always`, `mdm_extract::base_name`
- Produces: `settings.extract_auto` toggle, ensuring extraction always targets `<download_dir>/<base_name>/`.

- [ ] **Step 1: Write test for archive folder isolation**

In `crates/extract/src/tests.rs`:
```rust
#[test]
fn archive_always_extracts_into_subfolder_named_after_archive() {
    let base = Path::new("test_archive.zip");
    assert_eq!(mdm_extract::base_name(base), "test_archive");
}
```

- [ ] **Step 2: Change default in `settings.rs`**

Set `extract_subfolder: 1` (`Subfolder::Always`) by default in `Settings::default()`. Ensure `extract_into()` returns `Subfolder::Always` so loose files are never dumped into the root download folder.

- [ ] **Step 3: Verify test passes**

Run: `cargo test -p mdm-extract`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add crates/app/src/settings.rs crates/extract/src/lib.rs
git commit -m "feat: enforce dedicated subfolder for archive extraction"
```

---

### Task 4: Historial Inteligente y Actualización de Enlaces Vencidos

**Files:**
- Create: `crates/app/src/history_view.rs`
- Modify: `crates/app/src/app.rs:1500-1600`
- Modify: `crates/app/src/model.rs`

**Interfaces:**
- Consumes: `Item.status`, `Cmd::Resume`, `Cmd::RefreshAddress`
- Produces: `HistoryView::show(&mut self, ui: &mut Ui, items: &mut [Item]) -> Option<HistoryAction>`

- [ ] **Step 1: Create `history_view.rs`**

Define `HistoryView` displaying completed, paused, and failed downloads with status badges (`Reanudable`, `Enlace expirado`, `Completado`). Provide buttons for:
- Reanudar (`Cmd::Resume`)
- Actualizar URL (`Cmd::RefreshAddress` input prompt)
- Abrir carpeta (`dialogs::show_in_folder`)
- Limpiar registro

- [ ] **Step 2: Wire `HistoryView` into `app.rs`**

Add `show_history: bool` toggle to `App`. When active, render `HistoryView` in place of active cards.

- [ ] **Step 3: Verify with `cargo check -p mdm-app`**

Run: `cargo check -p mdm-app`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add crates/app/src/history_view.rs crates/app/src/app.rs
git commit -m "feat: add smart history view with link refresh support"
```

---

### Task 5: Tuerquita de Opciones Rápidas (`⚙`)

**Files:**
- Create: `crates/app/src/quick_options.rs`
- Modify: `crates/app/src/app.rs`
- Modify: `crates/app/src/options.rs`

**Interfaces:**
- Consumes: `Settings`, `extension::seen`, `i18n`
- Produces: `QuickOptions::show(ui: &mut Ui, settings: &mut Settings) -> QuickOptOutcome`

- [ ] **Step 1: Create `quick_options.rs`**

Create clean popover/drawer for:
1. Selector de Carpeta Única de Descargas.
2. Idioma y Tema (Fluent Dark / Claro).
3. Switch "Usar como gestor por defecto" (iniciar con Windows + monitorear portapapeles).
4. Píldoras de estado de navegadores (Chrome, Edge, Firefox).
5. Botón `Avanzado...` para abrir `options.rs`.

- [ ] **Step 2: Connect gear button `⚙` in `app.rs` header**

Add `show_quick_options: bool` in `App`.

- [ ] **Step 3: Verify with `cargo check -p mdm-app`**

Run: `cargo check -p mdm-app`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add crates/app/src/quick_options.rs crates/app/src/app.rs
git commit -m "feat: add quick settings popover replacing legacy dialog"
```

---

### Task 6: Remodelación Completa al Diseño A (Minimalista)

**Files:**
- Modify: `crates/app/src/app.rs` (main UI loop)
- Modify: `crates/app/src/winui.rs` (card & header styles)
- Modify: `crates/app/src/chrome.rs`

**Interfaces:**
- Consumes: Tasks 1-5 deliverables
- Produces: Unified Design A window layout:
  - Header: `📁 Carpeta`, `🕘 Historial`, `⚡ Límite`, `● Update`, `⚙`.
  - Top URL paste bar + drag-and-drop target.
  - Active download cards with inline expandable progress drawer (speed sparkline + thread segment blocks).

- [ ] **Step 1: Implement modern top header & URL paste bar**

Render the compact header in `app.rs` replacing the legacy menu bar and icon strip.

- [ ] **Step 2: Implement card-based download list**

Replace the table spreadsheet with `dl-card` list and inline collapsible drawer for speed & thread indicators.

- [ ] **Step 3: Verify complete compilation and test suite**

Run: `cargo check --workspace`
Run: `cargo test --workspace`
Expected: ALL PASS.

- [ ] **Step 4: Commit**

```bash
git add crates/app/src/app.rs crates/app/src/winui.rs crates/app/src/chrome.rs
git commit -m "feat: implement Design A minimalist UI layout"
```
