//! Cursor Lock (Rust) — keeps the mouse cursor inside the monitor of the
//! game you are playing. Same features and look as the Python version, plus
//! the global Caps Lock + L hotkey that locks/unlocks the focused program.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bus;
mod engine;
mod native;
mod processes;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Cursor Lock")
            .with_inner_size(egui::vec2(theme::WIN_W, theme::WIN_H))
            .with_resizable(false)
            .with_decorations(false)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_taskbar(true),
        ..Default::default()
    };

    eframe::run_native(
        "Cursor Lock",
        options,
        Box::new(|cc| Ok(Box::new(app::CursorLockApp::new(cc)) as Box<dyn eframe::App>)),
    )
}
