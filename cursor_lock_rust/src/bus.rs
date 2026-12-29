//! Thread-safe bridge between the background threads and the UI thread.

use std::sync::{Arc, Mutex};

use eframe::egui;

use crate::processes::ProcessEntry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Stopped,
    Waiting,
    Running,
}

#[derive(Debug)]
pub enum Event {
    /// Lock engine status changed (state + text for the status row).
    Status(StatusKind, String),
    /// Caps Lock + L locked the foreground program.
    HotkeyLocked(String),
    /// Caps Lock + L released the lock.
    HotkeyUnlocked,
    /// Fresh process list from the scanner thread.
    ProcessList(Vec<ProcessEntry>),
}

/// Queue of events for the UI thread. Posting an event also wakes egui, so
/// the window repaints even while it sits idle in the background.
pub struct Bus {
    queue: Mutex<Vec<Event>>,
    ctx: egui::Context,
}

impl Bus {
    pub fn new(ctx: &egui::Context) -> Arc<Self> {
        Arc::new(Self {
            queue: Mutex::new(Vec::new()),
            ctx: ctx.clone(),
        })
    }

    pub fn post(&self, event: Event) {
        let mut queue = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        queue.push(event);
        drop(queue);
        self.ctx.request_repaint();
    }

    pub fn drain(&self) -> Vec<Event> {
        let mut queue = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *queue)
    }
}
