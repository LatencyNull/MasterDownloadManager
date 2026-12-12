# Master Download Manager

<p align="center">
  <img src="docs/images/logo.png" alt="Master Download Manager logo" width="148">
</p>

<h3 align="center">High-speed multi-connection download manager, JDownloader-style Link Grabber, +40 file hosters &amp; BitTorrent. Free and open source.</h3>

<p align="center">
  <a href="https://github.com/LatencyNull/MasterDownloadManager/releases/latest"><img src="https://img.shields.io/badge/Download%20for-Windows%20Installer%20(.exe)-2563eb?style=flat-square&logo=windows&logoColor=white" alt="Download Windows Installer" height="34"></a>
  <a href="https://github.com/LatencyNull/MasterDownloadManager/releases/latest"><img src="https://img.shields.io/badge/Download-Portable%20(.zip)-0ea5e9?style=flat-square&logo=files&logoColor=white" alt="Download Portable ZIP" height="34"></a>
</p>

<p align="center">
  🧩 <b>Browser Extension:</b><br>
  <a href="https://addons.mozilla.org/addon/master-download-manager/"><img src="https://img.shields.io/badge/Add%20to-Firefox-ff7139?style=flat-square&logo=firefoxbrowser&logoColor=white" alt="Add to Firefox" height="32"></a>
  <a href="docs/browser-integration.md"><img src="https://img.shields.io/badge/Chrome%20%2F%20Edge%20%2F%20Brave-Install%20Guide-2563eb?style=flat-square&logo=googlechrome&logoColor=white" alt="Chrome / Edge / Brave Guide" height="32"></a><br>
  <sub>Works on Firefox, Chrome,
  <img src="docs/images/browsers/edge.png" width="15" height="15" alt=""> Edge,
  <img src="docs/images/browsers/brave.png" width="15" height="15" alt=""> Brave,
  <img src="docs/images/browsers/opera.png" width="15" height="15" alt=""> Opera &amp; Vivaldi (<a href="docs/browser-integration.md">setup guide</a>).</sub>
</p>

<p align="center">
  <a href="https://github.com/LatencyNull/MasterDownloadManager/releases/latest"><img src="https://img.shields.io/github/v/release/LatencyNull/MasterDownloadManager?logo=github&color=2563eb" alt="Latest release"></a>
  <a href="https://github.com/LatencyNull/MasterDownloadManager/releases"><img src="https://img.shields.io/github/downloads/LatencyNull/MasterDownloadManager/total?logo=github&color=0ea5e9" alt="Downloads"></a>
  <a href="https://addons.mozilla.org/addon/master-download-manager/"><img src="https://img.shields.io/amo/v/master-download-manager?logo=firefoxbrowser&label=Firefox%20add-on" alt="Firefox add-on"></a>
  <a href="https://github.com/LatencyNull/MasterDownloadManager/stargazers"><img src="https://img.shields.io/github/stars/LatencyNull/MasterDownloadManager?style=social" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/LatencyNull/MasterDownloadManager" alt="GPL-3.0 license"></a>
</p>

<table align="center">
  <tr>
    <td align="center" width="210"><img src="docs/images/icons/faster.png" width="76" alt="Faster"><h3>5× Faster</h3><sub>Multi-connection engine &amp; automatic best-CDN selection</sub></td>
    <td align="center" width="210"><img src="docs/images/icons/languages.png" width="76" alt="Languages"><h3>86 Languages</h3><sub>Full localization, RTL support &amp; clean UI</sub></td>
    <td align="center" width="210"><img src="docs/images/icons/free.png" width="76" alt="Free"><h3>100% Free</h3><sub>No ads, no trial, no nag screens — GPL-3.0</sub></td>
    <td align="center" width="210"><img src="docs/images/icons/torrent.png" width="76" alt="Torrent"><h3>Torrent &amp; Hosters</h3><sub>Magnets, .torrent, +40 hosters &amp; Debrid</sub></td>
  </tr>
</table>

<p align="center">
  <img src="docs/images/main-light.webp" alt="Master Download Manager main window" width="900">
</p>

---

## Key Features

