const LUCIDE_ICONS = {
  "arrow-down": '<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>',
  "arrow-left": '<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>',
  "arrow-right-left": '<path d="m16 3 4 4-4 4"/><path d="M20 7H4"/><path d="m8 21-4-4 4-4"/><path d="M4 17h16"/>',
  "bell": '<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/>',
  "bookmark": '<path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>',
  "camera": '<path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z"/><circle cx="12" cy="13" r="3"/>',
  "check": '<path d="M20 6 9 17l-5-5"/>',
  "chevron-down": '<path d="m6 9 6 6 6-6"/>',
  "chevron-up": '<path d="m18 15-6-6-6 6"/>',
  "circle-dot": '<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="1"/>',
  "cpu": '<rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/>',
  "download": '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
  "external-link": '<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  "eye": '<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/>',
  "file-text": '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>',
  "film": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 3v18"/><path d="M3 7.5h4"/><path d="M3 12h18"/><path d="M3 16.5h4"/><path d="M17 3v18"/><path d="M17 7.5h4"/><path d="M17 16.5h4"/>',
  "folder-archive": '<circle cx="15" cy="19" r="2"/><path d="M20.9 19.8A2 2 0 0 0 22 18V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h5.1"/><path d="M15 11v-1"/><path d="M15 17v-2"/>',
  "folder-open": '<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>',
  "folder-symlink": '<path d="M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h7"/><path d="m8 16 3-3-3-3"/>',
  "gauge": '<path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/>',
  "hard-drive": '<line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/>',
  "image": '<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>',
  "maximize": '<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>',
  "maximize-2": '<polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" x2="14" y1="3" y2="10"/><line x1="3" x2="10" y1="21" y2="14"/>',
  "minimize": '<path d="M8 3v3a2 2 0 0 1-2 2H3"/><path d="M21 8h-3a2 2 0 0 1-2-2V3"/><path d="M3 16h3a2 2 0 0 1 2 2v3"/><path d="M16 21v-3a2 2 0 0 1 2-2h3"/>',
  "minimize-2": '<polyline points="4 14 10 14 10 20"/><polyline points="20 10 14 10 14 4"/><line x1="14" x2="21" y1="10" y2="3"/><line x1="3" x2="10" y1="21" y2="14"/>',
  "moon": '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>',
  "picture-in-picture-2": '<path d="M21 9V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10c0 1.1.9 2 2 2h4"/><rect width="10" height="7" x="12" y="13" rx="2"/>',
  "panel-right": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/>',
  "pin": '<path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>',
  "pause": '<rect width="4" height="16" x="6" y="4" rx="1"/><rect width="4" height="16" x="14" y="4" rx="1"/>',
  "play": '<polygon points="6 3 20 12 6 21 6 3"/>',
  "plug-zap": '<path d="M6.3 20.3a2.4 2.4 0 0 0 3.4 0L12 18l-6-6-2.3 2.3a2.4 2.4 0 0 0 0 3.4Z"/><path d="m2 22 3-3"/><path d="M7.5 13.5 10 11"/><path d="M10.5 16.5 13 14"/><path d="m18 3-4 4h6l-4 4"/>',
  "radar": '<path d="M19.07 4.93A10 10 0 0 0 6.99 3.34"/><path d="M4 6h.01"/><path d="M2.29 9.62A10 10 0 1 0 21.31 8.35"/><path d="M16.24 7.76A6 6 0 1 0 8.23 16.67"/><path d="M12 18h.01"/><path d="M17.99 11.66A6 6 0 0 1 15.77 16.67"/><circle cx="12" cy="12" r="2"/><path d="m13.41 10.59 5.66-5.66"/>',
  "refresh-cw": '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  "rotate-ccw": '<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>',
  "save": '<path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/>',
  "search": '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
  "send": '<path d="M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z"/><path d="m21.854 2.147-10.94 10.939"/>',
  "settings-2": '<path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/>',
  "sliders": '<line x1="4" x2="4" y1="21" y2="14"/><line x1="4" x2="4" y1="10" y2="3"/><line x1="12" x2="12" y1="21" y2="12"/><line x1="12" x2="12" y1="8" y2="3"/><line x1="20" x2="20" y1="21" y2="16"/><line x1="20" x2="20" y1="12" y2="3"/><line x1="2" x2="6" y1="14" y2="14"/><line x1="10" x2="14" y1="8" y2="8"/><line x1="18" x2="22" y1="16" y2="16"/>',
  "sliders-horizontal": '<line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/>',
  "smile": '<circle cx="12" cy="12" r="10"/><path d="M8 14s1.5 2 4 2 4-2 4-2"/><line x1="9" x2="9.01" y1="9" y2="9"/><line x1="15" x2="15.01" y1="9" y2="9"/>',
  "sparkles": '<path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/>',
  "square": '<rect width="18" height="18" x="3" y="3" rx="2"/>',
  "terminal": '<polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/>',
  "star": '<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>',
  "sun": '<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>',
  "trash-2": '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
  "tv": '<rect width="20" height="15" x="2" y="7" rx="2" ry="2"/><polyline points="17 2 12 7 7 2"/>',
  "user": '<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>',
  "volume-2": '<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/><path d="M19.364 18.364a9 9 0 0 0 0-12.728"/>',
  "volume-x": '<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><line x1="22" x2="16" y1="9" y2="15"/><line x1="16" x2="22" y1="9" y2="15"/>',
  "eye-off": '<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/>',
  "flip-horizontal-2": '<path d="m3 7 5 5-5 5V7"/><path d="m21 7-5 5 5 5V7"/><path d="M12 20v2"/><path d="M12 14v2"/><path d="M12 8v2"/><path d="M12 2v2"/>',
  "zap": '<path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/>',
  "languages": '<path d="m5 8 6 6"/><path d="m4 14 6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="m22 22-5-10-5 10"/><path d="M14 18h6"/>',
  "rotate-cw": '<path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/>',
  "user-check": '<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><polyline points="16 11 18 13 22 9"/>',
  "zoom-in": '<circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/><line x1="11" x2="11" y1="8" y2="14"/><line x1="8" x2="14" y1="11" y2="11"/>',
  "zoom-out": '<circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/><line x1="8" x2="14" y1="11" y2="11"/>',
  "x": '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>'
};

function refreshIcons() {
  document.querySelectorAll('i[data-lucide]').forEach(el => {
    const name = el.getAttribute('data-lucide');
    const inner = LUCIDE_ICONS[name];
    if (!inner) return;
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    const cls = el.getAttribute('class');
    svg.setAttribute('class', cls ? `lucide ${cls}` : 'lucide');
    const st = el.getAttribute('style');
    if (st) svg.setAttribute('style', st);
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.innerHTML = inner;
    el.replaceWith(svg);
  });
}



let currentLang = localStorage.getItem('takedalive_lang') || 'zh';
if (currentLang !== 'zh' && currentLang !== 'en') currentLang = 'zh';

let currentTheme = localStorage.getItem('takedalive_theme') || 'light';
if (currentTheme !== 'light' && currentTheme !== 'dark') currentTheme = 'light';

let currentView = 'live';
let vaultTab = 'recordings';
let recFilter = 'all';
let selectedBackend = 'auto';
let selectedCodec = 'h264';
let selectedQuality = 'lossless_visual';

let hls = null;
let wsPlayer = null;
let wsLiveEdgeSec = 0;
let wsRetryCount = 0;
let wsKeyonlyMode = false;
let wsKeyonlySupported = true;
let lastVideoTime = -1;
let streamRateSamples = [];
let currentStreamKbps = 0;
let playbackMode = (typeof window !== 'undefined' && window.MediaSource) ? 'ws' : 'hls';
let preferredEdge = 'auto';
let currentPlayingLive = false;
let currentPlayingLocal = null;

let lastHardware = null;
let lastPicarto = null;
let lastRecorder = null;
let lastCompression = null;
let lastCompressionQueue = [];
let lastRecordings = [];
let lastRecordingsDir = 'recordings';
let lastSnapshots = [];
let lastSnapshotsDir = 'snapshots';
let lastChatLogs = [];
let lastChatLogsDir = 'chat_logs';
let alwaysOnTopState = false;
let hostMsgSoundEnabled = true;
let weakNetworkMode = true;
let lastHostChimeAt = 0;
let audioCtx = null;
let lastProgressAt = 0;
let stallRecovering = false;
let fatalNetRetries = 0;
let fatalMediaRecoverAt = 0;
let lastChatState = null;
let lastUpdateState = null;
let updateBannerDismissed = false;
let chatHistoryCache = [];
let chatAutoScroll = true;
let hostOnlyFilter = false;
let copySnapToClipboard = true;
let autoTranslateHost = false;
let translateEngine = 'google';
let translateApiFormat = 'openai';
let channelBookmarks = [];
let chatSearchQuery = '';
let unreadChatCount = 0;
let latestHostMsg = null;
let dismissedHostMsgId = null;
let sentChatHistory = [];
let sentChatIdx = -1;
let telemetryManualExpanded = false;
let hudIdleTimer = null;
let miniMode = localStorage.getItem('takedalive_mini_mode') === '1';
const chatTranslateCache = new Map();
const chatTranslatePending = new Set();
const chatTranslateOpen = new Map();
const canvasState = { flipH: false, rotateDeg: 0, zoom: 1.0, panX: 0, panY: 0 };

let sendingChat = false;
let wsConnectedBefore = false;
let wsReconnectTimer = null;

function esc(s) {
  return String(s || '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function fmtBytes(b) {
  if (!b) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0, v = b;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return v.toFixed(i === 0 ? 0 : 2) + ' ' + units[i];
}

function fmtTime(sec) {
  const sTot = Number(sec || 0);
  const h = Math.floor(sTot / 3600);
  const m = Math.floor((sTot % 3600) / 60);
  const s = sTot % 60;
  return [h, m, s].map(n => String(n).padStart(2, '0')).join(':');
}

function toast(msg) {
  const el = document.getElementById('toast');
  el.textContent = msg;
  el.classList.add('show');
  clearTimeout(window._toastTimer);
  window._toastTimer = setTimeout(() => { el.classList.remove('show'); }, 3200);
}

function localizeError(raw) {
  const s = String(raw || '');
  if (!s) return t('toast.sendFailed');
  if (s.includes('FC2_EMPTY_COMMENT') || s.includes('不能为空')) return t('err.emptyComment');
  if (s.includes('FC2_OFFLINE') || s.includes('离线/未连接')) return t('err.offline');
  if (s.includes('FC2_SEND_TIMEOUT')) return t('err.timeout');
  if (s.includes('FC2_DISCONNECTED')) return t('err.disconnected');
  if (s.includes('FC2_NOT_RUNNING')) return t('err.notRunning');
  if (s.includes('TRANSLATE_API_KEY_EMPTY') || s.includes('ZHIPU_API_KEY_EMPTY')) return t('chat.trErrNoKey');
  if (s.includes('TRANSLATE_RATE_LIMIT') || s.includes('ZHIPU_RATE_LIMIT')) return t('chat.trErrRateLimit');
  if (s.includes('TRANSLATE_AUTH_FAILED') || s.includes('ZHIPU_AUTH_FAILED')) return t('chat.trErrAuth');
  if (s.includes('TRANSLATE_ENDPOINT_NOT_FOUND')) return t('chat.trErrNotFound');
  if (s.includes('TRANSLATE_INVALID_URL')) return t('chat.trErrBadUrl');
  if (s.includes('TRANSLATE_MT_FAILED')) return t('chat.trErrMtFailed');
  if (s.includes('TRANSLATE_MODELS_EMPTY')) return t('tr.modelsEmpty');
  const m = s.match(/FC2_SEND_REJECTED:(-?\d+)/);
  if (m) {
    if (m[1] === '98') return t('err.rateLimited');
    return t('err.rejected', { code: m[1] });
  }
  return s;
}

const AUTHOR_COLORS_LIGHT = ['#0284c7', '#db2777', '#7c3aed', '#059669', '#d97706', '#2563eb', '#e11d48'];
const AUTHOR_COLORS_DARK = ['#38bdf8', '#f472b6', '#a78bfa', '#34d399', '#fbbf24', '#60a5fa', '#fb7185'];
function authorColor(name) {
  const palette = currentTheme === 'dark' ? AUTHOR_COLORS_DARK : AUTHOR_COLORS_LIGHT;
  let h = 0;
  for (let i = 0; i < name.length; i++) h = ((h << 5) - h + name.charCodeAt(i)) | 0;
  return palette[Math.abs(h) % palette.length];
}

/* Theme, View, Theater Mode & Resizable Chat */
function setTheme(theme) {
  currentTheme = theme === 'dark' ? 'dark' : 'light';
  document.documentElement.setAttribute('data-theme', currentTheme);
  localStorage.setItem('takedalive_theme', currentTheme);
  rerenderChatHistory();
}

function toggleTheme() {
  setTheme(currentTheme === 'dark' ? 'light' : 'dark');
}

function switchView(view) {
  currentView = view;
  ['live', 'vault', 'encoder'].forEach(v => {
    const cap = v.charAt(0).toUpperCase() + v.slice(1);
    document.getElementById('railBtn' + cap).classList.toggle('active', v === view);
    document.getElementById('view' + cap).classList.toggle('active', v === view);
  });
}

function toggleChatDock(forceState) {
  const shell = document.getElementById('appShell');
  const nextCollapsed = typeof forceState === 'boolean' ? forceState : !shell.classList.contains('chat-collapsed');
  shell.classList.toggle('chat-collapsed', nextCollapsed);
  document.getElementById('railBtnChat').classList.toggle('active', !nextCollapsed);
  localStorage.setItem('takedalive_chat_collapsed', nextCollapsed ? '1' : '0');
}

function initChatResizer() {
  const savedW = parseInt(localStorage.getItem('takedalive_chat_width') || '360', 10);
  if (!Number.isNaN(savedW)) {
    const clamped = Math.max(300, Math.min(500, savedW));
    document.documentElement.style.setProperty('--chat-width', clamped + 'px');
  }
  const resizer = document.getElementById('chatResizer');
  const shell = document.getElementById('appShell');
  let dragging = false;
  resizer.addEventListener('mousedown', (e) => {
    e.preventDefault();
    dragging = true;
    resizer.classList.add('dragging');
    shell.classList.add('is-resizing');
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';
  });
  window.addEventListener('mousemove', (e) => {
    if (!dragging) return;
    const width = Math.max(300, Math.min(500, window.innerWidth - e.clientX));
    document.documentElement.style.setProperty('--chat-width', width + 'px');
    localStorage.setItem('takedalive_chat_width', String(width));
  });
  window.addEventListener('mouseup', () => {
    if (!dragging) return;
    dragging = false;
    resizer.classList.remove('dragging');
    shell.classList.remove('is-resizing');
    document.body.style.cursor = '';
    document.body.style.userSelect = '';
  });
}

/* Language */
function toggleLang() {
  setLang(currentLang === 'zh' ? 'en' : 'zh');
}

function setLang(lang, persist = true) {
  currentLang = lang === 'en' ? 'en' : 'zh';
  localStorage.setItem('takedalive_lang', currentLang);
  applyStaticI18n();
  if (lastHardware) renderHardware(lastHardware);
  if (lastPicarto) renderPicarto(lastPicarto, false);
  if (lastRecorder) renderRecorder(lastRecorder);
  if (lastCompression) renderCompression(lastCompression);
  renderCompressionQueue(lastCompressionQueue);
  renderRecordings(lastRecordings);
  renderSnapshots(lastSnapshots);
  renderChatLogs(lastChatLogs);
  renderAlwaysOnTop(alwaysOnTopState);
  renderHostSoundUI();
  renderHostOnlyUI();
  renderBookmarks();
  updateJumpButtonText();
  renderHostSticky();
  updateTelemetryCompactState();
  if (lastUpdateState) renderUpdateState(lastUpdateState);
  updateVaultSummary();
  if (lastChatState) renderChatState(lastChatState);
  rerenderChatHistory();
  refreshIcons();
  if (persist) {
    fetch('/api/settings', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ ui_lang: currentLang })
    }).catch(() => {});
  }
}

function applyStaticI18n() {
  document.documentElement.lang = currentLang === 'en' ? 'en' : 'zh-CN';
  document.title = t('pageTitle');
  document.getElementById('railLangLabel').textContent = currentLang === 'en' ? '中' : 'EN';

  document.querySelectorAll('[data-i18n]').forEach(el => {
    const key = el.getAttribute('data-i18n');
    if (key) el.textContent = t(key);
  });
  document.querySelectorAll('[data-i18n-placeholder]').forEach(el => {
    const key = el.getAttribute('data-i18n-placeholder');
    if (key) el.setAttribute('placeholder', t(key));
  });
  document.querySelectorAll('[data-i18n-title]').forEach(el => {
    const key = el.getAttribute('data-i18n-title');
    if (key) el.setAttribute('title', t(key));
  });

  const nickEl = document.getElementById('chatNick');
  if (currentLang === 'en' && nickEl.value === '匿名') nickEl.value = 'Anon';
  else if (currentLang === 'zh' && nickEl.value === 'Anon') nickEl.value = '匿名';

  document.getElementById('recDirPath').textContent =
    vaultTab === 'snapshots' ? lastSnapshotsDir
    : (vaultTab === 'chatlogs' ? lastChatLogsDir : lastRecordingsDir);
}

