TakedaLive v1.2.1 (Windows Portable / 绿色便携版)
================================================================

[中文说明]
1. 启动与便携特性
   - 解压后直接双击 TakedaLive.exe 运行（单实例保护，重复双击会自动唤起已有窗口）。
   - 全部运行数据（config.json、webview_data\、recordings\、snapshots\、chat_logs\、takedalive.log）
     均保存在本文件夹内，删除整个文件夹即可完全卸载，无注册表或系统目录残留。
2. 核心功能
   - Picarto 直播观看（HLS/MP4 切换、弱网流畅缓冲、自动重连与失败回退 MP4）。
   - 画面画布工具：水平镜像、旋转 90°、滚轮/按钮缩放（放大后可拖动查看画师细节笔触）。
   - 无损 MPEG-TS 录制 + 自动/手动 GPU（NVENC/AMF/QSV）或 CPU（x264/x265）高质量 MP4 压制。
     压制先写入 .part.mp4，完成后原子重命名；支持串行队列与随时取消。
   - 高清无损 PNG 截图（Alt+S），可选「同时复制到剪贴板」。
   - FC2 匿名聊天室：固定日文 lang=ja 发送、主播发言提示音、「只看主播」过滤、每日自动存档与 TXT/JSON 导出。
   - 聊天一键翻译（兼容 OpenAI 接口）：只需在「设置」中填入 API 地址、模型与 Key（本地接口可留空），软件内置画师直播间提示词并自动按界面语言（中文/英文）翻译单条消息。
   - 托盘后台蹲播、开播弹窗、窗口置顶（Alt+T）、动态 HTTP/SOCKS5 系统代理自动刷新。
   - 官方自动更新（固定源：Laoshirenxiaohuang/TakedaLive），SHA-256 校验后原地升级并保留个人数据。

3. 快捷键
   - Alt+S：无损截图    Alt+T：窗口置顶    Alt+C：展开/收起聊天室
   - L：追到最新直播点   P：画中画          F：全屏          M：静音

[English Guide]
1. True Portable
   - Double-click TakedaLive.exe to launch (single-instance mutex restores the existing window).
   - All data stays inside this folder (config.json, webview_data\, recordings\, snapshots\, chat_logs\, takedalive.log).
     Deleting the folder removes everything with zero %APPDATA% or registry residue.
2. Features
   - Picarto live watching (HLS/MP4 toggle, weak-network smooth buffering, stall recovery & MP4 fallback).
   - Canvas tools: horizontal flip, 90° rotate, zoom (wheel/buttons) and drag-to-pan for artwork inspection.
   - Lossless MPEG-TS recording and GPU/CPU visually lossless MP4 compression (atomic .part.mp4 rename, serial queue & cancel).
   - Lossless PNG snapshots (Alt+S) with optional clipboard copy.
   - FC2 anonymous chatroom (fixed lang=ja, host message chime, Host-Only filter, daily auto-log & TXT/JSON export).
   - One-click chat translation (OpenAI-compatible API): enter your endpoint URL, model & key (optional for local URLs) — built-in livestream prompt follows the active UI language (ZH/EN).
   - System tray monitoring, live-start desktop alerts, always-on-top (Alt+T), dynamic HTTP/SOCKS5 proxy auto-refresh.
   - Locked official auto-update (Laoshirenxiaohuang/TakedaLive) with SHA-256 verification.

3. Shortcuts
   - Alt+S: Snapshot    Alt+T: Always on Top    Alt+C: Toggle Chat
   - L: Live Edge       P: Picture-in-Picture   F: Fullscreen    M: Mute
