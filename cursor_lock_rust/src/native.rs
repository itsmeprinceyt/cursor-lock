//! Safe wrappers around the Win32 calls used by Cursor Lock.
//!
//! Everything here replaces what the Python version did with pywin32, psutil
//! and ctypes. No extra runtime is needed.

use std::collections::{HashMap, HashSet};
use std::mem::size_of;

use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateRoundRectRgn, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, MonitorFromPoint, MonitorFromWindow, SetWindowRgn,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_VM_READ, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    ClipCursor, EnumWindows, GetCursorPos, GetForegroundWindow, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, SetCursorPos,
};

/// Virtual-key code for the `L` key.
pub const VK_L: i32 = 0x4C;
/// Virtual-key code for the `Caps Lock` key.
pub const VK_CAPITAL: i32 = 0x14;

/// A screen rectangle in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SysRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl SysRect {
    fn from_win(rect: RECT) -> Self {
        Self {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }

    pub fn width(self) -> i32 {
        self.right - self.left
    }

    pub fn height(self) -> i32 {
        self.bottom - self.top
    }

    pub fn area(self) -> i64 {
        self.width() as i64 * self.height() as i64
    }

    /// Area of the overlap between two rectangles (0 when they do not overlap).
    pub fn intersection_area(self, other: Self) -> i64 {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        let right = self.right.min(other.right);
        let bottom = self.bottom.min(other.bottom);
        if right <= left || bottom <= top {
            0
        } else {
            (right - left) as i64 * (bottom - top) as i64
        }
    }
}

// ============================================================
// CURSOR
// ============================================================

pub fn cursor_position() -> Option<(i32, i32)> {
    let mut point = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut point).ok()? };
    Some((point.x, point.y))
}

pub fn set_cursor_position(x: i32, y: i32) {
    unsafe {
        let _ = SetCursorPos(x, y);
    }
}

/// Confine the cursor to `rect`. Returns true on success.
pub fn clip_cursor(rect: SysRect) -> bool {
    let native = RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    unsafe { ClipCursor(Some(&native as *const RECT)).is_ok() }
}

/// Release the cursor clip. Safe to call at any time.
pub fn release_cursor_clip() {
    unsafe {
        let _ = ClipCursor(None);
    }
}

// ============================================================
// KEYBOARD (global hotkey polling)
// ============================================================

/// State of a key, no matter which window is focused:
/// `(down_now, pressed_since_last_poll)`.
///
/// The second value comes from the low bit of `GetAsyncKeyState`, which is set
/// when the key was pressed after the previous call. The hotkey poll uses it
/// to catch very short taps that start and end between two polls.
pub fn key_state(vk: i32) -> (bool, bool) {
    let state = unsafe { GetAsyncKeyState(vk) } as u16;
    (state & 0x8000 != 0, state & 0x0001 != 0)
}

/// True when Caps Lock is on and `L` is held (or was pressed since the
/// previous poll).
///
/// Caps Lock is a toggle key: turn it on, then press L. Pressing L again while
/// Caps Lock is still on triggers the hotkey again (lock / unlock).
pub fn hotkey_combo_seen() -> bool {
    let (l_down, l_pressed) = key_state(VK_L);
    // For toggle keys such as Caps Lock the high bit means "toggled on".
    let (caps_lock_on, _caps_pressed) = key_state(VK_CAPITAL);
    caps_lock_on && (l_down || l_pressed)
}

// ============================================================
// WINDOWS
// ============================================================

pub fn current_process_id() -> u32 {
    unsafe { GetCurrentProcessId() }
}

pub fn window_pid(hwnd: HWND) -> Option<u32> {
    let mut pid = 0u32;
    unsafe {
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    (pid != 0).then_some(pid)
}

pub fn foreground_window() -> Option<HWND> {
    let hwnd = unsafe { GetForegroundWindow() };
    (!hwnd.0.is_null()).then_some(hwnd)
}

pub fn is_window(hwnd: HWND) -> bool {
    unsafe { IsWindow(Some(hwnd)).as_bool() }
}

pub fn is_window_visible(hwnd: HWND) -> bool {
    unsafe { IsWindowVisible(hwnd).as_bool() }
}

pub fn is_iconic(hwnd: HWND) -> bool {
    unsafe { IsIconic(hwnd).as_bool() }
}

pub fn window_rect(hwnd: HWND) -> Option<SysRect> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect).ok()? };
    Some(SysRect::from_win(rect))
}

