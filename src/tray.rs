use anyhow::{anyhow, Result};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    ToggleVisible,
    ToggleAlwaysOnTop,
    CheckLiveNow,
    Quit,
}

#[cfg(windows)]
mod win {
    use super::*;

    pub type Hwnd = *mut c_void;
    pub type Hinstance = *mut c_void;
    pub type Hicon = *mut c_void;
    pub type Hmenu = *mut c_void;
    pub type Lresult = isize;
    pub type Wparam = usize;
    pub type Lparam = isize;

    pub const WM_APP: u32 = 0x8000;
    pub const WM_TRAY: u32 = WM_APP + 1;
    pub const WM_TRAY_NOTIFY: u32 = WM_APP + 2;
    pub const WM_TRAY_TIP: u32 = WM_APP + 3;
    pub const WM_TRAY_QUIT: u32 = WM_APP + 4;
    pub const WM_TRAY_SHOW_EXISTING: u32 = WM_APP + 5;

    pub const WM_LBUTTONUP: u32 = 0x0202;
    pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
    pub const WM_RBUTTONUP: u32 = 0x0205;
    pub const NIN_BALLOONUSERCLICK: u32 = 0x0405;

    pub const NIM_ADD: u32 = 0x00000000;
    pub const NIM_MODIFY: u32 = 0x00000001;
    pub const NIM_DELETE: u32 = 0x00000002;

    pub const NIF_MESSAGE: u32 = 0x00000001;
    pub const NIF_ICON: u32 = 0x00000002;
    pub const NIF_TIP: u32 = 0x00000004;
    pub const NIF_INFO: u32 = 0x00000010;

    pub const NIIF_USER: u32 = 0x00000004;
    pub const NIIF_LARGE_ICON: u32 = 0x00000020;

    pub const IMAGE_ICON: u32 = 1;
    pub const MF_STRING: u32 = 0x00000000;
    pub const MF_CHECKED: u32 = 0x00000008;
    pub const MF_SEPARATOR: u32 = 0x00000800;
    pub const TPM_RIGHTBUTTON: u32 = 0x0002;
    pub const TPM_RETURNCMD: u32 = 0x0100;
    pub const TPM_NONOTIFY: u32 = 0x0080;

    pub const CMD_TOGGLE: usize = 1001;
    pub const CMD_CHECK_LIVE: usize = 1002;
    pub const CMD_QUIT: usize = 1003;
    pub const CMD_ALWAYS_ON_TOP: usize = 1004;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Guid {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    pub struct Msg {
        pub hwnd: Hwnd,
        pub message: u32,
        pub w_param: Wparam,
        pub l_param: Lparam,
        pub time: u32,
        pub pt: Point,
        pub l_private: u32,
    }

    #[repr(C)]
    pub struct WndClassExW {
        pub cb_size: u32,
        pub style: u32,
        pub lpfn_wnd_proc:
            Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
        pub cb_cls_extra: i32,
        pub cb_wnd_extra: i32,
        pub h_instance: Hinstance,
        pub h_icon: Hicon,
        pub h_cursor: *mut c_void,
        pub hbr_background: *mut c_void,
        pub lpsz_menu_name: *const u16,
        pub lpsz_class_name: *const u16,
        pub h_icon_sm: Hicon,
    }

    #[repr(C)]
    pub struct NotifyIconDataW {
        pub cb_size: u32,
        pub hwnd: Hwnd,
        pub u_id: u32,
        pub u_flags: u32,
        pub u_callback_message: u32,
        pub h_icon: Hicon,
        pub sz_tip: [u16; 128],
        pub dw_state: u32,
        pub dw_state_mask: u32,
        pub sz_info: [u16; 256],
        pub u_timeout_or_version: u32,
        pub sz_info_title: [u16; 64],
        pub dw_info_flags: u32,
        pub guid_item: Guid,
        pub h_balloon_icon: Hicon,
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
        pub fn CreateMutexW(
            lp_mutex_attributes: *mut c_void,
            b_initial_owner: i32,
            lp_name: *const u16,
        ) -> *mut c_void;
        pub fn GetLastError() -> u32;
        pub fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    pub const ERROR_ALREADY_EXISTS: u32 = 183;

    #[link(name = "user32")]
    extern "system" {
        pub fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        pub fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: Hwnd,
            h_menu: Hmenu,
            h_instance: Hinstance,
            lp_param: *mut c_void,
        ) -> Hwnd;
        pub fn DestroyWindow(hwnd: Hwnd) -> i32;
        pub fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: Wparam, l_param: Lparam) -> Lresult;
        pub fn GetMessageW(
            lp_msg: *mut Msg,
            hwnd: Hwnd,
            w_msg_filter_min: u32,
            w_msg_filter_max: u32,
        ) -> i32;
        pub fn TranslateMessage(lp_msg: *const Msg) -> i32;
        pub fn DispatchMessageW(lp_msg: *const Msg) -> Lresult;
        pub fn PostMessageW(hwnd: Hwnd, msg: u32, w_param: Wparam, l_param: Lparam) -> i32;
        pub fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> Hwnd;
        pub fn PostQuitMessage(n_exit_code: i32);
        pub fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
        pub fn LoadImageW(
            h_inst: Hinstance,
            name: *const u16,
            img_type: u32,
            cx: i32,
            cy: i32,
            fu_load: u32,
        ) -> Hicon;
        pub fn CreatePopupMenu() -> Hmenu;
        pub fn AppendMenuW(
            h_menu: Hmenu,
            u_flags: u32,
            u_id_new_item: usize,
            lp_new_item: *const u16,
        ) -> i32;
        pub fn DestroyMenu(h_menu: Hmenu) -> i32;
        pub fn GetCursorPos(lp_point: *mut Point) -> i32;
        pub fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        pub fn TrackPopupMenu(
            h_menu: Hmenu,
            u_flags: u32,
            x: i32,
            y: i32,
            n_reserved: i32,
            hwnd: Hwnd,
            prc_rect: *const c_void,
        ) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        pub fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
    }
}

