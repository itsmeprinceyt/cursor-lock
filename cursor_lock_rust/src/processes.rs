//! Process list scanning, grouped by program name and sorted by memory.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::bus::{Bus, Event};
use crate::native;

/// The list refreshes every 10 seconds while it is visible.
pub const LIST_REFRESH_INTERVAL: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessEntry {
    pub name: String,
    /// Total working-set memory of all PIDs of this program, in bytes.
    pub rss: u64,
    pub pids: Vec<u32>,
}

/// Programs that own a visible window, grouped by name (case-insensitive)
/// and sorted by memory, largest first.
pub fn scan_processes() -> Vec<ProcessEntry> {
    let pids = native::visible_window_pids();
    if pids.is_empty() {
        return Vec::new();
    }

    let mut entries: Vec<ProcessEntry> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();

    for pid in pids {
        let Some((name, rss)) = native::process_name_and_memory(pid) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }

        let key = name.to_lowercase();
        match index.get(&key) {
            Some(&i) => {
                let entry = &mut entries[i];
                entry.rss += rss;
                if !entry.pids.contains(&pid) {
                    entry.pids.push(pid);
                }
            }
            None => {
                index.insert(key, entries.len());
                entries.push(ProcessEntry {
                    name,
                    rss,
                    pids: vec![pid],
                });
            }
        }
    }

    entries.sort_by(|a, b| b.rss.cmp(&a.rss));
    entries
}

/// All PIDs whose executable name matches `name` (case-insensitive).
pub fn find_pids_by_name(name: &str) -> Vec<u32> {
    native::all_pids_by_name(name)
}

/// Start the list refresh thread. It scans immediately, then every 10 s, and
/// also right away whenever the UI sends on `wake` (for example after STOP).
pub fn spawn_scanner(bus: Arc<Bus>, list_visible: Arc<AtomicBool>, wake: Receiver<()>) {
    std::thread::Builder::new()
        .name("process-scanner".into())
        .spawn(move || scanner_loop(bus, list_visible, wake))
        .expect("failed to start the process scanner thread");
}

fn scanner_loop(bus: Arc<Bus>, list_visible: Arc<AtomicBool>, wake: Receiver<()>) {
    loop {
        if list_visible.load(Ordering::Relaxed) {
            let entries = scan_processes();
            if list_visible.load(Ordering::Relaxed) {
                bus.post(Event::ProcessList(entries));
            }
        }

        // Wait for the refresh interval or a wake-up from the UI.
        let deadline = Instant::now() + LIST_REFRESH_INTERVAL;
        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            match wake.recv_timeout(deadline - now) {
                Ok(()) => break,
                Err(RecvTimeoutError::Timeout) => break,
                // The UI is gone: stop the thread.
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}
