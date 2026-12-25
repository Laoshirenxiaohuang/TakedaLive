TakedaLive v1.3.0 (Windows Portable / 绿色便携版)
================================================================

[中文说明]
1. 启动与便携特性
   - 解压后直接双击 TakedaLive.exe 运行（单实例保护，重复双击会自动唤起已有窗口）。
   - 全部运行数据（config.json、webview_data\、recordings\、snapshots\、chat_logs\、takedalive.log）
     均保存在本文件夹内，删除整个文件夹即可完全卸载，无注册表或系统目录残留。
2. 核心功能
   - Picarto 直播观看（HLS/MP4 切换、弱网流畅缓冲、自动重连与失败回退 MP4）。
   - 沉浸式播放器与画布工具：鼠标静止自动隐藏 HUD、水平镜像、旋转 90°、滚轮/按钮缩放与拖动查看细节；
     支持「迷你挂机小窗模式」(Alt+M)、待机自动折叠录制遥测、主栏窄窗自适应（@container）。
   - 频道 + FC2 房间联动收藏夹：一键保存并同时切换常用画师频道与对应聊天室。
   - 无损 MPEG-TS 录制 + 自动/手动 GPU（NVENC/AMF/QSV）或 CPU（x264/x265）高质量 MP4 压制。
     压制先写入 .part.mp4，完成后原子重命名；支持串行队列与随时取消。
   - 高清无损 PNG 截图（Alt+S），可选「同时复制到剪贴板」。
   - FC2 匿名聊天室：固定日文 lang=ja 发送、主播发言提示音、「只看主播」过滤、主播最新发言吸顶条、
     聊天搜索、未读消息计数、输入历史（↑/↓）、每日自动存档与 TXT/JSON 导出。
   - 跨语种 AI 翻译（兼容 OpenAI 接口）：填入 API 地址、模型与 Key（本地接口可留空），支持单条翻译、
     「自动翻译主播发言」以及发弹幕前「译日」转换 + 日语常用应援词快捷胶囊。
   - 托盘后台蹲播、开播弹窗、窗口置顶（Alt+T）、动态 HTTP/SOCKS5 系统代理自动刷新。
   - 官方自动更新（固定源：Laoshirenxiaohuang/TakedaLive），SHA-256 校验后原地升级并保留个人数据。

3. 快捷键
   - Alt+S：无损截图    Alt+T：窗口置顶    Alt+C：展开/收起聊天室    Alt+M：迷你挂机小窗
   - L：追到最新直播点   P：画中画          F：全屏                  M：静音
   - ↑/↓（输入框内）：调取历史发送消息

[English Guide]
1. True Portable
   - Double-click TakedaLive.exe to launch (single-instance mutex restores the existing window).
   - All data stays inside this folder (config.json, webview_data\, recordings\, snapshots\, chat_logs\, takedalive.log).
     Deleting the folder removes everything with zero %APPDATA% or registry residue.
2. Features
   - Picarto live watching (HLS/MP4 toggle, weak-network smooth buffering, stall recovery & MP4 fallback).
   - Immersive player & canvas tools: auto-hiding HUD, collapsible flip/rotate/zoom/pan toolbar,
     Mini Window Mode (Alt+M), collapsible idle recording telemetry, and container-query narrow-window layout.
   - Channel + FC2 room bookmarks: save and switch paired streams and chatrooms in one click.
   - Lossless MPEG-TS recording and GPU/CPU visually lossless MP4 compression (atomic .part.mp4 rename, serial queue & cancel).
   - Lossless PNG snapshots (Alt+S) with optional clipboard copy.
   - FC2 anonymous chatroom (fixed lang=ja, host chime, Host-Only filter, sticky latest host message,
     inline chat search, unread message badge, input history with Up/Down, daily auto-log & TXT/JSON export).
   - Cross-language AI translation (OpenAI-compatible API): per-message translate, auto-translate host messages,
     composer translate-to-Japanese button, and quick Japanese cheer phrase chips.
   - System tray monitoring, live-start desktop alerts, always-on-top (Alt+T), dynamic HTTP/SOCKS5 proxy auto-refresh.
   - Locked official auto-update (Laoshirenxiaohuang/TakedaLive) with SHA-256 verification.

3. Shortcuts
   - Alt+S: Snapshot    Alt+T: Always on Top    Alt+C: Toggle Chat     Alt+M: Mini Mode
   - L: Live Edge       P: Picture-in-Picture   F: Fullscreen          M: Mute
   - Up/Down (in chat input): browse sent message history