/* Encoder Radio Cards */
function applyRadioSelections() {
  document.querySelectorAll('[data-backend]').forEach(el => {
    el.classList.toggle('is-selected', el.getAttribute('data-backend') === selectedBackend);
  });
  document.querySelectorAll('[data-codec]').forEach(el => {
    el.classList.toggle('is-selected', el.getAttribute('data-codec') === selectedCodec);
  });
  document.querySelectorAll('[data-quality]').forEach(el => {
    el.classList.toggle('is-selected', el.getAttribute('data-quality') === selectedQuality);
  });
}

function selectBackend(val) {
  selectedBackend = val;
  applyRadioSelections();
  saveSettings();
}
function selectCodec(val) {
  selectedCodec = val;
  applyRadioSelections();
  saveSettings();
}
function selectQuality(val) {
  selectedQuality = val;
  applyRadioSelections();
  saveSettings();
}
function syncAutoRecordFrom(sourceEl) {
  const checked = !!sourceEl.checked;
  const s = document.getElementById('chkAutoRecordSettings');
  if (s) s.checked = checked;
}
function syncAutoSaveChatFrom(sourceEl) {
  const checked = !!sourceEl.checked;
  const d = document.getElementById('chkAutoSaveChatDrawer');
  const s = document.getElementById('chkAutoSaveChatSettings');
  if (d) d.checked = checked;
  if (s) s.checked = checked;
}

/* Host Message Alert Chime (Web Audio API, zero external assets) */
function ensureAudioContext() {
  if (!audioCtx) {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (AC) audioCtx = new AC();
  }
  if (audioCtx && audioCtx.state === 'suspended') {
    audioCtx.resume().catch(() => {});
  }
  return audioCtx;
}

function playHostChime(force = false) {
  const now = Date.now();
  if (!force && now - lastHostChimeAt < 1200) return;
  lastHostChimeAt = now;
  const ctx = ensureAudioContext();
  if (!ctx) return;

  const t0 = ctx.currentTime + 0.01;
  const notes = [
    { freq: 1318.51, start: 0.0, dur: 0.19, type: 'sine', peak: 0.18 },
    { freq: 1760.00, start: 0.095, dur: 0.28, type: 'sine', peak: 0.20 },
    { freq: 2637.02, start: 0.095, dur: 0.18, type: 'triangle', peak: 0.035 }
  ];
  notes.forEach(n => {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = n.type;
    osc.frequency.setValueAtTime(n.freq, t0 + n.start);
    gain.gain.setValueAtTime(0.0001, t0 + n.start);
    gain.gain.linearRampToValueAtTime(n.peak, t0 + n.start + 0.014);
    gain.gain.exponentialRampToValueAtTime(0.0001, t0 + n.start + n.dur);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(t0 + n.start);
    osc.stop(t0 + n.start + n.dur + 0.02);
  });

  const btn = document.getElementById('btnHostSound');
  if (btn) {
    btn.classList.remove('is-pinging');
    void btn.offsetWidth;
    btn.classList.add('is-pinging');
  }
}

function renderHostSoundUI() {
  const btn = document.getElementById('btnHostSound');
  const chk = document.getElementById('chkHostMsgSound');
  if (btn) {
    btn.classList.toggle('is-active', hostMsgSoundEnabled);
    btn.classList.toggle('is-muted', !hostMsgSoundEnabled);
    btn.setAttribute('title', hostMsgSoundEnabled ? t('chat.hostSoundOn') : t('chat.hostSoundOff'));
  }
  if (chk) chk.checked = hostMsgSoundEnabled;
}

function syncHostSoundFrom(sourceEl) {
  hostMsgSoundEnabled = !!sourceEl.checked;
  renderHostSoundUI();
}

function toggleHostMsgSound() {
  hostMsgSoundEnabled = !hostMsgSoundEnabled;
  renderHostSoundUI();
  saveSettings();
  toast(hostMsgSoundEnabled ? t('toast.hostSoundOn') : t('toast.hostSoundOff'));
  if (hostMsgSoundEnabled) playHostChime(true);
}

function syncWeakNetFrom(sourceEl) {
  weakNetworkMode = !!sourceEl.checked;
  const a = document.getElementById('chkWeakNet');
  const b = document.getElementById('chkWeakNetSettings');
  if (a) a.checked = weakNetworkMode;
  if (b) b.checked = weakNetworkMode;
  toast(weakNetworkMode ? t('toast.weakNetOn') : t('toast.weakNetOff'));
}

function isHostMessage(m) {
  return !m.is_system && !m.anonymous && !!m.user_name &&
    !!(lastChatState && lastChatState.host_name && m.user_name === lastChatState.host_name);
}

/* Always-On-Top Window Pinning */
function renderAlwaysOnTop(pinned) {
  alwaysOnTopState = !!pinned;
  const btn = document.getElementById('btnAlwaysOnTop');
  const txt = document.getElementById('pinBtnText');
  const chk = document.getElementById('chkAlwaysOnTopSettings');
  if (btn) btn.classList.toggle('is-pinned', alwaysOnTopState);
  if (txt) txt.textContent = alwaysOnTopState ? t('window.pinned') : t('window.pin');
  if (chk) chk.checked = alwaysOnTopState;
}

async function setAlwaysOnTop(enabled) {
  try {
    const res = await fetch('/api/window/always-on-top', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ always_on_top: !!enabled })
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok) {
      renderAlwaysOnTop(!!data.always_on_top);
      toast(data.always_on_top ? t('toast.pinnedOn') : t('toast.pinnedOff'));
    }
  } catch (_) {}
}

function toggleAlwaysOnTop() {
  setAlwaysOnTop(!alwaysOnTopState);
}

/* Chat UI Helpers */
function toggleRoomDrawer() {
  document.getElementById('chatRoomDrawer').classList.toggle('open');
}
function toggleRoomNotice() {
  document.getElementById('chatRoomInfo').classList.toggle('expanded');
}
function updateAnonUI() {
  const isAnon = document.getElementById('chkAnonymous').checked;
  document.getElementById('anonChip').classList.toggle('is-active', isAnon);
  document.getElementById('chatNick').classList.toggle('show', !isAnon);
}
function scrollChatToBottom() {
  const box = document.getElementById('chatMessages');
  box.scrollTop = box.scrollHeight;
  chatAutoScroll = true;
  unreadChatCount = 0;
  updateJumpButtonText();
  document.getElementById('chatJumpBtn').classList.remove('show');
}

function updateJumpButtonText() {
  const span = document.getElementById('chatJumpText');
  if (!span) return;
  span.textContent = unreadChatCount > 0
    ? t('chat.jumpUnread', { count: unreadChatCount })
    : t('chat.jumpLatest');
}

function toggleMiniMode(forceState) {
  miniMode = typeof forceState === 'boolean' ? forceState : !miniMode;
  const shell = document.getElementById('appShell');
  if (shell) shell.classList.toggle('mini-mode', miniMode);
  const btn = document.getElementById('railBtnMini');
  if (btn) btn.classList.toggle('active', miniMode);
  localStorage.setItem('takedalive_mini_mode', miniMode ? '1' : '0');
}

function toggleTelemetryExpand() {
  telemetryManualExpanded = !telemetryManualExpanded;
  updateTelemetryCompactState();
}

function updateTelemetryCompactState() {
  const card = document.getElementById('telemetryCard');
  const label = document.getElementById('teleToggleLabel');
  if (!card) return;
  const recording = !!(lastRecorder && lastRecorder.is_recording);
  const compact = !recording && !telemetryManualExpanded;
  card.classList.toggle('is-compact', compact);
  card.classList.toggle('is-recording', recording);
  if (label) label.textContent = compact ? t('tele.expand') : t('tele.collapse');
}

function toggleCanvasPopover(ev) {
  if (ev) ev.stopPropagation();
  const pop = document.getElementById('canvasToolsPopover');
  const stage = document.getElementById('playerStage');
  if (!pop) return;
  const open = !pop.classList.contains('show');
  pop.classList.toggle('show', open);
  if (stage) {
    stage.classList.toggle('popover-open', open);
    if (open) stage.classList.remove('hud-idle');
  }
}

function closeCanvasPopover() {
  const pop = document.getElementById('canvasToolsPopover');
  const stage = document.getElementById('playerStage');
  if (pop) pop.classList.remove('show');
  if (stage) stage.classList.remove('popover-open');
}

function initHudAutoHide() {
  const stage = document.getElementById('playerStage');
  if (!stage) return;
  const wake = () => {
    stage.classList.remove('hud-idle');
    clearTimeout(hudIdleTimer);
    hudIdleTimer = setTimeout(() => {
      if (!stage.classList.contains('popover-open')) {
        stage.classList.add('hud-idle');
      }
    }, 2500);
  };
  ['mousemove', 'pointerdown', 'mouseenter'].forEach(ev => stage.addEventListener(ev, wake, { passive: true }));
  stage.addEventListener('mouseleave', () => {
    if (!stage.classList.contains('popover-open')) stage.classList.add('hud-idle');
  });
  wake();
}

function toggleBookmarkPopover(ev) {
  if (ev) ev.stopPropagation();
  const pop = document.getElementById('bookmarkPopover');
  if (!pop) return;
  const open = !pop.classList.contains('show');
  if (open) renderBookmarks();
  pop.classList.toggle('show', open);
}

function closeBookmarkPopover() {
  const pop = document.getElementById('bookmarkPopover');
  if (pop) pop.classList.remove('show');
}

function renderBookmarks() {
  const box = document.getElementById('bookmarkList');
  if (!box) return;
  if (!channelBookmarks.length) {
    box.innerHTML = `<div class="bm-empty">${esc(t('bm.empty'))}</div>`;
    return;
  }
  box.innerHTML = channelBookmarks.map((b, idx) => `
    <div class="bm-item" onclick="applyBookmark(${idx})">
      <div class="bm-item-main">
        <div class="bm-item-name">${esc(b.name || b.picarto_channel)}</div>
        <div class="bm-item-sub mono">picarto.tv/${esc(b.picarto_channel)}${b.fc2_room_id ? ' · #' + esc(b.fc2_room_id) : ''}</div>
      </div>
      <button type="button" class="btn btn-danger-ghost btn-icon" style="width:24px;height:24px;" onclick="event.stopPropagation(); deleteBookmark(${idx})" title="${esc(t('bm.delete'))}">
        <i data-lucide="trash-2" class="lucide-sm"></i>
      </button>
    </div>
  `).join('');
  refreshIcons();
}

async function persistBookmarks() {
  await fetch('/api/settings', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ bookmarks: channelBookmarks })
  }).catch(() => {});
}

async function saveCurrentBookmark() {
  const ch = (document.getElementById('channelInput')?.value || '').trim();
  const room = (document.getElementById('chatRoomInput')?.value || '').trim();
  if (!ch) return;
  const idx = channelBookmarks.findIndex(b => b.picarto_channel.toLowerCase() === ch.toLowerCase() && b.fc2_room_id === room);
  const entry = { name: ch, picarto_channel: ch, fc2_room_id: room };
  if (idx >= 0) channelBookmarks[idx] = entry;
  else channelBookmarks.unshift(entry);
  if (channelBookmarks.length > 20) channelBookmarks.length = 20;
  renderBookmarks();
  await persistBookmarks();
  toast(t('bm.saved', { channel: ch }));
}

async function deleteBookmark(idx) {
  channelBookmarks.splice(idx, 1);
  renderBookmarks();
  await persistBookmarks();
}

async function applyBookmark(idx) {
  const b = channelBookmarks[idx];
  if (!b) return;
  closeBookmarkPopover();
  document.getElementById('channelInput').value = b.picarto_channel;
  await switchChannel();
  if (b.fc2_room_id) {
    document.getElementById('chatRoomInput').value = b.fc2_room_id;
    await switchChatRoom();
  }
  toast(t('bm.switched', { channel: b.picarto_channel, room: b.fc2_room_id || '-' }));
}

function syncAutoTranslateHostFrom(el) {
  autoTranslateHost = !!el.checked;
  const a = document.getElementById('chkAutoTranslateHost');
  const b = document.getElementById('chkAutoTrHostDrawer');
  if (a) a.checked = autoTranslateHost;
  if (b) b.checked = autoTranslateHost;
}

function canAutoTranslate() {
  if (translateEngine !== 'ai') return true;
  const url = (document.getElementById('translateApiUrlInput')?.value || '').trim().toLowerCase();
  const key = (document.getElementById('translateApiKeyInput')?.value || '').trim();
  if (key) return true;
  return url.includes('localhost') || url.includes('127.0.0.1') || url.includes('192.168.') || url.includes('10.');
}

function renderTranslateEngineUI() {
  const isAi = translateEngine === 'ai';
  const btnG = document.getElementById('btnTrEngineGoogle');
  const btnA = document.getElementById('btnTrEngineAi');
  const rowG = document.getElementById('translateGoogleRow');
  const panelA = document.getElementById('translateAiPanel');
  if (btnG) btnG.classList.toggle('active', !isAi);
  if (btnA) btnA.classList.toggle('active', isAi);
  if (rowG) rowG.style.display = isAi ? 'none' : 'flex';
  if (panelA) panelA.style.display = isAi ? 'block' : 'none';

  const fmtSel = document.getElementById('translateApiFormatSelect');
  if (fmtSel) fmtSel.value = translateApiFormat;

  const urlInput = document.getElementById('translateApiUrlInput');
  const modelInput = document.getElementById('translateModelInput');
  if (urlInput) {
    if (translateApiFormat === 'anthropic') {
      urlInput.placeholder = 'https://api.anthropic.com/v1/messages';
    } else if (translateApiFormat === 'gemini') {
      urlInput.placeholder = 'https://generativelanguage.googleapis.com/v1beta';
    } else {
      urlInput.placeholder = 'https://open.bigmodel.cn/api/paas/v4/chat/completions';
    }
  }
  if (modelInput) {
    if (translateApiFormat === 'anthropic') {
      modelInput.placeholder = 'claude-3-5-haiku-latest';
    } else if (translateApiFormat === 'gemini') {
      modelInput.placeholder = 'gemini-2.0-flash';
    } else {
      modelInput.placeholder = 'glm-4.7-flash';
    }
  }
}

async function setTranslateEngine(engine) {
  translateEngine = engine === 'ai' ? 'ai' : 'google';
  renderTranslateEngineUI();
  chatTranslateCache.clear();
  chatTranslateOpen.clear();
  try {
    await fetch('/api/settings', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ translate_engine: translateEngine })
    });
  } catch {}
}

function onTranslateFormatChange(fmt) {
  translateApiFormat = (fmt === 'anthropic' || fmt === 'gemini') ? fmt : 'openai';
  const sel = document.getElementById('translateModelSelect');
  if (sel) sel.style.display = 'none';
  renderTranslateEngineUI();
}

function toggleChatSearch() {
  const bar = document.getElementById('chatSearchBar');
  const btn = document.getElementById('btnChatSearch');
  if (!bar) return;
  const open = !bar.classList.contains('show');
  bar.classList.toggle('show', open);
  if (btn) btn.classList.toggle('is-active', open);
  if (open) {
    const inp = document.getElementById('chatSearchInput');
    if (inp) inp.focus();
  } else {
    clearChatSearch();
  }
}

function onChatSearchInput() {
  chatSearchQuery = (document.getElementById('chatSearchInput')?.value || '').trim().toLowerCase();
  rerenderChatHistory();
}

function clearChatSearch() {
  const inp = document.getElementById('chatSearchInput');
  if (inp) inp.value = '';
  chatSearchQuery = '';
  const bar = document.getElementById('chatSearchBar');
  const btn = document.getElementById('btnChatSearch');
  if (bar) bar.classList.remove('show');
  if (btn) btn.classList.remove('is-active');
  rerenderChatHistory();
}

function renderHostSticky() {
  const box = document.getElementById('chatHostSticky');
  if (!box) return;
  if (!latestHostMsg || latestHostMsg.id === dismissedHostMsgId) {
    box.classList.remove('show');
    return;
  }
  box.classList.add('show');
  const meta = document.getElementById('chatHostStickyMeta');
  const txt = document.getElementById('chatHostStickyText');
  const tr = document.getElementById('chatHostStickyTr');
  if (meta) meta.textContent = latestHostMsg.timestamp || '';
  if (txt) txt.textContent = latestHostMsg.text || '';
  if (tr) {
    const lang = currentLang === 'en' ? 'en' : 'zh';
    const cached = chatTranslateCache.get(`${lang}|${latestHostMsg.text}`);
    if (cached) {
      tr.textContent = cached;
      tr.classList.add('show');
    } else {
      tr.textContent = '';
      tr.classList.remove('show');
    }
  }
}

function dismissHostSticky() {
  if (latestHostMsg) dismissedHostMsgId = latestHostMsg.id;
  renderHostSticky();
}

function jumpToLatestHostMessage() {
  if (!latestHostMsg) return;
  const target = document.querySelector(`.chat-row[data-msg-id="${CSS.escape(String(latestHostMsg.id))}"]`);
  if (target) {
    target.scrollIntoView({ behavior: 'smooth', block: 'center' });
    target.classList.remove('is-host-ping');
    void target.offsetWidth;
    target.classList.add('is-host-ping');
  }
}

function toggleQuickPhrases() {
  const bar = document.getElementById('chatQuickPhrases');
  const btn = document.getElementById('btnQuickPhrases');
  if (!bar) return;
  const open = !bar.classList.contains('show');
  bar.classList.toggle('show', open);
  if (btn) btn.classList.toggle('is-active', open);
}

function insertQuickPhrase(phrase) {
  const inp = document.getElementById('chatInput');
  if (!inp) return;
  const cur = inp.value.trim();
  inp.value = cur ? `${cur} ${phrase}` : phrase;
  inp.focus();
}

