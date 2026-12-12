# Master Download Manager - Audit 7 Comprehensive Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement all findings from the 7th in-depth technical audit across all crates: filesystem non-sparse preallocation fallback, BitTorrent default public trackers injection, server geo/flag/latency visualization in Modern Fluent UI, dark mode palette in secondary dialogs, dev-dependencies cleanup in geo, clipboard idle polling attenuation, DNS cache reduction to 60s, async geo preload, yt-dlp query acceleration, atomic store debounce, raw null bytes cleanup in Rust source files, legacy CP437 ZIP decoding fallback, clipboard loop prevention, scheduler sleep drift handling, and torrent private subnet relaxation.

**Architecture:** 
- Modular Rust workspace: changes scoped to respective crates (`mdm-engine`, `mdm-torrent`, `mdm-geo`, `mdm-extract`, `mdm-tools`, `mdm-app`).
- Preserve 100% backward compatibility and thread safety.
- Keep Fat LTO release profile and verify build integrity with portable executable smoke tests.

**Tech Stack:** Rust (edition 2024), Tokio, egui/eframe, windows-sys, zip, hickory-resolver, lzma-rust2.

---

## Global Constraints
- Target Windows OS (Windows 10/11 x64).
- All compiler warnings must be zero (`-D warnings` friendly).
- Workspace tests must pass cleanly.
- Maintain existing portable layout in `MasterDownloadManager-Portable\`.

---

## Tasks

### Task 1: Fix Raw Null Bytes in Rust Source Files (Quisquilloso 4.1)
- [ ] In `crates/tools/src/video.rs`, replace raw `0x04` and `0x00` bytes in byte literals with proper escape sequences `\x04` and `\0`.
- [ ] In `crates/app/src/win32.rs`, replace raw `0x00` in `"window-test\0"` with proper `\0` escape sequence.
- [ ] In `crates/tools/tests/fake_ytdlp.rs`, replace raw `0x04` and `0x00` bytes with proper escape sequences.
- [ ] Verify that all three files are detected as valid UTF-8 text and test compile.

### Task 2: Robust Archive Extraction with CP437 / Lossy Fallback (Quisquilloso 4.2)
- [ ] In `crates/extract/src/zip_fmt.rs`, inspect `entry.name()` handling.
- [ ] When `entry.name()` returns an invalid UTF-8 error, fallback to `entry.name_raw()` decoded via OEM-CP437 or `String::from_utf8_lossy`.
- [ ] Run `cargo test -p mdm-extract` to verify all 12 tests pass.

### Task 3: Cleanup Dev-Dependencies in `crates/geo` (Qué Quitar 2.1)
- [ ] Remove unused `[dev-dependencies]` (`resvg` and `png`) from `crates/geo/Cargo.toml`.
- [ ] Verify `cargo check -p mdm-geo` and `cargo test -p mdm-geo`.

### Task 4: Fallback for Non-Sparse Filesystems (exFAT / FAT32 / USB) (Qué Agregar 1.1)
- [ ] In `crates/engine/src/sparse.rs` and `crates/engine/src/download.rs`, check the result of `sparse::set(&file, true)`.
- [ ] If `sparse::set` returns `false` (indicating a filesystem that does not support sparse files such as exFAT/FAT32), do not issue a synchronous full `file.set_len(size)` that freezes disk E/S while zeroing gigabytes. Instead, pre-set a smaller chunk or skip the synchronous zero-fill.
- [ ] Run `cargo test -p mdm-engine` to verify engine tests pass.

### Task 5: Auto-Injection of Default Public Trackers in BitTorrent (Qué Agregar 1.2)
- [ ] In `crates/torrent/src/trackers.rs`, define a curated list of reliable public trackers (`DEFAULT_PUBLIC_TRACKERS`).
- [ ] Provide a helper function `inject_default_trackers(bytes: &[u8]) -> Option<Vec<u8>>` and magnet helper.
- [ ] Expose an option or toggle to enrich torrents with these trackers.
- [ ] Run `cargo test -p mdm-torrent` to verify tests pass.

### Task 6: Relax Tracker CGNAT Filtering for Proxies/Tunnels (Quisquilloso 4.5)
- [ ] In `crates/torrent/src/trackers.rs:33-44`, do not unconditionally drop `100.64.0.0/10` when `proxied` is true or if allowed by configuration.
- [ ] Run `cargo test -p mdm-torrent`.

### Task 7: Shorten DNS TTL Cache (`REMEMBER`) to 60s (Qué Quitar 2.3)
- [ ] In `crates/engine/src/dns.rs:572`, change `const REMEMBER: Duration = Duration::from_secs(300);` to `Duration::from_secs(60);`.
- [ ] Run `cargo test -p mdm-engine -- dns`.

### Task 8: Async Preload of Geo Database at App Launch (Qué Optimizar 3.1)
- [ ] In `crates/app/src/main.rs`, spawn a background thread on startup to run `mdm_geo::prepare()`.
- [ ] Ensure `mdm_geo::ready()` is true before any user interaction without blocking UI.

### Task 9: Server Country, Flag & Latency Indicator in Modern UI (Qué Agregar 1.3)
- [ ] In `crates/app/src/modern_ui.rs`, integrate `whereis::Seen` display into download rows or status detail.
- [ ] Render country name, flag cell from `mdm_geo::FLAGS_PNG`, and connection latency.

### Task 10: Prevent Clipboard Auto-Start Loop on Self-Copied Links (Quisquilloso 4.3)
- [ ] In `crates/app/src/app.rs:3760-3778`, verify if `text` already matches a download in `self.downloads` before firing `handle_command(cmd)`.
- [ ] Throttle clipboard check repaint when minimized to avoid 1Hz wakeups (Qué Quitar 2.2).

### Task 11: Dark Theme Palette in Secondary Dialogs (Scheduler & Properties) (Qué Agregar 1.4)
- [ ] In `crates/app/src/winui.rs`, ensure `LIGHT_BG`, `LIGHT_PAGE`, and `LIGHT_TEXT` adapt to dark mode when dark theme is enabled.
- [ ] Verify visual contrast in dialogs.

### Task 12: yt-dlp Query Acceleration Arguments (Qué Optimizar 3.2)
- [ ] In `crates/tools/src/video.rs`, add `--extractor-args "youtube:player_client=android,web"` and `--no-check-certificates` to formats and metadata querying commands.

### Task 13: Full Build, Verification & Release Update (Bloque 5)
- [ ] Run `cargo test --workspace` and fix any issues.
- [ ] Build release binary with `cargo build --release`.
- [ ] Deploy new binary to `MasterDownloadManager-Portable\MasterDownloadManager.exe`.
- [ ] Perform smoke test on executable and verify clean startup.