struct TargetSearch<'a> {
    pids: &'a [u32],
    best_by_pid: HashMap<u32, (i64, HWND)>,
}

unsafe extern "system" fn target_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let search = unsafe { &mut *(lparam.0 as *mut TargetSearch<'_>) };
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let Some(pid) = window_pid(hwnd) else {
            return BOOL(1);
        };
        if !search.pids.contains(&pid) {
            return BOOL(1);
        }
        // Minimised windows report a bogus off-screen rectangle.
        if IsIconic(hwnd).as_bool() {
            return BOOL(1);
        }
        let Some(rect) = window_rect(hwnd) else {
            return BOOL(1);
        };
        let area = rect.area();
        // Reject tiny helper / overlay windows (cursor helpers, tooltips...).
        if area < 200 * 200 {
            return BOOL(1);
        }
        match search.best_by_pid.get(&pid) {
            Some(&(best, _)) if best >= area => {}
            _ => {
                search.best_by_pid.insert(pid, (area, hwnd));
            }
        }
    }
    BOOL(1)
}

/// Return the HWND of the largest visible window owned by one of `pids`.
/// The main game window is always the biggest, so helper windows are ignored.
pub fn find_target_window(pids: &[u32]) -> Option<HWND> {
    if pids.is_empty() {
        return None;
    }
    let mut search = TargetSearch {
        pids,
        best_by_pid: HashMap::new(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(target_window_proc),
            LPARAM(&mut search as *mut TargetSearch<'_> as isize),
        );
    }
    search
        .best_by_pid
        .values()
        .max_by_key(|(area, _)| *area)
        .map(|(_, hwnd)| *hwnd)
}

struct VisibleSearch {
    seen: HashSet<u32>,
    pids: Vec<u32>,
}

unsafe extern "system" fn visible_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let search = unsafe { &mut *(lparam.0 as *mut VisibleSearch) };
    unsafe {
        if IsWindowVisible(hwnd).as_bool() {
            if let Some(pid) = window_pid(hwnd) {
                if search.seen.insert(pid) {
                    search.pids.push(pid);
                }
            }
        }
    }
    BOOL(1)
}

/// PIDs of all processes that own at least one visible top-level window.
pub fn visible_window_pids() -> Vec<u32> {
    let mut search = VisibleSearch {
        seen: HashSet::new(),
        pids: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(visible_window_proc),
            LPARAM(&mut search as *mut VisibleSearch as isize),
        );
    }
    search.pids
}

// ============================================================
// MONITORS
// ============================================================

fn monitor_rect(hmonitor: HMONITOR) -> Option<SysRect> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        rcMonitor: RECT::default(),
        rcWork: RECT::default(),
        dwFlags: 0,
    };
    let ok = unsafe { GetMonitorInfoW(hmonitor, &mut info) }.as_bool();
    ok.then(|| SysRect::from_win(info.rcMonitor))
}

unsafe extern "system" fn monitor_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _clip: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let monitors = unsafe { &mut *(lparam.0 as *mut Vec<SysRect>) };
    if let Some(rect) = monitor_rect(hmonitor) {
        monitors.push(rect);
    }
    BOOL(1)
}

pub fn get_monitors() -> Vec<SysRect> {
    let mut monitors: Vec<SysRect> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(monitor_proc),
            LPARAM(&mut monitors as *mut Vec<SysRect> as isize),
        );
    }
    monitors
}

