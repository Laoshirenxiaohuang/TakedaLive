# TakedaLive

Picarto livestream player, lossless MPEG-TS recorder, GPU/CPU high-quality MP4 compressor, and FC2 anonymous chatroom client for **Windows Portable** and **Android**.

## Downloads

Grab the latest binaries from [Releases](https://github.com/Laoshirenxiaohuang/TakedaLive/releases/latest):

- **Windows Full Portable (`TKLive-v1.1.0-win64.zip`)**: Ready-to-run portable bundle (includes `TakedaLive.exe`, `WebView2Loader.dll`, Essentials `bin/ffmpeg.exe`, `assets/ui-font.woff2`, `update_url.txt`, and `README.txt`). Unzip anywhere and run — all runtime files stay inside the folder (zero registry / `%APPDATA%` residue).
- **Windows Updater Binary (`TakedaLive.exe`)**: Lightweight 2.51 MB executable automatically selected by the in-app auto-updater for fast upgrades.
- **Android (`TakedaLive-Android.apk`)**: Native Kotlin + Material 3 + Media3 ExoPlayer app (minSdk 26 / Android 8.0+, targetSdk 34). Scoped to live watching, FC2 anonymous chat & log saving, lossless PNG snapshots, live-start push alerts, PiP, and landscape fullscreen.

## Features

- **Windows & Android**
  - Switchable Picarto live watching (default: `TakedaHiromitu01`) with HLS / MP4 toggle and weak-network smooth buffering + automatic fallback.
  - FC2 anonymous chatroom client (default room: `63167738`, fixed `lang: "ja"` composer) with heartbeat ACK timeout, auto-reconnect, and two-tone host message alert chime.
  - Daily UTF-8 auto-saved chat logs, TXT/JSON export, and in-app Vault viewer.
  - Lossless HD PNG live snapshots with fullscreen lightbox.
  - Light / Dark themes and bilingual Chinese / English UI.
  - **Auto-Update**: Pre-configured to `Laoshirenxiaohuang/TakedaLive` (also supports custom `update.json` manifests with optional SHA-256 verification).
- **Windows Exclusive**
  - Lossless `-c copy` MPEG-TS live recording with live size/rate telemetry and auto-record on live.
  - Auto-detected GPU (`AMF` / `NVENC` / `QSV`) or CPU (`libx264` / `libx265`) MP4 compression with AAC passthrough, `-movflags +faststart`, serial queue, and cancel support.
  - One-click Always-On-Top (`Alt+T`) and pure Win32 system tray background live monitoring.

## Build from Source

### Windows (Rust + LLVM-MinGW)
```powershell
cargo test
cargo build --release
```

### Android (JDK 17 + Android SDK 34 + Gradle 8.7)
```powershell
cd android
gradle testDebugUnitTest assembleRelease
```

> Release signing keystore (`android/takedalive-release.jks`) and local FFmpeg/WebView2 runtime binaries are excluded from git via `.gitignore`.

---

## 中文简介

**TakedaLive** 是面向 Picarto 直播与 FC2 匿名聊天室的双端工具（Windows 纯便携版 + Android 原生版）。

- **Windows 端**：独立 WebView2 窗口（零注册表/零外部目录残留）、弱网缓冲 HLS/MP4 播放、MPEG-TS 无损直录、独显/CPU 高画质 MP4 压制与队列取消、高清无损截图、一键置顶（`Alt+T`）、系统托盘蹲播提醒、FC2 匿名聊天与记录保存/主播提示音。
- **Android 端**：复刻 PC 版 Studio UI（浅/深双主题 + 中英双语），支持看播（弱网缓冲、画中画、横屏全屏）、FC2 匿名聊天与记录保存、无损截图、后台开播通知与主播发言提示音。
- **自动更新**：双端已默认指向 `Laoshirenxiaohuang/TakedaLive`，发布新版 GitHub Release 后即可一键检查、校验并更新（PC 便携版也可通过同目录 `update_url.txt` 覆盖）。