- **Multi-Connection Acceleration & Smart Resume**: Splits files into dynamic segments, re-balances connections automatically, and resumes interrupted downloads without starting over.
- **JDownloader-Style Link Grabber**: Paste multiple URLs or capture links from your browser into organized packages with Explorer-style columns, online/offline status checks, archive passwords, and automatic extraction (`zip`, `7z`, `rar`).
- **+40 Native File Hosters & Debrid Support**: Built-in support for MediaFire, 1Fichier, Gofile, Google Drive, Mega, Pixeldrain, Krakenfiles, Bunkr, and more — plus **AllDebrid**, **Real-Debrid**, **Premiumize**, and **TorBox** integration.
- **High-Speed BitTorrent Client**: Supports `.torrent` files and `magnet:` links with a dedicated Torrents download folder, optimized peer/DHT/PEX settings, sequential mode, and per-file selection.
- **Smart Browser Integration**: Direct browser downloads start automatically without annoying prompts, while streaming/video pages open the download dialog powered by `yt-dlp` and `ffmpeg`.
- **Clean & Customizable UI**: 86 languages, Light/Dark themes, custom interface scaling, color-coded download states, section-aware clean button, Windows autostart, overnight scheduler, speed limiter, remote phone control, and an MCP server for AI assistants.

---

## Screenshots

<table align="center">
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/main-light.webp" alt="Master Download Manager Main Window"><br>
      <sub><b>Main Window</b>: clean sidebar, categories, search, and instant status overview.</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/grabber.webp" alt="Master Download Manager Link Grabber"><br>
      <sub><b>Link Grabber</b>: package grouping, status verification, passwords, and auto-extract.</sub>
    </td>
  </tr>
</table>

---

## Download (Windows)

Get the latest build from [GitHub Releases](https://github.com/LatencyNull/MasterDownloadManager/releases/latest):

| File | Description |
| --- | --- |
| **`MasterDownloadManager-1.0.0-setup.exe`** | **Recommended.** Windows installer with browser native messaging registration and optional Windows autostart. |
| `MasterDownloadManager-1.0.0-portable.zip` | **Portable.** Unzip anywhere (USB stick or folder) and run. Settings and download list stay inside the `data/` folder. |
| `MasterDownloadManager-1.0.0-x64.zip` | Plain x64 binaries without an installer (stores data in `%APPDATA%`). |

> [!NOTE]
> Windows SmartScreen may show *"Windows protected your PC"* on unsigned builds. Click **More info** → **Run anyway**.

---

## Build from Source

Requires **Rust 1.98+** (MSVC toolchain on Windows), **CMake**, **LLVM (`libclang`)**, **NASM**, and **Inno Setup 6** (for building the `.exe` installer).

```powershell
# Build release binaries
cargo build --release

# Build Windows installer (.exe) and portable (.zip) into target/dist/
.\tools\installer\build.ps1
```

### Workspace Layout

| Crate | Purpose |
| --- | --- |
| [`mdm-engine`](crates/engine) | Multi-connection HTTP/HTTPS engine, hosters, segmentation, resume, speed limits |
| [`mdm-app`](crates/app) | Desktop GUI (`egui`) and headless server mode (`--headless`) |
| [`mdm-cli`](crates/cli) | Headless command-line download tool |
| [`mdm-nmhost`](crates/nmhost) | Browser native messaging host |
| [`mdm-ipc`](crates/ipc) | Single-instance IPC, capture rules, extension IDs |
| [`mdm-torrent`](crates/torrent) | BitTorrent engine (`librqbit`) |
| [`mdm-debrid`](crates/debrid) | Debrid APIs (AllDebrid, Real-Debrid, Premiumize, TorBox) |
| [`mdm-extract`](crates/extract) | Archive extraction (`zip`, `tar`, `7z`, `rar`) |
| [`mdm-tools`](crates/tools) | `yt-dlp`, `ffmpeg`, and `gallery-dl` integration |
| [`mdm-remote`](crates/remote) | Local HTTPS remote control UI |
| [`mdm-mcp`](crates/mcp) | MCP server for AI assistants |
| [`mdm-geo`](crates/geo) | Local GeoIP server country lookup |
| [`mdm-crash`](crates/crash) | Crash monitor and minidump reporting |

---

## License & Credits

Copyright © 2026 **LatencyNull** (Master Download Manager fork) & **Ahmed Nefzaoui** (original upstream *Mister Download Manager*).
Licensed under the [GNU General Public License v3.0](LICENSE) or later.

Built with [egui](https://github.com/emilk/egui), [librqbit](https://github.com/ikatson/rqbit), [yt-dlp](https://github.com/yt-dlp/yt-dlp), and [flag-icons](https://github.com/lipis/flag-icons). See [ATTRIBUTION.md](ATTRIBUTION.md) for third-party asset licenses.