function handleChatInputKeydown(e) {
  if (e.key === 'Enter' && !e.isComposing && e.keyCode !== 229) {
    e.preventDefault();
    sendChat();
    return;
  }
  const inp = e.target;
  if (e.key === 'ArrowUp' && sentChatHistory.length > 0) {
    e.preventDefault();
    if (sentChatIdx < sentChatHistory.length - 1) sentChatIdx++;
    inp.value = sentChatHistory[sentChatHistory.length - 1 - sentChatIdx] || '';
  } else if (e.key === 'ArrowDown' && sentChatIdx >= 0) {
    e.preventDefault();
    sentChatIdx--;
    inp.value = sentChatIdx >= 0 ? (sentChatHistory[sentChatHistory.length - 1 - sentChatIdx] || '') : '';
  }
}

async function translateComposerToJa() {
  const inp = document.getElementById('chatInput');
  const btn = document.getElementById('btnTranslateToJa');
  if (!inp) return;
  const raw = inp.value.trim();
  if (!raw) {
    toast(t('chat.toJaEmpty'));
    return;
  }
  if (btn) btn.disabled = true;
  try {
    const res = await fetch('/api/chat/translate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ text: raw, target_lang: 'ja' })
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok && data.translated) {
      inp.value = data.translated;
      inp.focus();
      toast(t('chat.toJaDone'));
    } else {
      toast(localizeError(data.error) || t('chat.trErrFailed', { err: res.status }));
    }
  } catch (e) {
    toast(t('chat.trErrFailed', { err: (e && e.message) || '' }));
  } finally {
    if (btn) btn.disabled = false;
  }
}

/* Bootstrap */
async function bootstrap() {
  setTheme(currentTheme);
  initChatResizer();
  initHudAutoHide();
  initPlayerControls();
  toggleMiniMode(miniMode);
  const collapsed = localStorage.getItem('takedalive_chat_collapsed') === '1';
  toggleChatDock(collapsed);

  document.addEventListener('click', (e) => {
    if (!e.target.closest('.omnibox-wrap')) closeBookmarkPopover();
    if (!e.target.closest('#canvasToolsPopover') && !e.target.closest('#btnCanvasMenu')) closeCanvasPopover();
  });

  const feed = document.getElementById('chatMessages');
  feed.addEventListener('scroll', () => {
    const dist = feed.scrollHeight - feed.scrollTop - feed.clientHeight;
    chatAutoScroll = dist < 48;
    if (chatAutoScroll) unreadChatCount = 0;
    updateJumpButtonText();
    document.getElementById('chatJumpBtn').classList.toggle('show', !chatAutoScroll && chatHistoryCache.length > 0);
  });

  window.addEventListener('keydown', (e) => {
    const tag = (e.target && e.target.tagName) ? e.target.tagName.toUpperCase() : '';
    const isTyping = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (e.target && e.target.isContentEditable);

    if (e.altKey && (e.key === 'c' || e.key === 'C')) {
      e.preventDefault();
      toggleChatDock();
    } else if (e.altKey && (e.key === 'm' || e.key === 'M')) {
      e.preventDefault();
      toggleMiniMode();
    } else if (e.altKey && (e.key === 's' || e.key === 'S')) {
      e.preventDefault();
      takeSnapshot();
    } else if (e.altKey && (e.key === 't' || e.key === 'T')) {
      e.preventDefault();
      toggleAlwaysOnTop();
    } else if (e.key === 'Escape') {
      closeLightbox();
      closeChatLogModal();
      closeConfirmModal();
      closeCanvasPopover();
      closeBookmarkPopover();
    } else if (!isTyping && !e.ctrlKey && !e.metaKey && !e.altKey && currentView === 'live') {
      const video = document.getElementById('videoPlayer');
      if (e.code === 'Space') {
        e.preventDefault();
        togglePlayerPlay();
      } else if (e.key === 'm' || e.key === 'M') {
        togglePlayerMute();
      } else if (e.key === 'f' || e.key === 'F') {
        togglePlayerFullscreen();
      } else if (e.key === 'l' || e.key === 'L') {
        syncToLiveEdge();
      } else if (e.key === 'p' || e.key === 'P') {
        togglePiP();
      }
    }
  });
  setInterval(updatePlayerHud, 1000);
  setInterval(checkPlaybackStall, 2000);

  const videoEl = document.getElementById('videoPlayer');
  videoEl.addEventListener('timeupdate', () => {
    if (Math.abs(videoEl.currentTime - lastVideoTime) > 0.01) {
      lastVideoTime = videoEl.currentTime;
      lastProgressAt = Date.now();
      stallRecovering = false;
    }
  });
  ['playing', 'canplay'].forEach(evName => {
    videoEl.addEventListener(evName, () => {
      lastProgressAt = Date.now();
      stallRecovering = false;
      if (evName === 'playing') fatalNetRetries = 0;
    });
  });
  videoEl.addEventListener('waiting', () => {
    if (!currentPlayingLive || currentPlayingLocal || videoEl.seeking) return;
    if (videoEl.buffered && videoEl.buffered.length > 0) {
      for (let i = 0; i < videoEl.buffered.length; i++) {
        const bStart = videoEl.buffered.start(i);
        if (bStart > videoEl.currentTime + 0.02 && bStart - videoEl.currentTime < 10) {
          videoEl.currentTime = bStart + 0.03;
          break;
        }
      }
    }
  });
  ['pointerdown', 'keydown'].forEach(evName => {
    window.addEventListener(evName, () => ensureAudioContext(), { once: true, passive: true });
  });

  updateAnonUI();
  applyStaticI18n();
  refreshIcons();

  try {
    const res = await fetch('/api/bootstrap');
    const data = await res.json();

    if (data.config && (data.config.ui_lang === 'zh' || data.config.ui_lang === 'en')) {
      currentLang = data.config.ui_lang;
      localStorage.setItem('takedalive_lang', currentLang);
    }
    if (data.recordings_dir) lastRecordingsDir = data.recordings_dir;
    if (data.snapshots_dir) lastSnapshotsDir = data.snapshots_dir;
    if (data.chat_logs_dir) lastChatLogsDir = data.chat_logs_dir;
    document.getElementById('channelInput').value = data.config.picarto_channel;
    document.getElementById('chatRoomInput').value = data.config.fc2_room_id;
    document.getElementById('chatRoomPillText').textContent = '#' + data.config.fc2_room_id;

    const autoRec = !!data.config.auto_record_on_live;
    const chkAutoRecS = document.getElementById('chkAutoRecordSettings');
    if (chkAutoRecS) chkAutoRecS.checked = autoRec;
    const closeSel = document.getElementById('closeActionSelect');
    if (closeSel) closeSel.value = data.config.close_action || 'ask';
    document.getElementById('chkNotifyOnLive').checked = data.config.notify_on_live !== false;
    const autoSaveChat = data.config.auto_save_chat !== false;
    document.getElementById('chkAutoSaveChatDrawer').checked = autoSaveChat;
    document.getElementById('chkAutoSaveChatSettings').checked = autoSaveChat;
    hostMsgSoundEnabled = data.config.host_msg_sound !== false;
    renderHostSoundUI();
    preferredEdge = data.config.preferred_edge || 'auto';
    const edgeSel = document.getElementById('edgeNodeSelect');
    if (edgeSel) edgeSel.value = preferredEdge;
    renderPlaybackModeButtons();
    weakNetworkMode = data.config.weak_network_mode !== false;
    document.getElementById('chkWeakNet').checked = weakNetworkMode;
    document.getElementById('chkWeakNetSettings').checked = weakNetworkMode;
    document.getElementById('chkAutoCheckUpdate').checked = data.config.auto_check_update !== false;
    copySnapToClipboard = data.config.copy_snapshot_to_clipboard !== false;
    const chkClip = document.getElementById('chkCopySnapClipboard');
    if (chkClip) chkClip.checked = copySnapToClipboard;
    autoTranslateHost = !!data.config.auto_translate_host;
    const chkAth = document.getElementById('chkAutoTranslateHost');
    if (chkAth) chkAth.checked = autoTranslateHost;
    const chkAthD = document.getElementById('chkAutoTrHostDrawer');
    if (chkAthD) chkAthD.checked = autoTranslateHost;
    channelBookmarks = Array.isArray(data.config.bookmarks) ? data.config.bookmarks : [];
    renderBookmarks();
    translateEngine = data.config.translate_engine === 'ai' ? 'ai' : 'google';
    translateApiFormat = (data.config.translate_api_format === 'anthropic' || data.config.translate_api_format === 'gemini')
      ? data.config.translate_api_format
      : 'openai';
    const urlInput = document.getElementById('translateApiUrlInput');
    if (urlInput && typeof data.config.translate_api_url === 'string') urlInput.value = data.config.translate_api_url;
    const modelInput = document.getElementById('translateModelInput');
    if (modelInput && typeof data.config.translate_model === 'string') modelInput.value = data.config.translate_model;
    const keyInput = document.getElementById('translateApiKeyInput');
    if (keyInput && typeof data.config.translate_api_key === 'string') keyInput.value = data.config.translate_api_key;
    renderTranslateEngineUI();
    initCanvasInteractions();
    renderHostOnlyUI();
    if (data.app_version) {
      document.getElementById('updateVersionPill').textContent = 'v' + data.app_version;
    }
    renderAlwaysOnTop(!!data.config.always_on_top);

    selectedBackend = data.config.compression.backend || 'auto';
    selectedCodec = data.config.compression.codec || 'h264';
    selectedQuality = data.config.compression.quality_profile || 'lossless_visual';
    applyRadioSelections();

    document.getElementById('chkAutoCompress').checked = !!data.config.compression.auto_compress;
    document.getElementById('chkDeleteRaw').checked = !!data.config.compression.delete_raw_after_compress;

    applyStaticI18n();
    if (data.hardware) renderHardware(data.hardware);
    if (data.picarto) renderPicarto(data.picarto, true);
    if (data.recorder) renderRecorder(data.recorder);
    if (data.compression) renderCompression(data.compression);
    renderCompressionQueue(data.compression_queue || []);
    renderRecordings(data.recordings || []);
    renderSnapshots(data.snapshots || []);
    renderChatLogs(data.chat_logs || []);
    if (data.update) renderUpdateState(data.update);
    if (data.chat_state) renderChatState(data.chat_state);

    chatHistoryCache = [];
    feed.innerHTML = '';
    (data.chat_history || []).forEach(m => appendChatMessage(m, false));
  } catch (e) {
    toast(String(e));
  }

  refreshIcons();
  connectWs();
}

/* Renderers */
function renderHardware(hw) {
  lastHardware = hw;
  const heroTitle = document.getElementById('hwHeroTitle');
  const heroSub = document.getElementById('hwHeroSub');
  if (hw && hw.recommended_h264 === 'detecting') {
    if (heroTitle) heroTitle.textContent = t('hw.detecting');
    if (heroSub) heroSub.textContent = t('hw.detectingDetail');
    document.getElementById('hwPillH264').textContent = 'H.264: ...';
    document.getElementById('hwPillHevc').textContent = 'HEVC: ...';
    return;
  }
  const gpuNames = (hw.gpus || []).map(g => g.name).join(', ') || 'CPU';
  const label = (hw.has_discrete_gpu && hw.recommended_h264 !== 'libx264' && hw.recommended_h264 !== 'none')
    ? t('hw.gpuReady', { enc: hw.recommended_h264 })
    : t('hw.cpuMode', { enc: hw.recommended_h264 });

  if (heroTitle) heroTitle.textContent = label;
  if (heroSub) heroSub.textContent = t('hw.detail', {
    gpus: gpuNames,
    h264: hw.recommended_h264,
    hevc: hw.recommended_hevc
  });
  document.getElementById('hwPillH264').textContent = `H.264: ${hw.recommended_h264}`;
  document.getElementById('hwPillHevc').textContent = `HEVC: ${hw.recommended_hevc}`;
}

function updateRailStatusDot() {
  const dot = document.getElementById('railLiveDot');
  if (lastRecorder && lastRecorder.is_recording) {
    dot.className = 'rail-dot rec';
  } else if (lastPicarto && (lastPicarto.online || lastPicarto.streaming)) {
    dot.className = 'rail-dot live';
  } else {
    dot.className = 'rail-dot';
  }
}

function renderPicarto(p, tryPlay) {
  lastPicarto = p;
  const badge = document.getElementById('liveBadge');
  const dot = document.getElementById('liveDot');
  const badgeText = document.getElementById('liveBadgeText');
  const titleEl = document.getElementById('streamTitle');
  const metaEl = document.getElementById('streamMeta');
  const streamerAvatar = document.getElementById('streamerAvatar');
  document.getElementById('openPicartoLink').href = `https://picarto.tv/${encodeURIComponent(p.channel)}`;

  const avatarUrl = p.avatar || '/assets/avatar.png';
  streamerAvatar.src = avatarUrl;
  document.getElementById('overlayAvatar').src = avatarUrl;

  const isLive = !!(p.online || p.streaming);
  badge.className = 'pill' + (isLive ? ' is-live' : '');
  dot.className = 'dot ' + (isLive ? 'green' : '');
  streamerAvatar.classList.toggle('is-live', isLive);
  badgeText.textContent = isLive ? t('live.online', { viewers: p.viewers }) : t('live.offline');
  updateRailStatusDot();

  titleEl.textContent = `${p.channel} — ${p.title || t('stream.noTitle')}`;
  metaEl.innerHTML = [
    p.video_info ? `<span class="pill pill-xs is-hw">${esc(p.video_info)}</span>` : null,
    p.edge_origin ? `<span>${esc(t('stream.node', {
      edge: (() => {
        const bits = [];
        if (p.edge_latency_ms != null) bits.push(`${p.edge_latency_ms}ms`);
        if (p.edge_speed_kbps != null) bits.push(`${p.edge_speed_kbps} KB/s`);
        return bits.length ? `${p.edge_origin} (${bits.join(' · ')})` : p.edge_origin;
      })()
    }))}</span>` : null,
    p.last_live ? `<span>${esc(t('stream.lastLive', { time: p.last_live }))}</span>` : null,
    `<span class="tnum">${esc(t('stream.refreshed', { time: p.checked_at }))}</span>`
  ].filter(Boolean).join('<span class="meta-sep">·</span>');

  if (currentPlayingLocal) return;

  const overlay = document.getElementById('playerOverlay');
  const thumb = document.getElementById('offlineThumb');
  if (isLive) {
    overlay.classList.add('hidden');
    if (tryPlay && !currentPlayingLive) {
      startLivePlayback();
    }
  } else {
    if (currentPlayingLive) stopLivePlayback();
    overlay.classList.remove('hidden');
    document.getElementById('overlayTitle').textContent = t('player.offlineTitle', { channel: p.channel });
    document.getElementById('overlaySub').textContent = p.last_live
      ? t('player.offlineLastLive', { time: p.last_live })
      : t('player.offlineAutoWait');
    if (p.thumbnail) {
      thumb.src = p.thumbnail;
      thumb.style.display = 'block';
    } else {
      thumb.style.display = 'none';
    }
  }
  updatePlayerHud();
}

function recordStreamBytes(bytes) {
  if (!bytes || bytes <= 0) return;
  const now = Date.now();
  streamRateSamples.push({ t: now, b: bytes });
  const cutoff = now - 3500;
  while (streamRateSamples.length > 0 && streamRateSamples[0].t < cutoff) {
    streamRateSamples.shift();
  }
}

function computeStreamKbps() {
  const now = Date.now();
  const cutoff = now - 3500;
  while (streamRateSamples.length > 0 && streamRateSamples[0].t < cutoff) {
    streamRateSamples.shift();
  }
  if (streamRateSamples.length === 0) {
    currentStreamKbps = 0;
    return 0;
  }
  const totalBytes = streamRateSamples.reduce((acc, s) => acc + s.b, 0);
  const spanMs = Math.max(600, now - streamRateSamples[0].t);
  currentStreamKbps = Math.round(totalBytes / (spanMs / 1000) / 1024);
  return currentStreamKbps;
}

function getVideoBufferAhead(video) {
  if (!video || !video.buffered || video.buffered.length === 0) return 0;
  for (let i = 0; i < video.buffered.length; i++) {
    if (video.currentTime >= video.buffered.start(i) - 0.05 && video.currentTime <= video.buffered.end(i)) {
      return Math.max(0, video.buffered.end(i) - video.currentTime);
    }
  }
  return 0;
}

