//! Background lock engine.
//!
//! Owns the cursor clip and the global Caps Lock + L hotkey. It runs on its own
//! thread so the lock stays responsive even while the UI is hidden behind a
//! fullscreen game.
//!
//! Behaviour matches the Python worker:
//!   * while the target program is the foreground window, the cursor is
//!     clipped to the target monitor minus the safety border every tick,
//!   * as soon as another window becomes foreground, the clip is released
//!     and re-applied when the target comes back,
//!   * a stray cursor outside the rectangle is pulled back inside.
//!
//! Extra feature: polling Caps Lock + L (globally, no keyboard hook needed)
//! locks the program that owns the foreground window, or unlocks if enabled.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;

use crate::bus::{Bus, Event, StatusKind};
use crate::native::{self, SysRect};

/// Tick interval while the lock is engaged (same as the Python CHECK_INTERVAL).
const CHECK_INTERVAL_ENABLED: Duration = Duration::from_millis(1);
/// Slower tick while idle, still fast enough to catch the Caps Lock + L hotkey.
const CHECK_INTERVAL_DISABLED: Duration = Duration::from_millis(8);
/// How long a resolved game window is trusted before a full rescan.
const HWND_CACHE_TIME: Duration = Duration::from_secs(2);
/// Margin (px) used to pull a stray cursor back inside the lock rectangle.
const EMERGENCY_MARGIN: i32 = 5;

pub const DEFAULT_BORDER: i32 = 20;
pub const BORDER_MIN: i32 = 5;
pub const BORDER_MAX: i32 = 50;

#[derive(Debug)]
pub enum Command {
    Start { name: String, pids: Vec<u32> },
    Stop,
    SetBorder(i32),
    Shutdown,
}

/// Start the lock engine thread. The engine unlocks the cursor and exits when
/// it receives [`Command::Shutdown`] or when the UI end of the channel is gone.
pub fn spawn(bus: Arc<Bus>, commands: Receiver<Command>) {
    std::thread::Builder::new()
        .name("cursor-lock-engine".into())
        .spawn(move || Engine::new(bus).run(commands))
        .expect("failed to start the lock engine thread");
}

struct Engine {
    bus: Arc<Bus>,
    enabled: bool,
    target_name: String,
    target_pids: Vec<u32>,
    cursor_border: i32,
    cursor_locked: bool,
    current_rect: Option<SysRect>,
    last_foreground_state: Option<bool>,
    cached_hwnd: Option<HWND>,
    cached_hwnd_time: Option<Instant>,
    cached_rect: Option<(HWND, i32, SysRect)>,
    prev_hotkey: bool,
}

impl Engine {
    fn new(bus: Arc<Bus>) -> Self {
        Self {
            bus,
            enabled: false,
            target_name: String::new(),
            target_pids: Vec::new(),
            cursor_border: DEFAULT_BORDER,
            cursor_locked: false,
            current_rect: None,
            last_foreground_state: None,
            cached_hwnd: None,
            cached_hwnd_time: None,
            cached_rect: None,
            // Avoid a false trigger if the app starts with the hotkey active.
            prev_hotkey: native::hotkey_combo_seen(),
        }
    }

    fn run(mut self, commands: Receiver<Command>) {
        'main: loop {
            let timeout = if self.enabled {
                CHECK_INTERVAL_ENABLED
            } else {
                CHECK_INTERVAL_DISABLED
            };

            match commands.recv_timeout(timeout) {
                Ok(mut command) => loop {
                    if !self.handle_command(command) {
                        break 'main;
                    }
                    match commands.try_recv() {
                        Ok(next) => command = next,
                        Err(_) => break,
                    }
                },
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break 'main,
            }

            self.poll_hotkey();
            self.tick();
        }

