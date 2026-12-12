# Master Download Manager - Audit 8 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement all findings from the 8th technical audit across Windows integration, browser native messaging, MCP server, video speed limiting, dead file cleanup, background serialization off the UI thread, TCP keep-alive, options tab layout, and debrid token re-authentication.

**Architecture:** 
- Modular Rust workspace: changes scoped to `mdm-engine`, `mdm-app`, `mdm-mcp`, `mdm-nmhost`, `mdm-tools`, `mdm-debrid`.
- Preserve 100% backward compatibility and thread safety.
- Verify workspace tests and update the release portable executable with Fat LTO.

**Tech Stack:** Rust (edition 2024), Tokio, egui/eframe, reqwest, rmcp, windows-sys.

---

## Global Constraints
- Target Windows OS (Windows 10/11 x64).
- All compiler warnings must be zero.
- Workspace tests must pass cleanly.
- Maintain existing portable layout in `MasterDownloadManager-Portable\`.

---

## Tasks

### Task 1: Option to Disable "Mark of the Web" (Zone.Identifier)
- [x] In `crates/app/src/settings.rs`, add `pub mark_of_the_web: bool` (defaults to `true`).
- [x] In `crates/app/src/options.rs`, expose a checkbox in Downloads/General settings for "Attach Mark of the Web (Zone.Identifier)".
- [x] In `crates/app/src/app.rs` and `crates/app/src/torrents.rs`, honor `self.settings.mark_of_the_web` before writing `:Zone.Identifier`.

### Task 2: Native Messaging Host Registry Keys for Opera, Opera GX and Vivaldi
- [x] In `crates/nmhost/src/main.rs`, expand `REGISTRY_KEYS` to include:
  - `Software\Opera Software\Opera Stable\NativeMessagingHosts`
  - `Software\Opera Software\Opera GX Stable\NativeMessagingHosts`
  - `Software\Vivaldi\NativeMessagingHosts`
- [x] Test that `nmhost` compiles and registers properly.

### Task 3: Queue Control and Speed Limit Tools in MCP Server
- [x] In `crates/mcp/src/lib.rs`, add tool `stop_queue` to allow AI assistants to pause the main download queue.
- [x] In `crates/mcp/src/lib.rs`, add tool `set_speed_limit` to allow querying or configuring the speed limit via MCP.
- [x] Run `cargo check -p mdm-mcp`.

### Task 4: Speed Limiting for yt-dlp Video Downloads
- [x] In `crates/tools/src/video.rs`, support passing `--limit-rate` when a rate limit is specified.
- [x] In `crates/app/src/model.rs`, pass speed limit to video downloads if active.

### Task 5: Remove Orphaned Safari Manifest
- [x] Delete `extension/manifest.safari.json`.

### Task 6: Fix Rebranding Strings in Startup Tests
- [x] In `crates/app/src/win32.rs:3550`, update the test string to `master download manager`.
- [x] Verify `cargo test -p mdm-app -- win32::startup_tests`.

### Task 7: Background JSON Serialization off the UI Thread
- [x] In `crates/app/src/store.rs`, move `serde_json::to_vec` into the background `Saver` worker thread so the UI thread doesn't freeze on large download lists.

### Task 8: TCP Keep-Alive on HTTP Connections
- [x] In `crates/engine/src/download.rs:1618`, add `.tcp_keepalive(Some(Duration::from_secs(30)))` to `ClientBuilder`.
- [x] Verify `cargo test -p mdm-engine -- download`.

### Task 9: Options Dialog Tab Spacing & DPI Resilience
- [x] In `crates/app/src/options.rs`, widen tab bounds and make label rendering resilient against tight truncation.

### Task 10: Re-authentication on Debrid Token Expiration
- [x] In `crates/debrid/src/lib.rs`, improve token expiration handling so transient 401s attempt one refresh if supported.

### Task 11: Workspace Build & Portable Release Verification
- [x] Run `cargo check --workspace`.
- [x] Build release executable `cargo build --release`.
- [x] Deploy to `MasterDownloadManager-Portable\MasterDownloadManager.exe`.
- [x] Perform smoke test and confirm clean startup.