function updatePlayerHud() {
  const hud = document.getElementById('playerHud');
  const overlay = document.getElementById('playerOverlay');
  const btnSync = document.getElementById('btnLiveSync');
  const latText = document.getElementById('liveLatencyText');
  const spec = document.getElementById('playerSpecPill');
  const bufPill = document.getElementById('playerBufPill');
  const ratePill = document.getElementById('playerRatePill');
  const video = document.getElementById('videoPlayer');

  const overlayHidden = overlay.classList.contains('hidden');
  hud.classList.toggle('show', overlayHidden);
  syncPlayerControls();
  if (!overlayHidden) return;

  if (video && video.videoWidth > 0 && video.videoHeight > 0) {
    spec.style.display = 'inline-flex';
    spec.textContent = `${video.videoWidth}x${video.videoHeight}`;
  } else {
    spec.style.display = 'none';
  }

  if (currentPlayingLive && !currentPlayingLocal && video) {
    const ahead = getVideoBufferAhead(video);
    bufPill.style.display = 'inline-flex';
    if (stallRecovering) {
      bufPill.className = 'hud-pill mono is-warn';
      bufPill.textContent = t('player.recovering');
    } else {
      bufPill.className = 'hud-pill mono ' + (ahead >= 4 ? 'is-good' : (ahead < 2 ? 'is-warn' : ''));
      bufPill.textContent = `BUF ${ahead.toFixed(1)}s`;
    }
    if (ratePill) {
      const kbps = computeStreamKbps();
      const req = (lastPicarto && lastPicarto.video_bitrate_kbps) || 0;
      if (kbps > 0) {
        ratePill.style.display = 'inline-flex';
        if (!wsKeyonlyMode && req > 0 && kbps < req * 0.72) {
          ratePill.className = 'hud-pill mono is-danger';
          ratePill.textContent = `${kbps} KB/s !`;
          ratePill.title = t('player.rateLowWarn', { cur: kbps, req });
        } else {
          ratePill.className = 'hud-pill mono' + (req > 0 && kbps >= req * 0.95 ? ' is-good' : '');
          ratePill.textContent = wsKeyonlyMode ? `${kbps} KB/s · Lite` : `${kbps} KB/s`;
          ratePill.title = req > 0 ? t('player.rateNormal', { cur: kbps, req }) : '';
        }
      } else {
        ratePill.style.display = 'none';
      }
    }
  } else {
    bufPill.style.display = 'none';
    if (ratePill) ratePill.style.display = 'none';
  }

  if (currentPlayingLive && !currentPlayingLocal) {
    btnSync.style.display = 'inline-flex';
    let latency = null;
    if (hls && typeof hls.latency === 'number' && Number.isFinite(hls.latency)) {
      latency = hls.latency;
    } else if (wsPlayer && wsLiveEdgeSec > 0 && video) {
      latency = Math.max(0, wsLiveEdgeSec - video.currentTime);
    } else if (video && video.buffered && video.buffered.length > 0) {
      const end = video.buffered.end(video.buffered.length - 1);
      if (Number.isFinite(end)) latency = Math.max(0, end - video.currentTime);
    }
    latText.textContent = latency !== null ? `LIVE · ${latency.toFixed(1)}s` : 'LIVE';
  } else {
    btnSync.style.display = 'none';
  }
}

function syncToLiveEdge() {
  const video = document.getElementById('videoPlayer');
  if (!currentPlayingLive || currentPlayingLocal) return;
  if (hls && typeof hls.liveSyncPosition === 'number' && Number.isFinite(hls.liveSyncPosition)) {
    video.currentTime = hls.liveSyncPosition;
  } else if (video.buffered && video.buffered.length > 0) {
    const end = video.buffered.end(video.buffered.length - 1);
    video.currentTime = Math.max(0, end - (wsPlayer ? 0.5 : 0.6));
  }
  video.play().catch(() => {});
  updatePlayerHud();
  toast(t('player.syncedLive'));
}

async function togglePiP() {
  const video = document.getElementById('videoPlayer');
  try {
    if (document.pictureInPictureElement) {
      await document.exitPictureInPicture();
    } else if (video && video.requestPictureInPicture) {
      await video.requestPictureInPicture();
    } else {
      toast(t('player.pipUnsupported'));
    }
  } catch (_) {
    toast(t('player.pipUnsupported'));
  }
}

function renderKeyonlyButton() {
  const btn = document.getElementById('btnKeyonly');
  if (!btn) return;
  btn.style.display = playbackMode === 'ws' ? 'inline-flex' : 'none';
  btn.classList.toggle('is-keyonly-active', !!wsKeyonlyMode);
}

function toggleKeyonlyMode() {
  if (playbackMode !== 'ws') return;
  wsKeyonlyMode = !wsKeyonlyMode;
  renderKeyonlyButton();
  if (wsPlayer && wsPlayer.ws && wsPlayer.ws.readyState === WebSocket.OPEN && wsPlayer.gotFrame) {
    try {
      wsPlayer.ws.send(JSON.stringify({ type: 'tracks', keyonly: wsKeyonlyMode }));
    } catch (_) {}
  }
  toast(wsKeyonlyMode ? t('player.keyonlyOn') : t('player.keyonlyOff'));
  updatePlayerHud();
}

function renderPlaybackModeButtons() {
  const btnWs = document.getElementById('btnModeWs');
  const btnHls = document.getElementById('btnModeHls');
  const btnMp4 = document.getElementById('btnModeMp4');
  if (btnWs) btnWs.classList.toggle('active', playbackMode === 'ws');
  if (btnHls) btnHls.classList.toggle('active', playbackMode === 'hls');
  if (btnMp4) btnMp4.classList.toggle('active', playbackMode === 'mp4');
  renderKeyonlyButton();
}

function stopWsMp4Playback() {
  if (!wsPlayer) return;
  const ctx = wsPlayer;
  wsPlayer = null;
  wsLiveEdgeSec = 0;
  ctx.closed = true;
  if (ctx.initTimer) clearTimeout(ctx.initTimer);
  if (ctx.retryTimer) clearTimeout(ctx.retryTimer);
  if (ctx.ws) {
    try {
      ctx.ws.onopen = null;
      ctx.ws.onmessage = null;
      ctx.ws.onerror = null;
      ctx.ws.onclose = null;
      ctx.ws.close();
    } catch (_) {}
  }
  if (ctx.objectUrl) {
    try { URL.revokeObjectURL(ctx.objectUrl); } catch (_) {}
  }
}

function startWsMp4Playback(video) {
  if (!window.MediaSource) {
    playbackMode = 'hls';
    renderPlaybackModeButtons();
    startLivePlayback();
    return;
  }
  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  const url = `${proto}//${location.host}/api/stream/ws-mp4?t=${Date.now()}`;
  const ctx = {
    closed: false,
    gotCodec: false,
    gotFrame: false,
    ws: null,
    ms: null,
    sb: null,
    objectUrl: null,
    queue: [],
    trimming: false,
    initTimer: null,
    retryTimer: null,
    appendsSinceTrim: 0
  };
  wsPlayer = ctx;
  wsLiveEdgeSec = 0;

  const fallbackToHls = () => {
    if (ctx.closed || wsPlayer !== ctx) return;
    stopWsMp4Playback();
    toast(t('player.fallbackHls'));
    playbackMode = 'hls';
    renderPlaybackModeButtons();
    startLivePlayback();
  };

  const retryOrFallback = () => {
    if (ctx.closed || wsPlayer !== ctx || !currentPlayingLive || playbackMode !== 'ws') return;
    wsRetryCount += 1;
    if (wsRetryCount <= 2) {
      stallRecovering = true;
      updatePlayerHud();
      const delay = wsRetryCount === 1 ? 1200 : 2500;
      ctx.retryTimer = setTimeout(() => {
        if (!ctx.closed && currentPlayingLive && playbackMode === 'ws') {
          startLivePlayback();
        }
      }, delay);
    } else {
      wsRetryCount = 0;
      fallbackToHls();
    }
  };

  ctx.initTimer = setTimeout(() => {
    if (!ctx.closed && !ctx.gotFrame) {
      retryOrFallback();
    }
  }, 6000);

  const trimOldBuffer = () => {
    if (!ctx.sb || ctx.sb.updating || video.currentTime <= 30) return false;
    try {
      ctx.trimming = true;
      ctx.sb.remove(0, Math.max(0.1, video.currentTime - 15));
      return true;
    } catch (_) {
      ctx.trimming = false;
      return false;
    }
  };

  const drainQueue = () => {
    if (ctx.closed || !ctx.sb || ctx.sb.updating || ctx.trimming) return;
    if (ctx.appendsSinceTrim >= 200) {
      ctx.appendsSinceTrim = 0;
      if (trimOldBuffer()) return;
    }
    if (ctx.queue.length === 0) return;
    const chunk = ctx.queue.shift();
    try {
      ctx.sb.appendBuffer(chunk);
      ctx.appendsSinceTrim += 1;
    } catch (e) {
      if (e && e.name === 'QuotaExceededError') {
        ctx.queue.unshift(chunk);
        trimOldBuffer();
      }
    }
  };

  const initSourceBuffer = (codecs) => {
    if (ctx.closed || !ctx.ms || ctx.ms.readyState !== 'open' || ctx.sb) return;
    const mime = `video/mp4;codecs="${codecs.join(',')}"`;
    if (!MediaSource.isTypeSupported(mime)) {
      fallbackToHls();
      return;
    }
    try {
      const sb = ctx.ms.addSourceBuffer(mime);
      sb.mode = 'segments';
      sb.addEventListener('updateend', () => {
        ctx.trimming = false;
        if (video.buffered && video.buffered.length > 0) {
          const bStart = video.buffered.start(0);
          if (video.currentTime === 0 && bStart > 0.1) {
            video.currentTime = bStart;
          }
        }
        drainQueue();
      });
      ctx.sb = sb;
      drainQueue();
      if (ctx.ws && ctx.ws.readyState === WebSocket.OPEN) {
        ctx.ws.send(JSON.stringify({ type: 'play', seek_time: 'live' }));
      }
      video.play().catch(() => {});
    } catch (_) {
      fallbackToHls();
    }
  };

  let ws;
  try {
    ws = new WebSocket(url);
    ws.binaryType = 'arraybuffer';
    ctx.ws = ws;
  } catch (_) {
    fallbackToHls();
    return;
  }

  ws.onopen = () => {
    if (ctx.closed) return;
    try {
      ws.send(JSON.stringify({ type: 'request_codec_data', supported_codecs: ['H264', 'AAC'] }));
    } catch (_) {}
  };

  ws.onmessage = (ev) => {
    if (ctx.closed || wsPlayer !== ctx) return;
    if (typeof ev.data === 'string') {
      let msg;
      try { msg = JSON.parse(ev.data); } catch (_) { return; }
      if (msg.type === 'codec_data' && msg.data && Array.isArray(msg.data.codecs) && !ctx.gotCodec) {
        ctx.gotCodec = true;
        wsKeyonlySupported = msg.data.keyonly_supported !== false;
        const ms = new MediaSource();
        ctx.ms = ms;
        ctx.objectUrl = URL.createObjectURL(ms);
        video.src = ctx.objectUrl;
        ms.addEventListener('sourceopen', () => {
          initSourceBuffer(msg.data.codecs);
        }, { once: true });
      } else if (msg.type === 'on_time' && msg.data) {
        if (typeof msg.data.end === 'number') wsLiveEdgeSec = msg.data.end * 0.001;
        const bufAhead = getVideoBufferAhead(video);
        if (!wsKeyonlyMode && video.currentTime > 0 && !video.paused) {
          const targetBuf = weakNetworkMode ? 4.0 : 2.2;
          const behind = wsLiveEdgeSec - video.currentTime;
          const catchThreshold = weakNetworkMode ? 9 : 6;
          if (bufAhead < targetBuf * 0.45 && video.readyState >= 3) {
            if (Math.abs(video.playbackRate - 0.9) > 0.01) video.playbackRate = 0.9;
          } else if (video.playbackRate < 1.0 && bufAhead >= targetBuf * 0.85) {
            video.playbackRate = 1.0;
          } else if (behind > catchThreshold && bufAhead > targetBuf) {
            if (video.playbackRate < 1.05) video.playbackRate = 1.06;
          } else if (video.playbackRate > 1.0 && behind < 3.5) {
            video.playbackRate = 1.0;
          }
        } else if (wsKeyonlyMode && video.playbackRate !== 1.0) {
          video.playbackRate = 1.0;
        }
      } else if (msg.type === 'on_stop') {
        retryOrFallback();
      }
      return;
    }
    const buf = new Uint8Array(ev.data);
    if (!buf.byteLength) return;
    recordStreamBytes(buf.byteLength);
    if (!ctx.gotFrame) {
      ctx.gotFrame = true;
      wsRetryCount = 0;
      stallRecovering = false;
      if (ctx.initTimer) { clearTimeout(ctx.initTimer); ctx.initTimer = null; }
      if (wsKeyonlyMode && wsKeyonlySupported && ctx.ws && ctx.ws.readyState === WebSocket.OPEN) {
        try {
          ctx.ws.send(JSON.stringify({ type: 'tracks', keyonly: true }));
        } catch (_) {}
      }
      video.play().catch(() => {});
    }
    ctx.queue.push(buf);
    if (ctx.queue.length > 420) {
      retryOrFallback();
      return;
    }
    drainQueue();
  };

  ws.onerror = () => {
    if (!ctx.closed && !ctx.gotFrame) retryOrFallback();
  };

  ws.onclose = () => {
    if (!ctx.closed) retryOrFallback();
  };
}

function checkPlaybackStall() {
  if (!currentPlayingLive || currentPlayingLocal) return;
  const video = document.getElementById('videoPlayer');
  if (!video || video.paused || !lastProgressAt) return;
  const idleMs = Date.now() - lastProgressAt;
  if (idleMs >= 16000) {
    lastProgressAt = Date.now();
    stallRecovering = true;
    updatePlayerHud();
    refreshStatus(false).finally(() => {
      if (lastPicarto && (lastPicarto.online || lastPicarto.streaming)) {
        startLivePlayback();
      }
    });
  } else if (idleMs >= 9000 && !stallRecovering) {
    stallRecovering = true;
    updatePlayerHud();
    if (hls) {
      hls.startLoad();
    } else if (wsPlayer && video.buffered && video.buffered.length > 0) {
      const end = video.buffered.end(video.buffered.length - 1);
      if (end > video.currentTime + 0.4) video.currentTime = Math.max(0, end - 0.3);
    }
  } else if (idleMs >= 5000 && video.buffered && video.buffered.length > 1) {
    for (let i = 0; i < video.buffered.length; i++) {
      if (video.buffered.start(i) > video.currentTime + 0.05 && video.buffered.start(i) - video.currentTime < 8) {
        video.currentTime = video.buffered.start(i);
        break;
      }
    }
  }
}

function startLivePlayback() {
  currentPlayingLocal = null;
  document.getElementById('localPlayBanner').classList.remove('show');
  const video = document.getElementById('videoPlayer');
  stopLivePlayback();
  currentPlayingLive = true;
  lastProgressAt = Date.now();
  lastVideoTime = -1;
  streamRateSamples = [];
  currentStreamKbps = 0;
  stallRecovering = false;
  fatalNetRetries = 0;
  video.playbackRate = 1.0;
  renderPlaybackModeButtons();
  syncPlayerControls();

  if (playbackMode === 'ws') {
    startWsMp4Playback(video);
    return;
  }

  if (playbackMode === 'mp4') {
    video.src = '/api/stream/mp4?t=' + Date.now();
    video.play().catch(() => {});
    return;
  }

  const m3u8Url = '/api/stream/live.m3u8?t=' + Date.now();
  if (window.Hls && Hls.isSupported()) {
    const retryCfg = weakNetworkMode
      ? {
          default: {
            maxTimeToFirstByteMs: 12000,
            maxLoadTimeMs: 16000,
            timeoutRetry: { maxNumRetry: 5, retryDelayMs: 300, maxRetryDelayMs: 3000 },
            errorRetry: { maxNumRetry: 5, retryDelayMs: 300, maxRetryDelayMs: 3000 }
          }
        }
      : {
          default: {
            maxTimeToFirstByteMs: 9000,
            maxLoadTimeMs: 12000,
            timeoutRetry: { maxNumRetry: 4, retryDelayMs: 250, maxRetryDelayMs: 2000 },
            errorRetry: { maxNumRetry: 4, retryDelayMs: 250, maxRetryDelayMs: 2000 }
          }
        };

    // Tuned for Picarto MistServer's 14s live HLS window (7 segments x 2.0s)
    hls = new Hls({
      lowLatencyMode: false,
      liveSyncDurationCount: weakNetworkMode ? 4 : 3,
      liveMaxLatencyDurationCount: weakNetworkMode ? 7 : 6,
      maxLiveSyncPlaybackRate: weakNetworkMode ? 1.08 : 1.15,
      maxBufferLength: weakNetworkMode ? 18 : 12,
      maxMaxBufferLength: 36,
      backBufferLength: 20,
      maxBufferHole: weakNetworkMode ? 1.2 : 0.8,
      highBufferWatchdogPeriod: 2,
      nudgeOffset: 0.2,
      nudgeMaxRetry: 8,
      maxFragLookUpTolerance: 0.25,
      capLevelToPlayerSize: true,
      abrEwmaDefaultEstimate: 3500000,
      startFragPrefetch: true,
      enableWorker: true,
      manifestLoadPolicy: retryCfg,
      playlistLoadPolicy: retryCfg,
      fragLoadPolicy: retryCfg
    });
    hls.loadSource(m3u8Url);
    hls.attachMedia(video);
    hls.on(Hls.Events.FRAG_LOADED, (_, data) => {
      if (data && data.frag && data.frag.stats && data.frag.stats.loaded) {
        recordStreamBytes(data.frag.stats.loaded);
      }
    });
    hls.on(Hls.Events.MANIFEST_PARSED, () => { video.play().catch(() => {}); });
    hls.on(Hls.Events.ERROR, (ev, data) => {
      if (!data.fatal) return;
      if (data.type === Hls.ErrorTypes.NETWORK_ERROR) {
        fatalNetRetries += 1;
        stallRecovering = true;
        updatePlayerHud();
        if (fatalNetRetries <= 4) {
          const delay = Math.min(6000, 1000 * Math.pow(2, fatalNetRetries - 1));
          setTimeout(() => { if (hls) hls.startLoad(); }, delay);
        } else if (lastPicarto && lastPicarto.mp4_url && playbackMode === 'hls') {
          toast(t('player.fallbackMp4'));
          playbackMode = 'mp4';
          document.getElementById('btnModeHls').classList.remove('active');
          document.getElementById('btnModeMp4').classList.add('active');
          startLivePlayback();
        } else {
          fatalNetRetries = 0;
          refreshStatus(false).finally(() => startLivePlayback());
        }
      } else if (data.type === Hls.ErrorTypes.MEDIA_ERROR) {
        const now = Date.now();
        if (now - fatalMediaRecoverAt > 2500) {
          fatalMediaRecoverAt = now;
          hls.recoverMediaError();
        } else {
          hls.swapAudioCodec();
          hls.recoverMediaError();
        }
      }
    });
  } else if (video.canPlayType('application/vnd.apple.mpegurl')) {
    video.src = m3u8Url;
    video.play().catch(() => {});
  } else {
    video.src = '/api/stream/mp4?t=' + Date.now();
    video.play().catch(() => {});
  }
}

