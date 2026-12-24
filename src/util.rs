use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024; // 2 MB

struct LogState {
    file: File,
    path: PathBuf,
    bytes_written: u64,
}

static LOG_FILE: OnceLock<Mutex<LogState>> = OnceLock::new();
static SEQ: AtomicU64 = AtomicU64::new(1);

#[repr(C)]
#[derive(Default, Copy, Clone)]
struct SystemTimeWin {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[repr(C)]
#[derive(Default, Copy, Clone)]
struct FileTimeWin {
    low: u32,
    high: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
    fn FileTimeToLocalFileTime(lp_file_time: *const FileTimeWin, lp_local: *mut FileTimeWin) -> i32;
    fn FileTimeToSystemTime(lp_file_time: *const FileTimeWin, lp_sys: *mut SystemTimeWin) -> i32;
}

fn local_now() -> SystemTimeWin {
    let mut st = SystemTimeWin::default();
    unsafe { GetLocalTime(&mut st) };
    st
}

fn unix_secs_to_local_st(secs: i64) -> SystemTimeWin {
    // 11644473600 seconds between 1601-01-01 (FILETIME epoch) and 1970-01-01 (Unix epoch)
    let ticks = (secs.saturating_add(11_644_473_600)).max(0) as u64 * 10_000_000;
    let ft = FileTimeWin {
        low: (ticks & 0xFFFF_FFFF) as u32,
        high: (ticks >> 32) as u32,
    };
    let mut local_ft = FileTimeWin::default();
    let mut st = SystemTimeWin::default();
    unsafe {
        if FileTimeToLocalFileTime(&ft, &mut local_ft) != 0
            && FileTimeToSystemTime(&local_ft, &mut st) != 0
        {
            return st;
        }
    }
    local_now()
}

pub fn now_hms() -> String {
    let st = local_now();
    format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second)
}

pub fn now_ymd_hms() -> String {
    let st = local_now();
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    )
}

pub fn now_ymd() -> String {
    let st = local_now();
    format!("{:04}{:02}{:02}", st.year, st.month, st.day)
}

pub fn now_ymd_dash() -> String {
    let st = local_now();
    format!("{:04}-{:02}-{:02}", st.year, st.month, st.day)
}

pub fn now_filename_ts() -> String {
    let st = local_now();
    format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    )
}

pub fn unix_secs_to_local_hms(secs: i64) -> String {
    let st = unix_secs_to_local_st(secs);
    format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second)
}

pub fn system_time_to_local_ymd_hms(t: SystemTime) -> String {
    let secs = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let st = unix_secs_to_local_st(secs);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    )
}

pub fn next_id() -> String {
    SEQ.fetch_add(1, Ordering::Relaxed).to_string()
}

fn rotate_log_if_needed(state: &mut LogState, incoming_len: u64, max_bytes: u64) {
    if state.bytes_written.saturating_add(incoming_len) <= max_bytes {
        return;
    }
    let _ = state.file.flush();
    let backup = state.path.with_extension("log.1");
    let _ = std::fs::remove_file(&backup);
    // On Windows an open file handle cannot always be renamed, so replace the inner file handle first.
    if let Ok(tmp_file) = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(std::env::temp_dir().join("takedalive_log_rot_null"))
    {
        let old = std::mem::replace(&mut state.file, tmp_file);
        drop(old);
    }
    let _ = std::fs::rename(&state.path, &backup);
    if let Ok(fresh) = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&state.path)
    {
        state.file = fresh;
        state.bytes_written = 0;
    }
}

pub fn init_logging(base_dir: &Path, headless: bool) {
    if !headless {
        let log_path = base_dir.join("takedalive.log");
        if let Ok(file) = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&log_path)
        {
            let _ = LOG_FILE.set(Mutex::new(LogState {
                file,
                path: log_path,
                bytes_written: 0,
            }));
        }
    }
}

pub fn log_line(level: &str, msg: &str) {
    let line = format!("{} {:<5} {}\n", now_ymd_hms(), level, msg);
    if let Some(lock) = LOG_FILE.get() {
        if let Ok(mut state) = lock.lock() {
            let bytes = line.as_bytes();
            rotate_log_if_needed(&mut state, bytes.len() as u64, MAX_LOG_BYTES);
            if state.file.write_all(bytes).is_ok() {
                state.bytes_written = state.bytes_written.saturating_add(bytes.len() as u64);
                let _ = state.file.flush();
            }
            return;
        }
    }
    let _ = std::io::stderr().write_all(line.as_bytes());
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        $crate::util::log_line("INFO", &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        $crate::util::log_line("WARN", &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        $crate::util::log_line("ERROR", &format!($($arg)*))
    };
}

/// Create a std::process::Command configured with CREATE_NO_WINDOW (0x08000000) on Windows
/// so GUI-subsystem processes never flash transient console windows.
pub fn hidden_cmd(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_rotation_creates_backup_and_resets() {
        let dir = std::env::temp_dir().join(format!("takedalive_logrot_{}", next_id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("takedalive.log");
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        let first = b"0123456789abcdef\n";
        f.write_all(first).unwrap();
        f.flush().unwrap();

        let mut state = LogState {
            file: f,
            path: path.clone(),
            bytes_written: first.len() as u64,
        };
        let second = b"new log entry\n";
        rotate_log_if_needed(&mut state, second.len() as u64, 24);
        state.file.write_all(second).unwrap();
        state.file.flush().unwrap();
        state.bytes_written += second.len() as u64;

        let backup = dir.join("takedalive.log.1");
        assert!(backup.is_file());
        assert_eq!(std::fs::read(&backup).unwrap(), first);
        assert_eq!(std::fs::read(&path).unwrap(), second);
        assert_eq!(state.bytes_written, second.len() as u64);

        drop(state);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