        // Always leave the cursor free when the engine stops.
        self.stop();
    }

    /// Returns false when the engine must shut down.
    fn handle_command(&mut self, command: Command) -> bool {
        match command {
            Command::Start { name, pids } => {
                if !self.enabled && !pids.is_empty() {
                    self.target_name = name;
                    self.target_pids = pids;
                    self.invalidate_window_cache();
                    self.enabled = true;
                    self.last_foreground_state = None;
                    self.bus.post(Event::Status(
                        StatusKind::Waiting,
                        format!("Running — waiting for {}", self.target_name),
                    ));
                }
            }
            Command::Stop => self.stop(),
            Command::SetBorder(value) => {
                self.cursor_border = value.clamp(BORDER_MIN, BORDER_MAX);
            }
            Command::Shutdown => return false,
        }
        true
    }

    fn stop(&mut self) {
        self.enabled = false;
        self.last_foreground_state = None;
        self.unlock_cursor();
        self.target_pids.clear();
        self.target_name.clear();
        self.invalidate_window_cache();
    }

    // ------------------------------------------------------------
    // GLOBAL HOTKEY: Caps Lock + L
    // ------------------------------------------------------------

    fn poll_hotkey(&mut self) {
        let combo = native::hotkey_combo_seen();
        let pressed = combo && !self.prev_hotkey;
        self.prev_hotkey = combo;
        if !pressed {
            return;
        }

        if self.enabled {
            // Pressing L again: release the lock and go back to the program list.
            self.stop();
            self.bus.post(Event::HotkeyUnlocked);
            return;
        }

        // Caps Lock on + L: lock the program that owns the foreground window.
        let Some(hwnd) = native::foreground_window() else {
            return;
        };
        let Some(pid) = native::window_pid(hwnd) else {
            return;
        };
        // Never lock Cursor Lock itself.
        if pid == native::current_process_id() {
            return;
        }
        let Some(name) = native::process_name(pid) else {
            return;
        };

        let mut pids = native::all_pids_by_name(&name);
        if pids.is_empty() {
            pids.push(pid);
        }

        self.target_name = name.clone();
        self.target_pids = pids;
        self.invalidate_window_cache();
        self.enabled = true;
        self.last_foreground_state = None;
        self.bus.post(Event::HotkeyLocked(name));
        // `tick` runs right after this, so the lock engages on this iteration.
    }

    // ------------------------------------------------------------
    // LOCK TICK
    // ------------------------------------------------------------

    fn tick(&mut self) {
        if !self.enabled {
            if self.cursor_locked {
                self.unlock_cursor();
            }
            return;
        }

        if self.is_target_foreground() {
            if let Some(rect) = self.build_safe_rect() {
                self.force_clip(rect);
                self.emergency_cursor_recovery();
            }

            if self.last_foreground_state != Some(true) {
                self.bus.post(Event::Status(
                    StatusKind::Running,
                    format!("{} focused — HARD LOCK ACTIVE", self.target_name),
                ));
            }
            self.last_foreground_state = Some(true);
        } else {
            if self.cursor_locked {
                self.unlock_cursor();
            }

            if self.last_foreground_state != Some(false) {
                self.bus.post(Event::Status(
                    StatusKind::Waiting,
                    format!("Running — waiting for {}", self.target_name),
                ));
            }
            self.last_foreground_state = Some(false);
        }
    }

    fn is_target_foreground(&self) -> bool {
        let Some(hwnd) = native::foreground_window() else {
            return false;
        };
        let Some(pid) = native::window_pid(hwnd) else {
            return false;
        };
        self.target_pids.contains(&pid)
    }

    // ------------------------------------------------------------
    // WINDOW / RECT CACHES
    // ------------------------------------------------------------

    fn invalidate_window_cache(&mut self) {
        self.cached_hwnd = None;
        self.cached_hwnd_time = None;
        self.cached_rect = None;
    }

    /// A stable HWND for the current target. A still-valid cached HWND is
    /// kept, so a transient helper window can never swap the monitor.
    fn get_target_hwnd(&mut self) -> Option<HWND> {
        if let Some(hwnd) = self.cached_hwnd {
            if native::is_window(hwnd)
                && native::is_window_visible(hwnd)
                && !native::is_iconic(hwnd)
            {
                if let Some(pid) = native::window_pid(hwnd) {
                    if self.target_pids.contains(&pid) {
                        return Some(hwnd);
                    }
                }
            }
        }

        let now = Instant::now();
        if let (Some(hwnd), Some(cached_at)) = (self.cached_hwnd, self.cached_hwnd_time) {
            if now.duration_since(cached_at) < HWND_CACHE_TIME {
                return Some(hwnd);
            }
        }

        let found = native::find_target_window(&self.target_pids);
        self.cached_hwnd = found;
        self.cached_hwnd_time = Some(now);
        found
    }

    /// The lock rectangle: the target's monitor, shrunk by the safety border
    /// on every side.
    fn build_safe_rect(&mut self) -> Option<SysRect> {
        let hwnd = self.get_target_hwnd()?;

        if let Some((cached_hwnd, cached_border, rect)) = self.cached_rect {
            if cached_hwnd == hwnd && cached_border == self.cursor_border {
                return Some(rect);
            }
        }

        let monitor = native::monitor_rect_from_window(hwnd)?;
        let border = self.cursor_border;
        let rect = SysRect {
            left: monitor.left + border,
            top: monitor.top + border,
            right: monitor.right - border,
            bottom: monitor.bottom - border,
        };
        if rect.right <= rect.left || rect.bottom <= rect.top {
            return None;
        }

        self.cached_rect = Some((hwnd, border, rect));
        Some(rect)
    }

    // ------------------------------------------------------------
    // CLIPPING
    // ------------------------------------------------------------

    fn force_clip(&mut self, rect: SysRect) {
        if native::clip_cursor(rect) {
            self.cursor_locked = true;
            self.current_rect = Some(rect);
        }
    }

    fn unlock_cursor(&mut self) {
        native::release_cursor_clip();
        self.cursor_locked = false;
        self.current_rect = None;
    }

    /// Safety net: if the cursor somehow sits outside the lock rectangle,
    /// move it back inside (5 px margin), exactly like the Python version.
    fn emergency_cursor_recovery(&self) {
        if !self.cursor_locked {
            return;
        }
        let Some(rect) = self.current_rect else {
            return;
        };
        let Some((x, y)) = native::cursor_position() else {
            return;
        };
        if x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom {
            return;
        }

        let new_x = x
            .max(rect.left + EMERGENCY_MARGIN)
            .min(rect.right - EMERGENCY_MARGIN - 1);
        let new_y = y
            .max(rect.top + EMERGENCY_MARGIN)
            .min(rect.bottom - EMERGENCY_MARGIN - 1);
        native::set_cursor_position(new_x, new_y);
    }
}