pub fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn copy_utf16_fixed<const N: usize>(dst: &mut [u16; N], s: &str) {
    dst.fill(0);
    if N == 0 {
        return;
    }
    let mut i = 0;
    for unit in s.encode_utf16() {
        if i + 1 >= N {
            break;
        }
        dst[i] = unit;
        i += 1;
    }
    dst[i] = 0;
}

#[cfg(windows)]
struct TrayContext {
    callback: Arc<dyn Fn(TrayAction) + Send + Sync + 'static>,
    h_icon: AtomicIsize,
    is_english: AtomicBool,
    always_on_top: AtomicBool,
    taskbar_created_msg: u32,
    pending_notify: Mutex<Option<(String, String)>>,
    pending_tip: Mutex<String>,
}

#[cfg(windows)]
static TRAY_CTX: OnceLock<Arc<TrayContext>> = OnceLock::new();

#[cfg(windows)]
unsafe fn base_nid(hwnd: win::Hwnd, h_icon: win::Hicon, tip: &str) -> win::NotifyIconDataW {
    let mut nid: win::NotifyIconDataW = zeroed();
    nid.cb_size = size_of::<win::NotifyIconDataW>() as u32;
    nid.hwnd = hwnd;
    nid.u_id = 1;
    nid.u_flags = win::NIF_MESSAGE | win::NIF_ICON | win::NIF_TIP;
    nid.u_callback_message = win::WM_TRAY;
    nid.h_icon = h_icon;
    copy_utf16_fixed(&mut nid.sz_tip, tip);
    nid
}