function stopLivePlayback() {
  currentPlayingLive = false;
  stopWsMp4Playback();
  if (hls) {
    hls.destroy();
    hls = null;
  }
  const video = document.getElementById('videoPlayer');
  video.playbackRate = 1.0;
  video.removeAttribute('src');
  video.load();
  syncPlayerControls();
}

function reloadPlayer() {
  currentPlayingLocal = null;
  document.getElementById('localPlayBanner').classList.remove('show');
  if (lastPicarto && (lastPicarto.online || lastPicarto.streaming)) {
    startLivePlayback();
    toast(t('toast.reloaded'));
  } else {
    refreshStatus(true);
  }
}

function backToLive() {
  currentPlayingLocal = null;
  document.getElementById('localPlayBanner').classList.remove('show');
  stopLivePlayback();
  if (lastPicarto) renderPicarto(lastPicarto, true);
  toast(t('toast.backToLive'));
}

function switchPlaybackMode(mode) {
  playbackMode = (mode === 'ws' || mode === 'mp4') ? mode : 'hls';
  wsRetryCount = 0;
  renderPlaybackModeButtons();
  toast(t('toast.modeSwitched', { mode: playbackMode.toUpperCase() }));
  if (!currentPlayingLocal && lastPicarto && (lastPicarto.online || lastPicarto.streaming)) {
    startLivePlayback();
  }
}

async function onEdgeNodeChange(edge) {
  preferredEdge = edge || 'auto';
  await fetch('/api/settings', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ preferred_edge: preferredEdge })
  }).catch(() => {});
  toast(t('edge.switched', { edge: preferredEdge === 'auto' ? t('edge.auto') : preferredEdge }));
  await refreshStatus(false);
  if (currentPlayingLive && !currentPlayingLocal && lastPicarto && (lastPicarto.online || lastPicarto.streaming)) {
    startLivePlayback();
  }
}

async function probeEdgeNodes() {
  const btn = document.getElementById('btnProbeEdges');
  const out = document.getElementById('edgeProbeResult');
  if (btn) btn.disabled = true;
  if (out) out.textContent = t('edge.probing');
  try {
    const res = await fetch('/api/picarto/edge/probe', { method: 'POST' });
    const data = await res.json().catch(() => ({}));
    if (res.ok && Array.isArray(data.results)) {
      const okList = data.results.filter(r => r.ok && r.latency_ms != null);
      if (okList.length > 0) {
        const summary = okList.slice(0, 3).map(r => {
          const sp = r.speed_kbps != null ? ` ${r.speed_kbps}KB/s` : '';
          return `${r.edge.replace('edge1-', '')} ${r.latency_ms}ms${sp}`;
        }).join(' · ');
        if (out) out.textContent = t('edge.probeDone', { summary });
        if (currentPlayingLive && !currentPlayingLocal) {
          startLivePlayback();
        }
      } else {
        if (out) out.textContent = t('edge.probeFail');
      }
    } else {
      if (out) out.textContent = t('edge.probeFail');
    }
  } catch (_) {
    if (out) out.textContent = t('edge.probeFail');
  } finally {
    if (btn) btn.disabled = false;
  }
}

function playLocalRecording(fileName) {
  switchView('live');
  stopLivePlayback();
  currentPlayingLocal = fileName;
  document.getElementById('playerOverlay').classList.add('hidden');
  document.getElementById('localPlayName').textContent = fileName;
  document.getElementById('localPlayBanner').classList.add('show');
  const video = document.getElementById('videoPlayer');
  video.src = `/api/recordings/file/${encodeURIComponent(fileName)}`;
  video.play().catch(() => {});
  syncPlayerControls();
  toast(t('toast.playingLocal', { file: fileName }));
}

async function refreshStatus(showNotice) {
  const ch = document.getElementById('channelInput').value.trim();
  const res = await fetch('/api/picarto/status?channel=' + encodeURIComponent(ch));
  if (res.ok) {
    const p = await res.json();
    renderPicarto(p, true);
    if (showNotice) toast(p.online ? t('toast.channelLive', { channel: p.channel }) : t('toast.channelOffline', { channel: p.channel }));
  }
}

async function switchChannel() {
  const ch = document.getElementById('channelInput').value.trim();
  if (!ch) return;
  currentPlayingLocal = null;
  document.getElementById('localPlayBanner').classList.remove('show');
  stopLivePlayback();
  const res = await fetch('/api/picarto/channel', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ channel: ch })
  });
  const data = await res.json().catch(() => ({}));
  if (res.ok) {
    renderPicarto(data, true);
    toast(t('toast.channelSwitched', { channel: data.channel }));
  } else {
    toast(data.error || t('toast.switchFailed'));
  }
}

function renderRecorder(r) {
  lastRecorder = r;
  updateRailStatusDot();
  const badge = document.getElementById('recBadge');
  const badgeText = document.getElementById('recBadgeText');
  const btnStart = document.getElementById('btnStartRec');
  const btnStop = document.getElementById('btnStopRec');

  const statusTile = document.getElementById('teleStatusTile');
  const sizeTile = document.getElementById('teleSizeTile');
  const teleFile = document.getElementById('teleFile');
  const teleFileSub = document.getElementById('teleFileSub');
  const teleSize = document.getElementById('teleSize');
  const teleSizeSub = document.getElementById('teleSizeSub');
  const teleSpeed = document.getElementById('teleSpeed');
  const teleDuration = document.getElementById('teleDuration');
  const errLine = document.getElementById('recErrorLine');
  const compactDot = document.getElementById('teleCompactDot');
  const compactStatus = document.getElementById('teleCompactStatus');
  const compactSize = document.getElementById('teleCompactSize');

  const bps = Number(r.bytes_per_sec || 0);
  const mbps = ((bps * 8) / 1_000_000).toFixed(2);

  if (r.is_recording) {
    badge.style.display = 'inline-flex';
    badgeText.textContent = `REC ${fmtTime(r.elapsed_secs)} · ${fmtBytes(r.bytes_written)}`;
    btnStart.style.display = 'none';
    btnStop.style.display = 'inline-flex';

    statusTile.classList.add('is-recording');
    sizeTile.classList.add('is-recording');
    teleFile.textContent = r.output_file || t('tele.idle');
    teleFileSub.textContent = t('tele.recordingSub');
    teleSize.textContent = fmtBytes(r.bytes_written);
    teleSizeSub.textContent = t('tele.sizeLiveSub');
    teleSpeed.textContent = `${fmtBytes(bps)}/s`;
    teleDuration.textContent = `${fmtTime(r.elapsed_secs)} · ${mbps} Mbps`;
    if (compactDot) compactDot.className = 'dot red';
    if (compactStatus) compactStatus.textContent = `REC ${fmtTime(r.elapsed_secs)}`;
    if (compactSize) compactSize.textContent = fmtBytes(r.bytes_written);
  } else {
    badge.style.display = 'none';
    btnStart.style.display = 'inline-flex';
    btnStop.style.display = 'none';

    statusTile.classList.remove('is-recording');
    sizeTile.classList.remove('is-recording');
    if (r.output_file) {
      teleFile.textContent = r.output_file;
      teleFileSub.textContent = t('tele.lastRecordedSub');
    } else {
      teleFile.textContent = t('tele.idle');
      teleFileSub.textContent = t('tele.idleSub');
    }
    teleSize.textContent = fmtBytes(r.bytes_written);
    teleSizeSub.textContent = t('tele.sizeIdleSub');
    teleSpeed.textContent = '0 B/s';
    teleDuration.textContent = `${fmtTime(r.elapsed_secs)} · 0.00 Mbps`;
    if (compactDot) compactDot.className = 'dot';
    if (compactStatus) compactStatus.textContent = r.output_file || t('tele.idle');
    if (compactSize) compactSize.textContent = fmtBytes(r.bytes_written);
  }
  updateTelemetryCompactState();

  if (r.last_error) {
    errLine.classList.add('show');
    errLine.textContent = t('rec.lastError', { err: r.last_error });
  } else {
    errLine.classList.remove('show');
  }
}

function dismissCompression() {
  document.getElementById('compressBox').classList.remove('show');
}

function updateCompressBoxVisibility() {
  const box = document.getElementById('compressBox');
  const hasActive = !!lastCompression;
  const hasQueue = Array.isArray(lastCompressionQueue) && lastCompressionQueue.length > 0;
  box.classList.toggle('show', hasActive || hasQueue);
}

function renderCompression(c) {
  lastCompression = c;
  const box = document.getElementById('compressBox');
  if (!c) {
    updateCompressBoxVisibility();
    return;
  }
  box.classList.add('show');
  box.classList.toggle('is-done', c.status === 'done');
  box.classList.toggle('is-error', c.status === 'error');
  box.classList.toggle('is-cancelled', c.status === 'cancelled');

  document.getElementById('compHwTag').textContent = c.is_hardware ? t('comp.hwTag') : t('comp.cpuTag');
  document.getElementById('compTitle').textContent = `${c.encoder_label} — ${c.input_file} → ${c.output_file}`;
  document.getElementById('compMetrics').textContent = `${c.progress_pct.toFixed(1)}% · ${c.fps.toFixed(1)} fps · ${c.speed} · ${fmtBytes(c.output_bytes)}`;

  const bar = document.getElementById('compBar');
  bar.style.width = `${Math.min(100, c.progress_pct)}%`;
  const dismissBtn = document.getElementById('btnDismissComp');
  const cancelBtn = document.getElementById('btnCancelComp');
  if (c.status === 'done') {
    bar.className = 'comp-bar-fill done';
    cancelBtn.style.display = 'none';
    dismissBtn.style.display = 'inline-flex';
    const pct = c.input_bytes > 0 ? ((c.output_bytes / c.input_bytes) * 100).toFixed(1) : '100.0';
    document.getElementById('compMsg').textContent = t('comp.doneRatio', {
      out: fmtBytes(c.output_bytes),
      in: fmtBytes(c.input_bytes),
      pct
    });
    refreshRecordings();
  } else if (c.status === 'cancelled') {
    bar.className = 'comp-bar-fill error';
    cancelBtn.style.display = 'none';
    dismissBtn.style.display = 'inline-flex';
    document.getElementById('compMsg').textContent = t('comp.cancelled');
  } else if (c.status === 'error') {
    bar.className = 'comp-bar-fill error';
    cancelBtn.style.display = 'none';
    dismissBtn.style.display = 'inline-flex';
    document.getElementById('compMsg').textContent = c.message;
  } else {
    bar.className = 'comp-bar-fill';
    cancelBtn.style.display = 'inline-flex';
    dismissBtn.style.display = 'none';
    document.getElementById('compMsg').textContent = t('comp.runningInfo', {
      out: fmtBytes(c.output_bytes),
      in: fmtBytes(c.input_bytes)
    });
  }
}

function renderCompressionQueue(queue) {
  lastCompressionQueue = Array.isArray(queue) ? queue : [];
  const bar = document.getElementById('compQueueBar');
  if (!lastCompressionQueue.length) {
    bar.classList.remove('show');
    bar.innerHTML = '';
    updateCompressBoxVisibility();
    return;
  }
  bar.classList.add('show');
  updateCompressBoxVisibility();
  const chips = lastCompressionQueue.map(j => `
    <span class="comp-queue-chip" title="${esc(j.file_name)}">
      <span class="comp-queue-name">${esc(j.file_name)}</span>
      <button type="button" class="comp-queue-rm" onclick="cancelCompression('${esc(j.job_id)}')" title="${esc(t('comp.cancel'))}"><i data-lucide="x" class="lucide-sm"></i></button>
    </span>
  `).join('');
  bar.innerHTML = `<span class="comp-queue-label">${esc(t('comp.queuedLabel', { count: lastCompressionQueue.length }))}</span>${chips}<button type="button" class="btn btn-ghost btn-sm btn-pill" onclick="clearCompressionQueue()">${esc(t('comp.clearQueue'))}</button>`;
  refreshIcons();
}

async function cancelCompression(jobId) {
  const res = await fetch('/api/compress/cancel', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ job_id: jobId || null })
  });
  if (res.ok) toast(t('comp.cancelSent'));
}

async function clearCompressionQueue() {
  const res = await fetch('/api/compress/clear-queue', { method: 'POST' });
  const data = await res.json().catch(() => ({}));
  if (res.ok) toast(t('comp.queueCleared', { count: data.cleared || 0 }));
}

/* Auto-Update Controller (fixed official repo) */
function localizeUpdateError(raw) {
  const s = String(raw || '');
  const lower = s.toLowerCase();
  if (s.includes('UPDATE_RATE_LIMIT') || s.includes('HTTP_403') || s.includes('HTTP_429')) {
    return t('update.errRateLimit');
  }
  if (
    lower.includes('error sending request') ||
    lower.includes('timed out') ||
    lower.includes('connection') ||
    lower.includes('dns')
  ) {
    return t('update.errNetwork');
  }
  if (s.includes('UPDATE_NO_ASSET')) return t('update.errNoAsset');
  if (s.includes('UPDATE_SHA256_MISMATCH')) return t('update.errSha256');
  if (s.includes('UPDATE_INVALID_EXE') || s.includes('UPDATE_INVALID_ZIP')) return t('update.errInvalidPkg');
  if (s.includes('RECORDING_ACTIVE')) return t('update.errRecording');
  if (s.includes('COMPRESSING_ACTIVE')) return t('update.errCompressing');
  return s;
}

function renderUpdateState(u) {
  lastUpdateState = u || null;
  if (!u) return;

  const verPill = document.getElementById('updateVersionPill');
  const stPill = document.getElementById('updateStatusPill');
  const railDot = document.getElementById('railUpdateDot');
  const banner = document.getElementById('updateBanner');
  const bTag = document.getElementById('updateBannerTag');
  const bTitle = document.getElementById('updateBannerTitle');
  const bMsg = document.getElementById('updateBannerMsg');
  const bDl = document.getElementById('btnBannerDownload');
  const bApply = document.getElementById('btnBannerApply');
  const bCancel = document.getElementById('btnBannerCancel');
  const bProg = document.getElementById('updateBannerProgress');
  const bBar = document.getElementById('updateBannerBar');
  const cProg = document.getElementById('updateCardProgress');
  const cBar = document.getElementById('updateCardBar');
  const cAction = document.getElementById('btnActionUpdate');
  const cActionText = document.getElementById('btnActionUpdateText');
  const cCancel = document.getElementById('btnCancelUpdateCard');
  const cCheck = document.getElementById('btnCheckUpdate');
  const relLink = document.getElementById('updateReleaseLink');
  const detail = document.getElementById('updateDetailBox');

  verPill.textContent = 'v' + (u.current_version || '1.1.1');
  const st = u.status || 'idle';
  const hasAlert = st === 'available' || st === 'downloading' || st === 'ready_to_apply';
  railDot.className = hasAlert ? 'rail-dot update' : 'rail-dot';

  const statusMap = {
    idle: ['pill pill-xs', 'update.statusIdle'],
    checking: ['pill pill-xs is-hw', 'update.statusChecking'],
    up_to_date: ['pill pill-xs is-live', 'update.statusUpToDate'],
    available: ['pill pill-xs is-hw', 'update.statusAvailable'],
    downloading: ['pill pill-xs is-hw', 'update.statusDownloading'],
    ready_to_apply: ['pill pill-xs is-live', 'update.statusReady'],
    applying: ['pill pill-xs is-live', 'update.statusApplying'],
    error: ['pill pill-xs is-rec', 'update.statusError']
  };
  const [pillCls, pillKey] = statusMap[st] || statusMap.idle;
  stPill.className = pillCls;
  stPill.textContent = t(pillKey) + (st === 'downloading' && u.total_bytes > 0 ? ` ${Math.round(u.progress_pct || 0)}%` : '');

  cCheck.disabled = st === 'checking' || st === 'downloading' || st === 'applying';
  cCancel.style.display = st === 'downloading' ? 'inline-flex' : 'none';
  if (u.release_page && hasAlert) {
    relLink.href = u.release_page;
    relLink.style.display = 'inline-flex';
  } else {
    relLink.style.display = 'none';
  }

  if (st === 'available' && u.download_url) {
    cAction.style.display = 'inline-flex';
    cAction.className = 'btn btn-primary btn-sm btn-pill';
    cActionText.textContent = t('update.download');
  } else if (st === 'ready_to_apply') {
    cAction.style.display = 'inline-flex';
    cAction.className = 'btn btn-success btn-sm btn-pill';
    cActionText.textContent = t('update.apply');
  } else {
    cAction.style.display = 'none';
  }

  const pct = Math.max(0, Math.min(100, Number(u.progress_pct || 0)));
  const showProg = st === 'downloading';
  bProg.classList.toggle('show', showProg);
  cProg.classList.toggle('show', showProg);
  bBar.style.width = `${pct}%`;
  cBar.style.width = `${pct}%`;
  bBar.className = 'comp-bar-fill';
  cBar.className = 'comp-bar-fill';

  // Keep card minimal: hide detail box when idle or up_to_date
  const noteLines = [];
  if (st === 'error' && u.message) {
    noteLines.push(localizeUpdateError(u.message));
  } else if (st === 'downloading') {
    noteLines.push(`${fmtBytes(u.downloaded_bytes)} / ${u.total_bytes > 0 ? fmtBytes(u.total_bytes) : '--'} (${pct.toFixed(0)}%)`);
  } else if (st === 'available' || st === 'ready_to_apply') {
    if (u.latest_version) noteLines.push(`v${u.latest_version}`);
    if (u.release_notes && u.release_notes.trim()) noteLines.push(u.release_notes.trim());
  }
  if (noteLines.length > 0) {
    detail.textContent = noteLines.join('\n');
    detail.classList.add('show');
  } else {
    detail.classList.remove('show');
  }

  const showBanner = hasAlert && !updateBannerDismissed;
  banner.classList.toggle('show', showBanner);
  banner.classList.toggle('is-ready', st === 'ready_to_apply');
  if (showBanner) {
    bTag.textContent = `v${u.current_version} -> v${u.latest_version || ''}`;
    bTitle.textContent = st === 'ready_to_apply' ? t('update.readyTitle') : t('update.availableTitle');
    bMsg.textContent = st === 'downloading'
      ? `${fmtBytes(u.downloaded_bytes)} / ${u.total_bytes > 0 ? fmtBytes(u.total_bytes) : '--'} (${pct.toFixed(0)}%)`
      : (u.release_notes || '').split('\n')[0];
    bDl.style.display = (st === 'available' && u.download_url) ? 'inline-flex' : 'none';
    bApply.style.display = st === 'ready_to_apply' ? 'inline-flex' : 'none';
    bCancel.style.display = st === 'downloading' ? 'inline-flex' : 'none';
  }
}