/// The monitor a window lives on: the monitor with the largest overlap with
/// the window rectangle. This keeps multi-monitor games on the right screen
/// even when their window rectangle spans more than one monitor.
pub fn monitor_rect_from_window(hwnd: HWND) -> Option<SysRect> {
    let win = window_rect(hwnd)?;
    if win.width() <= 0 || win.height() <= 0 {
        return None;
    }

    let monitors = get_monitors();
    if monitors.is_empty() {
        return monitor_rect(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) });
    }

    let mut best: Option<SysRect> = None;
    let mut best_area = 0i64;
    for monitor in monitors {
        let area = win.intersection_area(monitor);
        if area > best_area {
            best_area = area;
            best = Some(monitor);
        }
    }
    if let Some(rect) = best {
        return Some(rect);
    }

    // No overlap at all (fully off-screen window): use the nearest monitor.
    let center = POINT {
        x: (win.left + win.right) / 2,
        y: (win.top + win.bottom) / 2,
    };
    monitor_rect(unsafe { MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST) })
}

// ============================================================
// PROCESSES
// ============================================================

fn utf16_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn process_name_from_handle(handle: HANDLE) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
    }
    let full = String::from_utf16_lossy(&buf[..len as usize]);
    let base = full
        .rsplit(|c| c == '\\' || c == '/')
        .next()
        .unwrap_or(&full);
    (!base.is_empty()).then(|| base.to_owned())
}

fn process_memory_from_handle(handle: HANDLE) -> Option<u64> {
    let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    counters.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    unsafe {
        GetProcessMemoryInfo(handle, &mut counters, counters.cb).ok()?;
    }
    Some(counters.WorkingSetSize as u64)
}

/// Executable base name and working-set memory (bytes) for a PID.
pub fn process_name_and_memory(pid: u32) -> Option<(String, u64)> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, false, pid)
            .or_else(|_| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid))
            .ok()?;
        let name = process_name_from_handle(handle);
        let memory = process_memory_from_handle(handle);
        let _ = CloseHandle(handle);
        Some((name?, memory.unwrap_or(0)))
    }
}

/// Executable base name for a PID.
pub fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let name = process_name_from_handle(handle);
        let _ = CloseHandle(handle);
        name
    }
}

/// Every PID whose executable has the same name (case-insensitive).
pub fn all_pids_by_name(name: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    let snapshot = match unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) } {
        Ok(handle) => handle,
        Err(_) => return pids,
    };

    let target = name.to_lowercase();
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

    unsafe {
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let exe = utf16_to_string(&entry.szExeFile);
                if exe.to_lowercase() == target {
                    pids.push(entry.th32ProcessID);
                }
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }

    pids
}

// ============================================================
// OWN WINDOW (rounded corners)
// ============================================================

struct OwnWindowSearch<'a> {
    pid: u32,
    title: &'a str,
    exact: Option<HWND>,
    fallback: Option<(i64, HWND)>,
}

unsafe extern "system" fn own_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let search = unsafe { &mut *(lparam.0 as *mut OwnWindowSearch<'_>) };
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || window_pid(hwnd) != Some(search.pid) {
            return BOOL(1);
        }
        let Some(rect) = window_rect(hwnd) else {
            return BOOL(1);
        };
        let area = rect.area();
        if area <= 0 {
            return BOOL(1);
        }
        if search.exact.is_none() {
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, &mut buf);
            if len > 0 && utf16_to_string(&buf[..len as usize]) == search.title {
                search.exact = Some(hwnd);
            }
        }
        if search.fallback.is_none_or(|(best, _)| area > best) {
            search.fallback = Some((area, hwnd));
        }
    }
    BOOL(1)
}

/// Clip this app's own window to a rounded rectangle (same look as the
/// rounded window region of the Python app).
pub fn apply_rounded_window_region(title: &str, radius: i32) -> bool {
    let mut search = OwnWindowSearch {
        pid: current_process_id(),
        title,
        exact: None,
        fallback: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(own_window_proc),
            LPARAM(&mut search as *mut OwnWindowSearch<'_> as isize),
        );
    }
    let Some(hwnd) = search.exact.or_else(|| search.fallback.map(|(_, h)| h)) else {
        return false;
    };
    let Some(rect) = window_rect(hwnd) else {
        return false;
    };
    let (w, h) = (rect.width(), rect.height());
    if w <= 0 || h <= 0 {
        return false;
    }
    unsafe {
        let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, radius * 2, radius * 2);
        if region.0.is_null() {
            return false;
        }
        SetWindowRgn(hwnd, Some(region), true) != 0
    }
}