#[cfg(windows)]
unsafe fn show_context_menu(hwnd: win::Hwnd) {
    let menu = win::CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let is_en = TRAY_CTX
        .get()
        .map(|ctx| ctx.is_english.load(Ordering::Relaxed))
        .unwrap_or(false);
    let pinned = TRAY_CTX
        .get()
        .map(|ctx| ctx.always_on_top.load(Ordering::Relaxed))
        .unwrap_or(false);
    let lbl_toggle = to_wide_null(if is_en { "Show / Hide Window" } else { "显示 / 隐藏窗口" });
    let lbl_pin = to_wide_null(if is_en { "Always on Top" } else { "窗口置顶" });
    let lbl_check = to_wide_null(if is_en { "Check Live Now" } else { "立即检测开播" });
    let lbl_quit = to_wide_null(if is_en { "Quit TakedaLive" } else { "退出 TakedaLive" });

    win::AppendMenuW(menu, win::MF_STRING, win::CMD_TOGGLE, lbl_toggle.as_ptr());
    win::AppendMenuW(
        menu,
        win::MF_STRING | if pinned { win::MF_CHECKED } else { 0 },
        win::CMD_ALWAYS_ON_TOP,
        lbl_pin.as_ptr(),
    );
    win::AppendMenuW(menu, win::MF_STRING, win::CMD_CHECK_LIVE, lbl_check.as_ptr());
    win::AppendMenuW(menu, win::MF_SEPARATOR, 0, null());
    win::AppendMenuW(menu, win::MF_STRING, win::CMD_QUIT, lbl_quit.as_ptr());

    let mut pt = win::Point::default();
    win::GetCursorPos(&mut pt);
    win::SetForegroundWindow(hwnd);
    let cmd = win::TrackPopupMenu(
        menu,
        win::TPM_RIGHTBUTTON | win::TPM_RETURNCMD | win::TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    ) as usize;
    win::PostMessageW(hwnd, 0, 0, 0);
    win::DestroyMenu(menu);

    if let Some(ctx) = TRAY_CTX.get() {
        match cmd {
            win::CMD_TOGGLE => (ctx.callback)(TrayAction::ToggleVisible),
            win::CMD_ALWAYS_ON_TOP => (ctx.callback)(TrayAction::ToggleAlwaysOnTop),
            win::CMD_CHECK_LIVE => (ctx.callback)(TrayAction::CheckLiveNow),
            win::CMD_QUIT => (ctx.callback)(TrayAction::Quit),
            _ => {}
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn tray_wnd_proc(
    hwnd: win::Hwnd,
    msg: u32,
    w_param: win::Wparam,
    l_param: win::Lparam,
) -> win::Lresult {
    if let Some(ctx) = TRAY_CTX.get() {
        if ctx.taskbar_created_msg != 0 && msg == ctx.taskbar_created_msg {
            let h_icon = ctx.h_icon.load(Ordering::Relaxed) as win::Hicon;
            let tip = ctx
                .pending_tip
                .lock()
                .map(|g| g.clone())
                .unwrap_or_else(|_| "TakedaLive".to_string());
            let nid = base_nid(hwnd, h_icon, &tip);
            win::Shell_NotifyIconW(win::NIM_ADD, &nid);
            return 0;
        }
    }

    match msg {
        win::WM_TRAY => {
            let ev = (l_param as usize & 0xFFFF) as u32;
            match ev {
                win::WM_LBUTTONUP | win::WM_LBUTTONDBLCLK | win::NIN_BALLOONUSERCLICK => {
                    if let Some(ctx) = TRAY_CTX.get() {
                        (ctx.callback)(TrayAction::ShowWindow);
                    }
                }
                win::WM_RBUTTONUP => {
                    show_context_menu(hwnd);
                }
                _ => {}
            }
            0
        }
        win::WM_TRAY_NOTIFY => {
            if let Some(ctx) = TRAY_CTX.get() {
                let maybe = ctx.pending_notify.lock().ok().and_then(|mut g| g.take());
                if let Some((title, body)) = maybe {
                    let h_icon = ctx.h_icon.load(Ordering::Relaxed) as win::Hicon;
                    let mut nid: win::NotifyIconDataW = zeroed();
                    nid.cb_size = size_of::<win::NotifyIconDataW>() as u32;
                    nid.hwnd = hwnd;
                    nid.u_id = 1;
                    nid.u_flags = win::NIF_INFO | win::NIF_ICON;
                    nid.h_icon = h_icon;
                    nid.h_balloon_icon = h_icon;
                    nid.dw_info_flags = win::NIIF_USER | win::NIIF_LARGE_ICON;
                    copy_utf16_fixed(&mut nid.sz_info_title, &title);
                    copy_utf16_fixed(&mut nid.sz_info, &body);
                    win::Shell_NotifyIconW(win::NIM_MODIFY, &nid);
                }
            }
            0
        }
        win::WM_TRAY_TIP => {
            if let Some(ctx) = TRAY_CTX.get() {
                let tip = ctx
                    .pending_tip
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_else(|_| "TakedaLive".to_string());
                let mut nid: win::NotifyIconDataW = zeroed();
                nid.cb_size = size_of::<win::NotifyIconDataW>() as u32;
                nid.hwnd = hwnd;
                nid.u_id = 1;
                nid.u_flags = win::NIF_TIP;
                copy_utf16_fixed(&mut nid.sz_tip, &tip);
                win::Shell_NotifyIconW(win::NIM_MODIFY, &nid);
            }
            0
        }
        win::WM_TRAY_SHOW_EXISTING => {
            if let Some(ctx) = TRAY_CTX.get() {
                (ctx.callback)(TrayAction::ShowWindow);
            }
            0
        }
        win::WM_TRAY_QUIT => {
            let mut nid: win::NotifyIconDataW = zeroed();
            nid.cb_size = size_of::<win::NotifyIconDataW>() as u32;
            nid.hwnd = hwnd;
            nid.u_id = 1;
            win::Shell_NotifyIconW(win::NIM_DELETE, &nid);
            win::DestroyWindow(hwnd);
            win::PostQuitMessage(0);
            0
        }
        _ => win::DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub struct SingleInstanceGuard {
    #[cfg(windows)]
    handle: isize,
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            if self.handle != 0 {
                unsafe {
                    win::CloseHandle(self.handle as *mut c_void);
                }
            }
        }
    }
}

/// Ensures only one instance of TakedaLive runs per user session.
/// If `max_wait_ms > 0`, polls until an exiting instance releases the mutex before giving up.
pub fn acquire_single_instance_with_wait(max_wait_ms: u64) -> Option<SingleInstanceGuard> {
    #[cfg(windows)]
    unsafe {
        let name = to_wide_null("Local\\TakedaLive_SingleInstance_v1");
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(max_wait_ms);
        loop {
            let h = win::CreateMutexW(null_mut(), 0, name.as_ptr());
            if h.is_null() {
                return Some(SingleInstanceGuard { handle: 0 });
            }
            if win::GetLastError() != win::ERROR_ALREADY_EXISTS {
                return Some(SingleInstanceGuard { handle: h as isize });
            }
            win::CloseHandle(h);
            if std::time::Instant::now() >= deadline {
                let cls = to_wide_null("TakedaLiveTrayClass");
                let existing = win::FindWindowW(cls.as_ptr(), null());
                if !existing.is_null() {
                    win::PostMessageW(existing, win::WM_TRAY_SHOW_EXISTING, 0, 0);
                }
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = max_wait_ms;
        Some(SingleInstanceGuard {})
    }
}

/// Ensures only one GUI instance of TakedaLive runs per user session.
/// If an instance is already running, notifies its tray window to show itself and returns None.
pub fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    acquire_single_instance_with_wait(0)
}

pub struct TrayHandle {
    hwnd: AtomicIsize,
    #[cfg(windows)]
    ctx: Arc<TrayContext>,
}

impl TrayHandle {
    #[cfg(windows)]
    pub fn spawn<F>(on_action: F) -> Result<Arc<Self>>
    where
        F: Fn(TrayAction) + Send + Sync + 'static,
    {
        let taskbar_created_msg = unsafe {
            let name = to_wide_null("TaskbarCreated");
            win::RegisterWindowMessageW(name.as_ptr())
        };
        let ctx = Arc::new(TrayContext {
            callback: Arc::new(on_action),
            h_icon: AtomicIsize::new(0),
            is_english: AtomicBool::new(false),
            always_on_top: AtomicBool::new(false),
            taskbar_created_msg,
            pending_notify: Mutex::new(None),
            pending_tip: Mutex::new("TakedaLive - Picarto Live & FC2 Chat".to_string()),
        });
        let _ = TRAY_CTX.set(ctx.clone());

        let (tx, rx) = mpsc::channel::<Result<isize>>();
        let ctx_thread = ctx.clone();

        std::thread::Builder::new()
            .name("takedalive-tray".into())
            .spawn(move || unsafe {
                let h_instance = win::GetModuleHandleW(null());
                let class_name = to_wide_null("TakedaLiveTrayClass");
                let h_icon = win::LoadImageW(h_instance, 1usize as *const u16, win::IMAGE_ICON, 32, 32, 0);
                ctx_thread.h_icon.store(h_icon as isize, Ordering::Relaxed);

                let wc = win::WndClassExW {
                    cb_size: size_of::<win::WndClassExW>() as u32,
                    style: 0,
                    lpfn_wnd_proc: Some(tray_wnd_proc),
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance,
                    h_icon,
                    h_cursor: null_mut(),
                    hbr_background: null_mut(),
                    lpsz_menu_name: null(),
                    lpsz_class_name: class_name.as_ptr(),
                    h_icon_sm: h_icon,
                };
                win::RegisterClassExW(&wc);

                let wnd_title = to_wide_null("TakedaLiveTray");
                let hwnd = win::CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    wnd_title.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    h_instance,
                    null_mut(),
                );
                if hwnd.is_null() {
                    let _ = tx.send(Err(anyhow!("CreateWindowExW for tray failed")));
                    return;
                }

                let nid = base_nid(hwnd, h_icon, "TakedaLive - Picarto Live & FC2 Chat");
                let added = win::Shell_NotifyIconW(win::NIM_ADD, &nid) != 0;
                if !added {
                    log_warn!("Shell_NotifyIconW(NIM_ADD) returned false");
                } else {
                    log_info!("Tray icon initialized");
                }
                let _ = tx.send(Ok(hwnd as isize));

                let mut msg: win::Msg = zeroed();
                while win::GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    win::TranslateMessage(&msg);
                    win::DispatchMessageW(&msg);
                }
            })?;

        let hwnd_val = rx
            .recv()
            .map_err(|_| anyhow!("Tray thread exited before ready"))??;
        Ok(Arc::new(Self {
            hwnd: AtomicIsize::new(hwnd_val),
            ctx,
        }))
    }

    #[cfg(not(windows))]
    pub fn spawn<F>(_on_action: F) -> Result<Arc<Self>>
    where
        F: Fn(TrayAction) + Send + Sync + 'static,
    {
        Ok(Arc::new(Self {
            hwnd: AtomicIsize::new(0),
        }))
    }

    pub fn notify(&self, title: &str, body: &str) {
        #[cfg(windows)]
        {
            let hwnd = self.hwnd.load(Ordering::Relaxed) as win::Hwnd;
            if hwnd.is_null() {
                return;
            }
            if let Ok(mut g) = self.ctx.pending_notify.lock() {
                *g = Some((title.to_string(), body.to_string()));
            }
            unsafe {
                win::PostMessageW(hwnd, win::WM_TRAY_NOTIFY, 0, 0);
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (title, body);
        }
    }

    pub fn set_lang(&self, lang: &str) {
        #[cfg(windows)]
        {
            self.ctx
                .is_english
                .store(lang.eq_ignore_ascii_case("en"), Ordering::Relaxed);
        }
        #[cfg(not(windows))]
        {
            let _ = lang;
        }
    }

    pub fn set_always_on_top(&self, enabled: bool) {
        #[cfg(windows)]
        {
            self.ctx.always_on_top.store(enabled, Ordering::Relaxed);
        }
        #[cfg(not(windows))]
        {
            let _ = enabled;
        }
    }

    pub fn set_tooltip(&self, tip: &str) {
        #[cfg(windows)]
        {
            let hwnd = self.hwnd.load(Ordering::Relaxed) as win::Hwnd;
            if hwnd.is_null() {
                return;
            }
            if let Ok(mut g) = self.ctx.pending_tip.lock() {
                *g = tip.to_string();
            }
            unsafe {
                win::PostMessageW(hwnd, win::WM_TRAY_TIP, 0, 0);
            }
        }
        #[cfg(not(windows))]
        {
            let _ = tip;
        }
    }

    pub fn shutdown(&self) {
        #[cfg(windows)]
        {
            let hwnd = self.hwnd.swap(0, Ordering::Relaxed) as win::Hwnd;
            if hwnd.is_null() {
                return;
            }
            unsafe {
                win::PostMessageW(hwnd, win::WM_TRAY_QUIT, 0, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(all(windows, target_pointer_width = "64"))]
    fn notify_icon_data_x64_size() {
        assert_eq!(size_of::<win::NotifyIconDataW>(), 976);
    }

    #[test]
    fn utf16_copy_truncates_and_null_terminates() {
        let mut buf = [1u16; 6];
        copy_utf16_fixed(&mut buf, "abcdefghij");
        assert_eq!(buf[5], 0);
        let decoded = String::from_utf16(&buf[..5]).unwrap();
        assert_eq!(decoded, "abcde");

        copy_utf16_fixed(&mut buf, "hi");
        assert_eq!(buf[2], 0);
        let decoded_short = String::from_utf16(&buf[..2]).unwrap();
        assert_eq!(decoded_short, "hi");
    }
}