function dismissUpdateBanner() {
  updateBannerDismissed = true;
  document.getElementById('updateBanner').classList.remove('show');
}

async function checkForUpdates() {
  updateBannerDismissed = false;
  try {
    const res = await fetch('/api/update/check', { method: 'POST' });
    const data = await res.json().catch(() => ({}));
    if (res.ok) {
      renderUpdateState(data);
      if (data.status === 'available') toast(t('update.toastAvailable', { ver: data.latest_version || '' }));
      else if (data.status === 'up_to_date') toast(t('update.toastUpToDate', { ver: data.current_version || '' }));
      else if (data.status === 'error') toast(localizeUpdateError(data.message));
    } else {
      toast(localizeUpdateError(data.error));
    }
  } catch (e) {
    toast(String(e));
  }
}

function handleUpdatePrimaryAction() {
  if (!lastUpdateState) return;
  if (lastUpdateState.status === 'ready_to_apply') applyUpdate();
  else if (lastUpdateState.status === 'available') downloadUpdate();
}

async function downloadUpdate() {
  updateBannerDismissed = false;
  try {
    const res = await fetch('/api/update/download', { method: 'POST' });
    const data = await res.json().catch(() => ({}));
    if (res.ok) {
      renderUpdateState(data);
      if (data.status === 'ready_to_apply') toast(t('update.toastReady'));
      else if (data.message === 'UPDATE_CANCELLED') toast(t('update.toastCancelled'));
    } else {
      toast(localizeUpdateError(data.error));
    }
  } catch (e) {
    toast(String(e));
  }
}

async function cancelUpdate() {
  await fetch('/api/update/cancel', { method: 'POST' }).catch(() => {});
  toast(t('update.toastCancelled'));
}

async function applyUpdate() {
  try {
    const res = await fetch('/api/update/apply', { method: 'POST' });
    const data = await res.json().catch(() => ({}));
    if (res.ok && data.ok) {
      toast(t('update.toastApplying'));
    } else {
      toast(localizeUpdateError(data.error));
    }
  } catch (e) {
    toast(String(e));
  }
}

async function saveSettings() {
  const payload = {
    auto_record_on_live: !!document.getElementById('chkAutoRecordSettings')?.checked,
    close_action: document.getElementById('closeActionSelect')?.value || 'ask',
    notify_on_live: document.getElementById('chkNotifyOnLive').checked,
    always_on_top: alwaysOnTopState,
    auto_save_chat: document.getElementById('chkAutoSaveChatSettings').checked,
    host_msg_sound: hostMsgSoundEnabled,
    weak_network_mode: weakNetworkMode,
    auto_check_update: document.getElementById('chkAutoCheckUpdate').checked,
    copy_snapshot_to_clipboard: copySnapToClipboard,
    auto_translate_host: autoTranslateHost,
    preferred_edge: preferredEdge,
    bookmarks: channelBookmarks,
    compression: {
      backend: selectedBackend,
      codec: selectedCodec,
      quality_profile: selectedQuality,
      auto_compress: document.getElementById('chkAutoCompress').checked,
      delete_raw_after_compress: document.getElementById('chkDeleteRaw').checked
    }
  };
  await fetch('/api/settings', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  toast(t('toast.settingsSaved'));
}

/* Lossless HD Snapshot & Gallery */
async function takeSnapshot() {
  const video = document.getElementById('videoPlayer');
  if (!video || video.readyState < 2 || !video.videoWidth || !video.videoHeight) {
    toast(t('toast.snapNoFrame'));
    return;
  }
  const flash = document.getElementById('shutterFlash');
  flash.classList.remove('fire');
  void flash.offsetWidth;
  flash.classList.add('fire');

  const canvas = document.createElement('canvas');
  canvas.width = video.videoWidth;
  canvas.height = video.videoHeight;
  const ctx = canvas.getContext('2d');
  ctx.drawImage(video, 0, 0, canvas.width, canvas.height);

  canvas.toBlob(async (blob) => {
    if (!blob) {
      toast(t('toast.snapFailed'));
      return;
    }
    const ch = (lastPicarto && lastPicarto.channel) || document.getElementById('channelInput').value.trim() || 'stream';
    try {
      const res = await fetch('/api/snapshots?channel=' + encodeURIComponent(ch), {
        method: 'POST',
        headers: { 'Content-Type': 'image/png' },
        body: blob
      });
      const data = await res.json().catch(() => ({}));
      if (res.ok && data.ok) {
        let copied = false;
        if (copySnapToClipboard && navigator.clipboard && window.ClipboardItem) {
          try {
            await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
            copied = true;
          } catch (_) {}
        }
        toast(t(copied ? 'toast.snapSavedCopied' : 'toast.snapSaved', {
          file: data.file_name,
          res: `${data.width}x${data.height}`,
          size: fmtBytes(data.size_bytes)
        }));
        refreshSnapshots();
      } else {
        toast(data.error || t('toast.snapFailed'));
      }
    } catch (e) {
      toast(t('toast.snapFailed') + (e && e.message ? `: ${e.message}` : ''));
    }
  }, 'image/png');
}

function switchVaultTab(tab) {
  vaultTab = (tab === 'snapshots' || tab === 'chatlogs') ? tab : 'recordings';
  document.getElementById('vaultTabRec').classList.toggle('active', vaultTab === 'recordings');
  document.getElementById('vaultTabSnap').classList.toggle('active', vaultTab === 'snapshots');
  document.getElementById('vaultTabChat').classList.toggle('active', vaultTab === 'chatlogs');
  document.getElementById('vaultPaneRec').style.display = vaultTab === 'recordings' ? 'block' : 'none';
  document.getElementById('vaultPaneSnaps').style.display = vaultTab === 'snapshots' ? 'block' : 'none';
  document.getElementById('vaultPaneChat').style.display = vaultTab === 'chatlogs' ? 'block' : 'none';
  document.getElementById('recDirPath').textContent =
    vaultTab === 'snapshots' ? lastSnapshotsDir
    : (vaultTab === 'chatlogs' ? lastChatLogsDir : lastRecordingsDir);
  updateVaultSummary();
}

function openActiveVaultDir() {
  if (vaultTab === 'snapshots') openSnapshotsDir();
  else if (vaultTab === 'chatlogs') openChatLogsDir();
  else openRecordingsDir();
}

function refreshActiveVault() {
  if (vaultTab === 'snapshots') refreshSnapshots();
  else if (vaultTab === 'chatlogs') refreshChatLogs();
  else refreshRecordings();
}

function updateVaultSummary() {
  const badge = document.getElementById('recTotalBadge');
  if (vaultTab === 'snapshots') {
    const total = lastSnapshots.reduce((a, x) => a + (x.size_bytes || 0), 0);
    badge.textContent = lastSnapshots.length > 0
      ? t('snap.totalBadge', { count: lastSnapshots.length, size: fmtBytes(total) })
      : t('snap.empty');
  } else if (vaultTab === 'chatlogs') {
    const total = lastChatLogs.reduce((a, x) => a + (x.size_bytes || 0), 0);
    badge.textContent = lastChatLogs.length > 0
      ? t('chatlog.totalBadge', { count: lastChatLogs.length, size: fmtBytes(total) })
      : t('chatlog.empty');
  } else {
    const total = lastRecordings.reduce((a, x) => a + (x.size_bytes || 0), 0);
    badge.textContent = lastRecordings.length > 0
      ? t('rec.totalBadge', { count: lastRecordings.length, size: fmtBytes(total) })
      : t('rec.empty');
  }
}

/* Chat Logs Export & Vault */
async function exportChatLog(format = 'txt') {
  try {
    const res = await fetch('/api/chat/export', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ format })
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok && data.ok) {
      toast(t('toast.chatLogSaved', { file: data.file_name, count: data.count }));
      refreshChatLogs();
    } else if (String(data.error || '').includes('CHAT_HISTORY_EMPTY')) {
      toast(t('toast.chatLogEmpty'));
    } else {
      toast(data.error || t('toast.chatLogFailed'));
    }
  } catch (e) {
    toast(t('toast.chatLogFailed'));
  }
}

async function openChatLogsDir() {
  const res = await fetch('/api/chat/logs/open-dir', { method: 'POST' });
  if (!res.ok) toast(t('toast.openChatLogsFailed'));
}

async function refreshChatLogs() {
  const res = await fetch('/api/chat/logs');
  if (res.ok) renderChatLogs(await res.json());
}

async function deleteChatLog(fileName) {
  if (!confirm(t('chatlog.confirmDelete', { file: fileName }))) return;
  const res = await fetch(`/api/chat/logs/file/${encodeURIComponent(fileName)}`, { method: 'DELETE' });
  if (res.ok) {
    toast(t('toast.chatLogDeleted', { file: fileName }));
    refreshChatLogs();
  }
}

async function previewChatLog(fileName) {
  const url = `/api/chat/logs/file/${encodeURIComponent(fileName)}`;
  const res = await fetch(url);
  if (!res.ok) {
    toast(t('toast.chatLogFailed'));
    return;
  }
  const text = await res.text();
  document.getElementById('chatLogModalTitle').textContent = fileName;
  document.getElementById('chatLogPre').textContent = text;
  const dl = document.getElementById('chatLogModalDownload');
  dl.href = url;
  dl.setAttribute('download', fileName);
  document.getElementById('chatLogModal').classList.add('show');
}

function closeChatLogModal() {
  document.getElementById('chatLogModal').classList.remove('show');
}

function openCloseConfirmModal(info) {
  const modal = document.getElementById('closeConfirmModal');
  if (!modal) return;
  const warn = document.getElementById('closeActiveWarn');
  const btnTray = document.getElementById('btnCloseTray');
  const chkRem = document.getElementById('chkRememberClose');
  const isRec = !!(info && info.is_recording);
  const isComp = !!(info && info.is_compressing);
  if (warn) {
    if (isRec && isComp) {
      warn.textContent = t('close.activeWarnBoth');
      warn.style.display = 'block';
    } else if (isRec) {
      warn.textContent = t('close.activeWarnRec');
      warn.style.display = 'block';
    } else if (isComp) {
      warn.textContent = t('close.activeWarnComp');
      warn.style.display = 'block';
    } else {
      warn.style.display = 'none';
    }
  }
  if (btnTray) btnTray.style.display = (info && info.has_tray === false) ? 'none' : 'inline-flex';
  if (chkRem) chkRem.checked = false;
  modal.classList.add('show');
}

function closeConfirmModal() {
  const modal = document.getElementById('closeConfirmModal');
  if (modal) modal.classList.remove('show');
}

async function submitCloseDecision(action) {
  const remember = !!document.getElementById('chkRememberClose')?.checked;
  closeConfirmModal();
  if (remember) {
    const sel = document.getElementById('closeActionSelect');
    if (sel) sel.value = action;
  }
  await fetch('/api/app/close-decision', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ action, remember })
  }).catch(() => {});
}

async function switchToCliMode() {
  const isRec = !!(lastRecorder && lastRecorder.is_recording);
  const isComp = !!(lastCompression && lastCompression.status === 'running');
  if (isRec || isComp) {
    if (!confirm(t('cli.confirmActive'))) return;
  }
  toast(t('cli.switching'));
  await fetch('/api/app/switch-cli', { method: 'POST' }).catch(() => {});
}

async function copyChatLogPreview() {
  const text = document.getElementById('chatLogPre').textContent || '';
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    toast(t('chatlog.copied'));
  } catch (_) {}
}

function renderChatLogs(list) {
  lastChatLogs = list || [];
  updateVaultSummary();
  const tb = document.getElementById('chatLogsTableBody');
  if (!tb) return;
  const query = (document.getElementById('chatLogSearchInput')?.value || '').trim().toLowerCase();
  const filtered = query
    ? lastChatLogs.filter(item => (item.file_name || '').toLowerCase().includes(query))
    : lastChatLogs;
  if (!filtered.length) {
    tb.innerHTML = `<tr><td colspan="4" class="vault-empty"><div class="vault-empty-icon"><i data-lucide="file-text" class="lucide-lg"></i></div><div>${esc(lastChatLogs.length ? t('rec.emptyFiltered') : t('chatlog.empty'))}</div></td></tr>`;
    refreshIcons();
    return;
  }
  tb.innerHTML = filtered.map(item => `
    <tr>
      <td>
        <div class="file-cell">
          <span class="pill pill-xs ${item.format === 'json' ? 'is-amber' : 'is-hw'}">${esc((item.format || 'txt').toUpperCase())}</span>
          <span class="file-name" title="${esc(item.file_name)}">${esc(item.file_name)}</span>
        </div>
      </td>
      <td><span class="pill pill-xs mono">${fmtBytes(item.size_bytes)}</span></td>
      <td class="mono file-meta-time">${esc(item.modified)}</td>
      <td>
        <div class="row-actions">
          <button type="button" class="btn btn-primary btn-sm btn-pill" onclick="previewChatLog('${esc(item.file_name)}')"><i data-lucide="eye" class="lucide-sm"></i>${esc(t('chatlog.view'))}</button>
          <a class="btn btn-sm btn-pill" href="/api/chat/logs/file/${encodeURIComponent(item.file_name)}" download="${esc(item.file_name)}"><i data-lucide="download" class="lucide-sm"></i>${esc(t('rec.download'))}</a>
          <button type="button" class="btn btn-danger-ghost btn-sm btn-icon btn-pill" onclick="deleteChatLog('${esc(item.file_name)}')" title="${esc(t('rec.delete'))}"><i data-lucide="trash-2" class="lucide-sm"></i></button>
        </div>
      </td>
    </tr>
  `).join('');
  refreshIcons();
}

async function openSnapshotsDir() {
  const res = await fetch('/api/snapshots/open-dir', { method: 'POST' });
  if (!res.ok) toast(t('toast.openDirFailed'));
}

async function refreshSnapshots() {
  const res = await fetch('/api/snapshots');
  if (res.ok) renderSnapshots(await res.json());
}

async function deleteSnapshot(fileName) {
  if (!confirm(t('snap.confirmDelete', { file: fileName }))) return;
  const res = await fetch(`/api/snapshots/file/${encodeURIComponent(fileName)}`, { method: 'DELETE' });
  if (res.ok) {
    toast(t('toast.snapDeleted', { file: fileName }));
    refreshSnapshots();
  }
}

function openLightbox(fileName, sizeBytes) {
  const url = `/api/snapshots/file/${encodeURIComponent(fileName)}`;
  document.getElementById('lightboxImg').src = url;
  document.getElementById('lightboxInfo').textContent = `${fileName} · ${fmtBytes(sizeBytes)}`;
  const dl = document.getElementById('lightboxDownload');
  dl.href = url;
  dl.setAttribute('download', fileName);
  document.getElementById('snapLightbox').classList.add('show');
}

function closeLightbox() {
  document.getElementById('snapLightbox').classList.remove('show');
}

