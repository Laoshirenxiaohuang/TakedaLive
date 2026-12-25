# TakedaLive

Picarto livestream player, lossless MPEG-TS recorder, GPU/CPU high-quality MP4 compressor, and FC2 anonymous chatroom client for **Windows Portable** and **Android**.

## Downloads

Grab the latest binaries from [Releases](https://github.com/Laoshirenxiaohuang/TakedaLive/releases/latest):

- **Windows Full Portable (`TKLive-v1.3.0-win64.zip`)**: Ready-to-run portable bundle (includes `TakedaLive.exe`, `WebView2Loader.dll`, Essentials `bin/ffmpeg.exe`, `assets/ui-font.woff2`, and `README.txt`). Unzip anywhere and run — all runtime files stay inside the folder (zero registry / `%APPDATA%` residue). Also automatically detected and extracted by the in-app auto-updater.
- **Android (`TakedaLive-Android.apk`)**: Native Kotlin + Material 3 + Media3 ExoPlayer app (minSdk 26 / Android 8.0+, targetSdk 34). Scoped to live watching, FC2 anonymous chat & log saving, lossless PNG snapshots, live-start push alerts, PiP, and landscape fullscreen.

## Features

- **Windows & Android**
  - Switchable Picarto live watching (default: `TakedaHiromitu01`) with HLS / MP4 toggle and weak-network smooth buffering + automatic fallback.
  - Player canvas tools: horizontal flip, 90° rotate, zoom & drag-to-pan for artwork inspection.
  - FC2 anonymous chatroom client (default room: `63167738`, fixed `lang: "ja"` composer) with heartbeat ACK timeout, auto-reconnect, two-tone host message chime, and **Host-Only** filter.
  - **Cross-Language AI Translation** via any **OpenAI-compatible API** (Zhipu GLM, OpenAI, DeepSeek, Groq, SiliconFlow, OpenRouter, or local Ollama/LM Studio). Supports per-message translation (auto-matching UI language ZH/EN), **auto-translate host messages**, and **translate-to-Japanese** composer button with quick Japanese cheer phrases.
  - Channel + FC2 room **bookmarks** for one-click switching between paired streams and chatrooms.
  - Sticky latest host message bar, inline chat search, unread message count on Jump-to-Latest, daily UTF-8 auto-saved chat logs, TXT/JSON export, and in-app Vault viewer.
  - Lossless HD PNG live snapshots with fullscreen lightbox.
  - Light / Dark themes and bilingual Chinese / English UI.
  - **Auto-Update**: Fixed official source `Laoshirenxiaohuang/TakedaLive` with SHA-256 verification.
- **Windows Exclusive**
  - Instant async cold start (hardware detection runs in background), single-instance mutex (restores minimized tray window), 2 MB log rotation, and dynamic HTTP/SOCKS5 system proxy auto-refresh.
  - Lossless `-c copy` MPEG-TS live recording with manual-stop auto-record guard, live size/rate telemetry, and atomic `.part.mp4` GPU (`AMF`/`NVENC`/`QSV`) or CPU (`libx264`/`libx265`) MP4 compression with queue & cancel.
  - **Container-query narrow-window layout** (`@container`), auto-hiding player HUD with collapsible canvas tools capsule, collapsible idle recording telemetry, and **Mini Window Mode** (`Alt+M`).
  - Input history (`Up`/`Down` arrows in chat composer).
  - Optional snapshot copy-to-clipboard, One-click Always-On-Top (`Alt+T`), and pure Win32 system tray background monitoring.
- **Android Exclusive**
  - True 16:9 adaptive portrait player, **landscape side chat drawer**, tap-to-open message action menu (translate/copy), and landscape floating danmaku overlay (toggleable, latest 3 messages).
  - Fullscreen gestures (left swipe brightness, right swipe volume, double-tap pause/play, pinch zoom & pan, screen lock).
  - Network-switch auto-reconnect, foreground polling when background monitor is disabled, configurable offline check interval (`15s`/`30s`/`60s`), and background audio policy.

## Build from Source

### Windows (Rust + MSVC / LLVM-MinGW)
```powershell
cargo test
cargo build --release
```

### Android (JDK 17 + Android SDK 34 + Gradle 8.7)
Configure `android/local.properties` (excluded from git) or environment variables:
- `TAKEDA_KEYSTORE_PASS`
- `TAKEDA_KEY_ALIAS`
- `TAKEDA_KEY_PASS`
- `TAKEDA_KEYSTORE_PATH` (optional, defaults to `../takedalive-release.jks`)

```powershell
cd android
gradle testDebugUnitTest assembleRelease
```

### GitHub Actions Automated Releases
Push a `v*` tag to trigger `.github/workflows/release.yml` (builds Windows portable zip + Android APK and publishes the GitHub Release). Add these repository secrets for signed APK releases:
- `ANDROID_KEYSTORE_BASE64`
- `TAKEDA_KEYSTORE_PASS`
- `TAKEDA_KEY_ALIAS`
- `TAKEDA_KEY_PASS`

> Keystores, passwords, API keys, runtime binaries, and user data are excluded from git via `.gitignore`.

---

## 中文简介

**TakedaLive** 是面向 Picarto 直播与 FC2 匿名聊天室的双端工具（Windows 纯便携版 + Android 原生版）。

- **Windows 端**：异步秒开启动、单实例防多开、动态 HTTP/SOCKS5 代理刷新、2 MB 日志轮转、弱网缓冲 HLS/MP4 播放、画面镜像/旋转/缩放拖动、无损直录（手停防重开）与 `.part.mp4` 原子压制、高清截图可选同时复制剪贴板、一键置顶（`Alt+T`）、托盘蹲播提醒、FC2 匿名聊天、「只看主播」过滤与通用 OpenAI 兼容接口一键翻译（内置直播间提示词，随界面语言自动切换译文语言）。
- **Android 端**：复刻 PC 版 Studio UI，新增「只看主播」过滤、通用 OpenAI 兼容接口一键翻译（内置提示词，随界面语言切换）、画面镜像/旋转/缩放、横屏悬浮弹幕、亮度/音量/双击/锁屏手势、网络切换自动重连、前台离线轮询与省电检测间隔。
- **自动构建发布**：支持通过 `.github/workflows/release.yml` 推送 `v*` 标签自动打包双端安装包并发布 GitHub Release。