function renderSnapshots(list) {
  lastSnapshots = list || [];
  updateVaultSummary();
  const grid = document.getElementById('snapGrid');
  if (!lastSnapshots.length) {
    grid.innerHTML = `<div class="vault-empty" style="grid-column:1/-1;"><div class="vault-empty-icon"><i data-lucide="image" class="lucide-lg"></i></div><div>${esc(t('snap.empty'))}</div></div>`;
    refreshIcons();
    return;
  }
  grid.innerHTML = lastSnapshots.map(item => `
    <div class="snap-card">
      <div class="snap-thumb-wrap" onclick="openLightbox('${esc(item.file_name)}', ${item.size_bytes || 0})">
        <img class="snap-thumb" src="/api/snapshots/file/${encodeURIComponent(item.file_name)}" alt="${esc(item.file_name)}" loading="lazy">
      </div>
      <div class="snap-body">
        <div class="snap-name" title="${esc(item.file_name)}">${esc(item.file_name)}</div>
        <div class="snap-foot">
          <span class="snap-meta mono">${fmtBytes(item.size_bytes)}</span>
          <div class="snap-actions">
            <a class="btn btn-sm btn-icon btn-pill" href="/api/snapshots/file/${encodeURIComponent(item.file_name)}" download="${esc(item.file_name)}" title="${esc(t('rec.download'))}"><i data-lucide="download" class="lucide-sm"></i></a>
            <button type="button" class="btn btn-danger-ghost btn-sm btn-icon btn-pill" onclick="deleteSnapshot('${esc(item.file_name)}')" title="${esc(t('rec.delete'))}"><i data-lucide="trash-2" class="lucide-sm"></i></button>
          </div>
        </div>
      </div>
    </div>
  `).join('');
  refreshIcons();
}

async function hideToTray() {
  const res = await fetch('/api/window/hide-to-tray', { method: 'POST' });
  if (!res.ok) toast(t('toast.trayUnavailable'));
}

async function testDesktopNotify() {
  const res = await fetch('/api/notify/test', { method: 'POST' });
  if (res.ok) toast(t('toast.notifySent'));
  else toast(t('toast.trayUnavailable'));
}

async function startRecord() {
  const res = await fetch('/api/record/start', { method: 'POST' });
  const data = await res.json().catch(() => ({}));
  if (res.ok) {
    toast(t('toast.recStarted', { file: data.file }));
    refreshRecordings();
  } else {
    toast(data.error || t('toast.recStartFailed'));
  }
}

async function stopRecord() {
  const res = await fetch('/api/record/stop', { method: 'POST' });
  const data = await res.json().catch(() => ({}));
  if (res.ok) {
    toast(t('toast.recStopped'));
    setTimeout(refreshRecordings, 1200);
  } else {
    toast(data.error || t('toast.stopFailed'));
  }
}

async function compressRecording(fileName) {
  const res = await fetch('/api/compress', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ file_name: fileName })
  });
  const data = await res.json().catch(() => ({}));
  if (res.ok) {
    if (Array.isArray(data.queue)) renderCompressionQueue(data.queue);
    toast(t('comp.enqueued', { file: fileName, count: (data.queue || []).length }));
  } else if (String(data.error || '').includes('COMPRESS_ALREADY_QUEUED')) {
    toast(t('comp.alreadyQueued'));
  } else {
    toast(data.error || t('toast.compFailed'));
  }
}

async function deleteRecording(fileName) {
  if (!confirm(t('rec.confirmDelete', { file: fileName }))) return;
  const res = await fetch(`/api/recordings/file/${encodeURIComponent(fileName)}`, { method: 'DELETE' });
  if (res.ok) {
    toast(t('toast.deleted', { file: fileName }));
    refreshRecordings();
  }
}

async function openRecordingsDir() {
  const res = await fetch('/api/recordings/open-dir', { method: 'POST' });
  if (!res.ok) toast(t('toast.openDirFailed'));
}

async function refreshRecordings() {
  const res = await fetch('/api/recordings');
  if (res.ok) renderRecordings(await res.json());
}

function setRecFilter(f) {
  recFilter = f;
  document.getElementById('recFilterAll').classList.toggle('active', f === 'all');
  document.getElementById('recFilterMp4').classList.toggle('active', f === 'mp4');
  document.getElementById('recFilterRaw').classList.toggle('active', f === 'raw');
  renderRecordings(lastRecordings);
}

function renderRecordings(list) {
  lastRecordings = list || [];
  const totalBytes = lastRecordings.reduce((acc, item) => acc + (item.size_bytes || 0), 0);
  const count = lastRecordings.length;

  document.getElementById('teleVaultSize').textContent = fmtBytes(totalBytes);
  document.getElementById('teleVaultCount').textContent = t('tele.vaultFiles', { count });
  const compactVault = document.getElementById('teleCompactVault');
  if (compactVault) compactVault.textContent = t('tele.vaultFiles', { count });
  updateVaultSummary();

  const railBadge = document.getElementById('railVaultBadge');
  railBadge.textContent = count > 99 ? '99+' : String(count);
  railBadge.classList.toggle('show', count > 0);

  const query = (document.getElementById('recSearchInput').value || '').trim().toLowerCase();
  const filtered = lastRecordings.filter(item => {
    if (recFilter === 'mp4' && item.is_raw) return false;
    if (recFilter === 'raw' && !item.is_raw) return false;
    if (query && !(item.file_name || '').toLowerCase().includes(query)) return false;
    return true;
  });

  const tb = document.getElementById('recTableBody');
  if (!filtered.length) {
    const emptyMsg = count === 0 ? t('rec.empty') : t('rec.emptyFiltered');
    tb.innerHTML = `<tr><td colspan="4" class="vault-empty"><div class="vault-empty-icon"><i data-lucide="folder-open" class="lucide-lg"></i></div><div>${esc(emptyMsg)}</div></td></tr>`;
    refreshIcons();
    return;
  }

  tb.innerHTML = filtered.map(item => `
    <tr>
      <td>
        <div class="file-cell">
          <span class="pill pill-xs ${item.is_raw ? 'is-amber' : 'is-live'}">${item.is_raw ? 'RAW' : 'MP4'}</span>
          <span class="file-name" title="${esc(item.file_name)}">${esc(item.file_name)}</span>
        </div>
      </td>
      <td><span class="pill pill-xs mono">${fmtBytes(item.size_bytes)}</span></td>
      <td class="mono file-meta-time">${esc(item.modified)}</td>
      <td>
        <div class="row-actions">
          ${item.extension === 'mp4'
            ? `<button type="button" class="btn btn-primary btn-sm btn-pill" onclick="playLocalRecording('${esc(item.file_name)}')"><i data-lucide="play" class="lucide-sm"></i>${esc(t('rec.play'))}</button>`
            : ''}
          <button type="button" class="btn btn-success btn-sm btn-pill" onclick="compressRecording('${esc(item.file_name)}')"><i data-lucide="sparkles" class="lucide-sm"></i>${esc(t('rec.compress'))}</button>
          <a class="btn btn-sm btn-pill" href="/api/recordings/file/${encodeURIComponent(item.file_name)}" download="${esc(item.file_name)}"><i data-lucide="download" class="lucide-sm"></i>${esc(t('rec.download'))}</a>
          <button type="button" class="btn btn-danger-ghost btn-sm btn-icon btn-pill" onclick="deleteRecording('${esc(item.file_name)}')" title="${esc(t('rec.delete'))}"><i data-lucide="trash-2" class="lucide-sm"></i></button>
        </div>
      </td>
    </tr>
  `).join('');
  refreshIcons();
}

/* FC2 Live Chat */
function renderChatState(st) {
  if (!st) return;
  lastChatState = st;
  const dot = document.getElementById('chatDot');
  const countPill = document.getElementById('chatCountPill');
  const detail = document.getElementById('chatStatusDetail');
  const infoBox = document.getElementById('chatRoomInfo');
  const infoText = document.getElementById('chatRoomInfoText');

  document.getElementById('chatRoomPillText').textContent = '#' + st.room_id;
  document.getElementById('openFc2Link').href = `${st.domain}/${st.room_id}/`;

  if (st.connected_ws) {
    dot.className = 'dot green';
    countPill.textContent = String(st.user_count || 0);
    countPill.className = 'pill is-live mono';
  } else if (st.status === 'waiting_online') {
    dot.className = 'dot amber';
    countPill.textContent = '0';
    countPill.className = 'pill is-amber mono';
  } else if (st.status === 'error') {
    dot.className = 'dot red';
    countPill.textContent = '!';
    countPill.className = 'pill is-rec mono';
  } else {
    dot.className = 'dot';
    countPill.textContent = '·';
    countPill.className = 'pill mono';
  }

  const detailKey = `chat.detail_${st.status}`;
  const localizedDetail = (I18N[currentLang] && I18N[currentLang][detailKey])
    ? t(detailKey, { room: st.room_id })
    : (st.status_detail || '');
  detail.textContent = (st.room_title ? `${st.room_title} — ` : '') + localizedDetail;

  if (st.room_info) {
    infoText.textContent = st.room_info;
    infoBox.classList.add('show');
  } else {
    infoBox.classList.remove('show');
  }
}

function renderChatRowElement(m) {
  const div = document.createElement('div');
  if (m.id !== undefined && m.id !== null) div.setAttribute('data-msg-id', String(m.id));
  if (m.sys_code === 'connected') {
    div.className = 'chat-row is-sys';
    div.innerHTML = `<span class="chat-time mono">${esc(m.timestamp)}</span><strong>${esc(t('chat.sysUser'))}:</strong> ${esc(t('chat.sysConnected', { room: m.sys_arg || '' }))}`;
    return div;
  }
  if (m.sys_code === 'admin_notice') {
    div.className = 'chat-row is-sys';
    div.innerHTML = `<span class="chat-time mono">${esc(m.timestamp)}</span><strong>${esc(t('chat.adminNotice'))}:</strong> ${esc(m.text)}`;
    return div;
  }
  const isHost = isHostMessage(m);
  div.className = 'chat-row' + (m.is_system ? ' is-sys' : (isHost ? ' is-host' : ''));
  const displayName = m.user_name || t('chat.anonUser');
  const color = m.is_system ? 'var(--accent-ink)' : authorColor(displayName);
  if (m.is_system) {
    div.innerHTML = `<span class="chat-time mono">${esc(m.timestamp)}</span><strong>${esc(displayName)}:</strong> ${esc(m.text)}`;
    return div;
  }
  const tag = isHost
    ? `<span class="chat-tag host">${esc(t('chat.hostBadge'))}</span>`
    : (m.anonymous ? `<span class="chat-tag anon">${esc(t('chat.anonBadge'))}</span>` : '');
  const authorHtml = (m.anonymous && !m.user_name)
    ? ''
    : `<span class="chat-author" style="color:${color};">${esc(displayName)}</span>`;
  const trBtn = document.createElement('button');
  trBtn.type = 'button';
  trBtn.className = 'chat-tr-btn';
  trBtn.title = t('chat.translateHint');
  trBtn.setAttribute('aria-label', t('chat.translate'));
  trBtn.innerHTML = '<i data-lucide="languages" class="lucide-sm"></i>';
  trBtn.addEventListener('click', (ev) => {
    ev.stopPropagation();
    translateChatRow(m, div);
  });

  const bodyLine = document.createElement('div');
  bodyLine.className = 'chat-row-line';
  const mainSpan = document.createElement('div');
  mainSpan.className = 'chat-row-content';
  mainSpan.innerHTML = `<span class="chat-time mono">${esc(m.timestamp)}</span>${tag}${authorHtml}<span class="chat-text">${esc(m.text)}</span>`;
  bodyLine.appendChild(mainSpan);
  bodyLine.appendChild(trBtn);
  div.appendChild(bodyLine);

  const cacheKey = `${currentLang}|${m.text}`;
  const isOpen = chatTranslateOpen.get(m.id);
  const trBox = document.createElement('div');
  trBox.className = 'chat-tr-result';
  if (chatTranslatePending.has(m.id + '|' + currentLang)) {
    trBox.textContent = t('chat.translating');
    trBox.classList.add('show', 'is-loading');
  } else if (isOpen && chatTranslateCache.has(cacheKey)) {
    trBox.textContent = chatTranslateCache.get(cacheKey);
    trBox.classList.add('show');
    trBtn.classList.add('is-active');
  }
  div.appendChild(trBox);
  return div;
}

function matchesHostOnly(m) {
  if (hostOnlyFilter && !(isHostMessage(m) || m.sys_code === 'admin_notice')) return false;
  if (chatSearchQuery) {
    const hay = `${m.user_name || ''} ${m.text || ''}`.toLowerCase();
    if (!hay.includes(chatSearchQuery)) return false;
  }
  return true;
}

function renderHostOnlyUI() {
  const btn = document.getElementById('btnHostOnly');
  if (!btn) return;
  btn.classList.toggle('is-active', hostOnlyFilter);
  btn.setAttribute('title', hostOnlyFilter ? t('chat.hostOnlyOn') : t('chat.hostOnlyOff'));
}

function toggleHostOnlyFilter() {
  hostOnlyFilter = !hostOnlyFilter;
  renderHostOnlyUI();
  rerenderChatHistory();
  toast(hostOnlyFilter ? t('chat.hostOnlyOn') : t('chat.hostOnlyOff'));
}

function rerenderChatHistory() {
  const box = document.getElementById('chatMessages');
  box.innerHTML = '';
  const visible = chatHistoryCache.filter(matchesHostOnly);
  if (visible.length === 0 && (hostOnlyFilter || chatSearchQuery)) {
    const empty = document.createElement('div');
    empty.className = 'chat-filter-empty';
    empty.textContent = chatSearchQuery ? t('chat.searchEmpty') : t('chat.hostOnlyEmpty');
    box.appendChild(empty);
    return;
  }
  visible.forEach(m => box.appendChild(renderChatRowElement(m)));
  refreshIcons();
  if (chatAutoScroll) box.scrollTop = box.scrollHeight;
}

function appendChatMessage(m, animate = true) {
  chatHistoryCache.push(m);
  while (chatHistoryCache.length > 300) chatHistoryCache.shift();
  const isHost = isHostMessage(m);
  if (isHost) {
    latestHostMsg = m;
    renderHostSticky();
  }
  if (animate && isHost && hostMsgSoundEnabled) {
    playHostChime(false);
  }
  if (!matchesHostOnly(m)) return;
  const box = document.getElementById('chatMessages');
  const emptyHint = box.querySelector('.chat-filter-empty');
  if (emptyHint) emptyHint.remove();
  const row = renderChatRowElement(m);
  if (animate) row.classList.add('is-new');
  if (animate && isHost) row.classList.add('is-host-ping');
  box.appendChild(row);
  refreshIcons();
  if (animate && isHost && autoTranslateHost && canAutoTranslate()) {
    translateChatRow(m, row);
  }
  while (box.children.length > 300) box.removeChild(box.firstChild);
  if (chatAutoScroll) {
    box.scrollTop = box.scrollHeight;
  } else {
    if (animate) unreadChatCount++;
    updateJumpButtonText();
    document.getElementById('chatJumpBtn').classList.add('show');
  }
}

async function translateChatRow(m, rowEl) {
  const trBox = rowEl.querySelector('.chat-tr-result');
  const trBtn = rowEl.querySelector('.chat-tr-btn');
  if (!trBox) return;
  const lang = currentLang === 'en' ? 'en' : 'zh';
  const cacheKey = `${lang}|${m.text}`;
  const pendKey = `${m.id}|${lang}`;

  if (trBox.classList.contains('show') && !trBox.classList.contains('is-loading') && chatTranslateCache.has(cacheKey)) {
    trBox.classList.remove('show');
    if (trBtn) trBtn.classList.remove('is-active');
    chatTranslateOpen.set(m.id, false);
    return;
  }

  if (chatTranslateCache.has(cacheKey)) {
    trBox.textContent = chatTranslateCache.get(cacheKey);
    trBox.classList.remove('is-loading', 'is-error');
    trBox.classList.add('show');
    if (trBtn) trBtn.classList.add('is-active');
    chatTranslateOpen.set(m.id, true);
    return;
  }

  if (chatTranslatePending.has(pendKey)) return;
  chatTranslatePending.add(pendKey);
  trBox.textContent = t('chat.translating');
  trBox.classList.remove('is-error');
  trBox.classList.add('show', 'is-loading');

  try {
    const res = await fetch('/api/chat/translate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ text: m.text, target_lang: lang })
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok && data.translated) {
      chatTranslateCache.set(cacheKey, data.translated);
      chatTranslateOpen.set(m.id, true);
      trBox.textContent = data.translated;
      trBox.classList.remove('is-loading', 'is-error');
      trBox.classList.add('show');
      if (trBtn) trBtn.classList.add('is-active');
      if (latestHostMsg && latestHostMsg.id === m.id) renderHostSticky();
    } else {
      const msg = localizeError(data.error) || t('chat.trErrFailed', { err: res.status });
      trBox.textContent = msg;
      trBox.classList.remove('is-loading');
      trBox.classList.add('show', 'is-error');
    }
  } catch (e) {
    trBox.textContent = t('chat.trErrFailed', { err: (e && e.message) || '' });
    trBox.classList.remove('is-loading');
    trBox.classList.add('show', 'is-error');
  } finally {
    chatTranslatePending.delete(pendKey);
  }
}

/* Universal OpenAI-Compatible Translation Settings Helpers */
function toggleTranslateKeyVis() {
  const input = document.getElementById('translateApiKeyInput');
  const btn = document.getElementById('btnToggleTranslateKey');
  if (!input) return;
  const show = input.type === 'password';
  input.type = show ? 'text' : 'password';
  if (btn) {
    btn.innerHTML = `<i data-lucide="${show ? 'eye-off' : 'eye'}" class="lucide-sm"></i>`;
    refreshIcons();
  }
}

async function saveTranslateSettings() {
  const apiUrl = (document.getElementById('translateApiUrlInput')?.value || '').trim();
  const model = (document.getElementById('translateModelInput')?.value || '').trim();
  const apiKey = (document.getElementById('translateApiKeyInput')?.value || '').trim();
  const res = await fetch('/api/settings', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      translate_engine: translateEngine,
      translate_api_format: translateApiFormat,
      translate_api_url: apiUrl,
      translate_model: model,
      translate_api_key: apiKey
    })
  });
  if (res.ok) {
    chatTranslateCache.clear();
    chatTranslateOpen.clear();
    const saved = await res.json().catch(() => null);
    if (saved) {
      const u = document.getElementById('translateApiUrlInput');
      const m = document.getElementById('translateModelInput');
      if (u && saved.translate_api_url) u.value = saved.translate_api_url;
      if (m && saved.translate_model) m.value = saved.translate_model;
    }
    toast(t('tr.savedOk'));
  }
}

async function fetchTranslateModels() {
  const btn = document.getElementById('btnFetchModels');
  const out = document.getElementById('translateTestResult');
  const apiUrl = (document.getElementById('translateApiUrlInput')?.value || '').trim();
  const apiKey = (document.getElementById('translateApiKeyInput')?.value || '').trim();
  const modelInput = document.getElementById('translateModelInput');
  const modelSelect = document.getElementById('translateModelSelect');
  const datalist = document.getElementById('translateModelDatalist');

  if (btn) btn.disabled = true;
  if (out) {
    out.style.display = 'block';
    out.textContent = t('tr.fetchingModels');
  }
  try {
    const res = await fetch('/api/chat/models', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        api_format: translateApiFormat,
        api_url: apiUrl || undefined,
        api_key: apiKey || undefined
      })
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok && Array.isArray(data.models) && data.models.length > 0) {
      if (datalist) {
        datalist.innerHTML = '';
        data.models.forEach((m) => {
          const opt = document.createElement('option');
          opt.value = m;
          datalist.appendChild(opt);
        });
      }
      if (modelSelect) {
        modelSelect.innerHTML = '';
        const placeholder = document.createElement('option');
        placeholder.value = '';
        placeholder.textContent = t('tr.selectModel');
        modelSelect.appendChild(placeholder);
        data.models.forEach((m) => {
          const opt = document.createElement('option');
          opt.value = m;
          opt.textContent = m;
          modelSelect.appendChild(opt);
        });
        modelSelect.style.display = 'block';
        if (modelInput && (!modelInput.value.trim() || !data.models.includes(modelInput.value.trim()))) {
          modelInput.value = data.models[0];
        }
        if (modelInput) modelSelect.value = modelInput.value.trim();
      }
      if (out) out.textContent = t('tr.modelsLoaded', { count: data.models.length });
    } else {
      if (out) out.textContent = localizeError(data.error) || t('tr.modelsEmpty');
    }
  } catch (e) {
    if (out) out.textContent = t('chat.trErrFailed', { err: (e && e.message) || '' });
  } finally {
    if (btn) btn.disabled = false;
  }
}

async function testTranslateSettings() {
  const out = document.getElementById('translateTestResult');
  const btn = translateEngine === 'ai'
    ? document.getElementById('btnTestTranslate')
    : document.getElementById('btnTestTranslateGoogle');
  const apiUrl = (document.getElementById('translateApiUrlInput')?.value || '').trim();
  const model = (document.getElementById('translateModelInput')?.value || '').trim();
  const apiKey = (document.getElementById('translateApiKeyInput')?.value || '').trim();
  if (btn) btn.disabled = true;
  if (out) {
    out.style.display = 'block';
    out.textContent = t('chat.translating');
  }
  try {
    const payload = {
      text: 'こんにちは、今日はラクガキ作業です。',
      target_lang: currentLang,
      engine: translateEngine
    };
    if (translateEngine === 'ai') {
      payload.api_format = translateApiFormat;
      if (apiUrl) payload.api_url = apiUrl;
      if (model) payload.model = model;
      if (apiKey) payload.api_key = apiKey;
    }
    const res = await fetch('/api/chat/translate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok && data.translated) {
      if (out) out.textContent = t('tr.testOk', { text: data.translated });
    } else {
      if (out) out.textContent = localizeError(data.error) || t('chat.trErrFailed', { err: res.status });
    }
  } catch (e) {
    if (out) out.textContent = t('chat.trErrFailed', { err: (e && e.message) || '' });
  } finally {
    if (btn) btn.disabled = false;
  }
}

/* Player Canvas Tools (Mirror / Rotate / Zoom / Pan) */
function applyCanvasTransform() {
  const video = document.getElementById('videoPlayer');
  if (!video) return;
  const { flipH, rotateDeg, zoom, panX, panY } = canvasState;
  const sx = flipH ? -zoom : zoom;
  if (zoom <= 1.0 && !flipH && rotateDeg === 0 && panX === 0 && panY === 0) {
    video.style.transform = '';
    video.style.cursor = '';
  } else {
    video.style.transform = `translate(${panX.toFixed(1)}px, ${panY.toFixed(1)}px) scale(${sx.toFixed(2)}, ${zoom.toFixed(2)}) rotate(${rotateDeg}deg)`;
    video.style.cursor = zoom > 1.01 ? 'grab' : '';
  }
  const btnFlip = document.getElementById('btnCanvasFlip');
  if (btnFlip) btnFlip.classList.toggle('is-active', flipH);
  const btnRot = document.getElementById('btnCanvasRotate');
  if (btnRot) btnRot.classList.toggle('is-active', rotateDeg !== 0);
  const btnReset = document.getElementById('btnCanvasReset');
  const isTransformed = zoom !== 1.0 || flipH || rotateDeg !== 0;
  if (btnReset) {
    const parts = [`${zoom.toFixed(1)}x`];
    if (rotateDeg !== 0) parts.push(`${rotateDeg}°`);
    btnReset.textContent = parts.join(' ');
    btnReset.classList.toggle('is-active', isTransformed);
  }
  const btnMenu = document.getElementById('btnCanvasMenu');
  if (btnMenu) btnMenu.classList.toggle('is-active', isTransformed);
}

function toggleCanvasFlip() {
  canvasState.flipH = !canvasState.flipH;
  applyCanvasTransform();
}

function rotateCanvas90() {
  canvasState.rotateDeg = (canvasState.rotateDeg + 90) % 360;
  applyCanvasTransform();
}

function adjustCanvasZoom(delta) {
  const next = Math.max(1.0, Math.min(4.0, Math.round((canvasState.zoom + delta) * 100) / 100));
  canvasState.zoom = next;
  if (next <= 1.0) {
    canvasState.panX = 0;
    canvasState.panY = 0;
  }
  applyCanvasTransform();
}

function resetCanvasTransform() {
  canvasState.flipH = false;
  canvasState.rotateDeg = 0;
  canvasState.zoom = 1.0;
  canvasState.panX = 0;
  canvasState.panY = 0;
  applyCanvasTransform();
}

let _canvasInited = false;
let canvasWasDragged = false;
let _pctrlInited = false;
let _pctrlScrubbing = false;

function setButtonIcon(btn, iconName, cls = 'lucide-sm') {
  if (!btn || !LUCIDE_ICONS[iconName]) return;
  btn.innerHTML = `<svg class="lucide ${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${LUCIDE_ICONS[iconName]}</svg>`;
}

function fmtMediaTime(sec) {
  if (!Number.isFinite(sec) || sec < 0) return '00:00';
  const total = Math.floor(sec);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const mm = String(m).padStart(2, '0');
  const ss = String(s).padStart(2, '0');
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

function togglePlayerPlay() {
  const video = document.getElementById('videoPlayer');
  if (!video) return;
  if (video.paused) video.play().catch(() => {});
  else video.pause();
  syncPlayerControls();
}

function togglePlayerMute() {
  const video = document.getElementById('videoPlayer');
  if (!video) return;
  video.muted = !video.muted;
  toast(video.muted ? t('player.muted') : t('player.unmuted'));
  syncPlayerControls();
}

function togglePlayerFullscreen() {
  const stage = document.getElementById('playerStage');
  if (!stage) return;
  if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  else if (stage.requestFullscreen) stage.requestFullscreen().catch(() => {});
}

function syncPlayerControls() {
  const ctrl = document.getElementById('playerControls');
  const stage = document.getElementById('playerStage');
  const overlay = document.getElementById('playerOverlay');
  const video = document.getElementById('videoPlayer');
  if (!ctrl || !video) return;

  const overlayHidden = overlay ? overlay.classList.contains('hidden') : true;
  ctrl.classList.toggle('show', overlayHidden);
  if (stage) stage.classList.toggle('is-paused', !!video.paused);

  setButtonIcon(document.getElementById('btnCtrlPlay'), video.paused ? 'play' : 'pause');
  const isMuted = video.muted || video.volume <= 0.001;
  setButtonIcon(document.getElementById('btnCtrlMute'), isMuted ? 'volume-x' : 'volume-2');
  const volSlider = document.getElementById('ctrlVolume');
  if (volSlider) volSlider.value = isMuted ? 0 : Math.round(video.volume * 100);
  setButtonIcon(document.getElementById('btnCtrlFull'), document.fullscreenElement ? 'minimize' : 'maximize');

  const seekWrap = document.getElementById('ctrlSeekWrap');
  if (seekWrap) {
    const showSeek = !!currentPlayingLocal;
    seekWrap.style.display = showSeek ? 'flex' : 'none';
    if (showSeek && !_pctrlScrubbing) {
      const dur = Number.isFinite(video.duration) && video.duration > 0 ? video.duration : 0;
      const cur = Number.isFinite(video.currentTime) ? video.currentTime : 0;
      const seekEl = document.getElementById('ctrlSeek');
      if (seekEl) seekEl.value = dur > 0 ? Math.min(1000, Math.round((cur / dur) * 1000)) : 0;
      const timeEl = document.getElementById('ctrlTime');
      if (timeEl) timeEl.textContent = `${fmtMediaTime(cur)} / ${fmtMediaTime(dur)}`;
    }
  }
}

function initPlayerControls() {
  if (_pctrlInited) return;
  _pctrlInited = true;
  const video = document.getElementById('videoPlayer');
  const volSlider = document.getElementById('ctrlVolume');
  const seekSlider = document.getElementById('ctrlSeek');
  if (!video) return;

  try {
    const saved = parseFloat(localStorage.getItem('tklive_vol'));
    if (Number.isFinite(saved) && saved >= 0 && saved <= 1) {
      video.volume = saved;
    }
  } catch (_) {}

  if (volSlider) {
    volSlider.addEventListener('input', () => {
      const v = Math.max(0, Math.min(1, Number(volSlider.value) / 100));
      video.volume = v;
      if (v > 0 && video.muted) video.muted = false;
      try { localStorage.setItem('tklive_vol', String(v)); } catch (_) {}
      syncPlayerControls();
    });
  }

  if (seekSlider) {
    seekSlider.addEventListener('input', () => {
      _pctrlScrubbing = true;
      const dur = Number.isFinite(video.duration) && video.duration > 0 ? video.duration : 0;
      const timeEl = document.getElementById('ctrlTime');
      if (timeEl && dur > 0) {
        const preview = (Number(seekSlider.value) / 1000) * dur;
        timeEl.textContent = `${fmtMediaTime(preview)} / ${fmtMediaTime(dur)}`;
      }
    });
    seekSlider.addEventListener('change', () => {
      const dur = Number.isFinite(video.duration) && video.duration > 0 ? video.duration : 0;
      if (dur > 0) {
        video.currentTime = (Number(seekSlider.value) / 1000) * dur;
      }
      _pctrlScrubbing = false;
      syncPlayerControls();
    });
  }

  ['play', 'pause', 'volumechange', 'timeupdate', 'loadedmetadata', 'durationchange'].forEach(ev => {
    video.addEventListener(ev, syncPlayerControls);
  });
  document.addEventListener('fullscreenchange', syncPlayerControls);

  video.addEventListener('dblclick', (e) => {
    if (canvasWasDragged) {
      canvasWasDragged = false;
      return;
    }
    e.preventDefault();
    togglePlayerFullscreen();
  });

  syncPlayerControls();
}

function initCanvasInteractions() {
  if (_canvasInited) return;
  _canvasInited = true;
  const stage = document.getElementById('playerStage');
  const video = document.getElementById('videoPlayer');
  if (!stage || !video) return;

  stage.addEventListener('wheel', (e) => {
    if (e.ctrlKey || canvasState.zoom > 1.01) {
      e.preventDefault();
      adjustCanvasZoom(e.deltaY < 0 ? 0.2 : -0.2);
    }
  }, { passive: false });

  let dragging = false;
  let startX = 0, startY = 0, origX = 0, origY = 0;
  video.addEventListener('mousedown', (e) => {
    canvasWasDragged = false;
    if (e.button !== 0 || canvasState.zoom <= 1.01) return;
    dragging = true;
    startX = e.clientX;
    startY = e.clientY;
    origX = canvasState.panX;
    origY = canvasState.panY;
    video.style.cursor = 'grabbing';
  });
  window.addEventListener('mousemove', (e) => {
    if (!dragging) return;
    const dx = e.clientX - startX;
    const dy = e.clientY - startY;
    if (Math.abs(dx) > 4 || Math.abs(dy) > 4) canvasWasDragged = true;
    const maxPan = Math.max(stage.clientWidth, stage.clientHeight) * (canvasState.zoom - 1) * 0.6;
    canvasState.panX = Math.max(-maxPan, Math.min(maxPan, origX + dx));
    canvasState.panY = Math.max(-maxPan, Math.min(maxPan, origY + dy));
    applyCanvasTransform();
  });
  window.addEventListener('mouseup', () => {
    if (!dragging) return;
    dragging = false;
    applyCanvasTransform();
  });
}

async function sendChat() {
  if (sendingChat) return;
  const input = document.getElementById('chatInput');
  const btn = document.getElementById('btnSendChat');
  const text = input.value.trim();
  if (!text) return;
  const isAnon = document.getElementById('chkAnonymous').checked;
  const payload = {
    comment: text,
    user_name: document.getElementById('chatNick').value.trim() || (currentLang === 'en' ? 'Anonymous' : '匿名'),
    anonymous: isAnon,
    lang: 'ja',
    size: 'middle',
    color: 'black'
  };
  sendingChat = true;
  if (btn) {
    btn.disabled = true;
    btn.classList.add('is-sending');
  }
  try {
    const res = await fetch('/api/chat/send', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    });
    const data = await res.json().catch(() => ({}));
    if (res.ok) {
      if (sentChatHistory[sentChatHistory.length - 1] !== text) {
        sentChatHistory.push(text);
        if (sentChatHistory.length > 30) sentChatHistory.shift();
      }
      sentChatIdx = -1;
      input.value = '';
    } else {
      toast(localizeError(data.error) || `${t('toast.sendFailed')} (${res.status})`);
    }
  } catch (e) {
    toast(t('toast.sendFailed') + (e && e.message ? `: ${e.message}` : ''));
  } finally {
    sendingChat = false;
    if (btn) {
      btn.disabled = false;
      btn.classList.remove('is-sending');
    }
    input.focus();
  }
}

async function switchChatRoom() {
  const room_id = document.getElementById('chatRoomInput').value.trim();
  if (!room_id) return;
  chatHistoryCache = [];
  document.getElementById('chatMessages').innerHTML = '';
  document.getElementById('chatRoomPillText').textContent = '#' + room_id;
  await fetch('/api/chat/room', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ domain: 'https://guangdongvideo.com', room_id })
  });
  toast(t('toast.chatSwitched', { room: room_id }));
}

async function reconnectChat() {
  await fetch('/api/chat/reconnect', { method: 'POST' });
  toast(t('toast.chatReconnecting'));
}

async function syncChatState() {
  try {
    const res = await fetch('/api/chat/state');
    if (!res.ok) return;
    const data = await res.json();
    if (data.state) renderChatState(data.state);
    if (Array.isArray(data.history)) {
      chatHistoryCache = data.history.slice(-300);
      rerenderChatHistory();
    }
  } catch (_) {}
}

function connectWs() {
  if (wsReconnectTimer) {
    clearTimeout(wsReconnectTimer);
    wsReconnectTimer = null;
  }
  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  const ws = new WebSocket(`${proto}//${location.host}/ws/events`);
  ws.onopen = () => {
    if (wsConnectedBefore) syncChatState();
    wsConnectedBefore = true;
  };
  ws.onmessage = (ev) => {
    try {
      const msg = JSON.parse(ev.data);
      if (msg.type === 'hardware_ready' && msg.data) renderHardware(msg.data);
      else if (msg.type === 'picarto_status') renderPicarto(msg.data, true);
      else if (msg.type === 'recorder_state') renderRecorder(msg.data);
      else if (msg.type === 'compression_state') renderCompression(msg.data);
      else if (msg.type === 'compression_queue') renderCompressionQueue(msg.data);
      else if (msg.type === 'chat_state') renderChatState(msg.data);
      else if (msg.type === 'chat_message') appendChatMessage(msg.data);
      else if (msg.type === 'window_state' && msg.data) renderAlwaysOnTop(!!msg.data.always_on_top);
      else if (msg.type === 'update_state' && msg.data) renderUpdateState(msg.data);
      else if (msg.type === 'close_requested' && msg.data) openCloseConfirmModal(msg.data);
      else if (msg.type === 'live_alert' && msg.data) toast(t('toast.liveAlert', { channel: msg.data.channel || '' }));
    } catch (_) {}
  };
  ws.onclose = () => {
    if (wsReconnectTimer) clearTimeout(wsReconnectTimer);
    wsReconnectTimer = setTimeout(connectWs, 2500);
  };
}

bootstrap();
