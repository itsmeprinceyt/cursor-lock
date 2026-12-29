//! The egui UI: process list, lock panel, safety border slider and status.
//!
//! The window is a fixed 520 x 780 borderless window (same layout as the
//! Python Tk version). Every widget is drawn with egui's painter so the look
//! matches the original stone / black / dark gray theme.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Id, OpenUrl, Painter, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Vec2, ViewportCommand,
};

use crate::bus::{Bus, Event, StatusKind};
use crate::engine::{self, BORDER_MAX, BORDER_MIN, Command, DEFAULT_BORDER};
use crate::native;
use crate::processes::{self, ProcessEntry};
use crate::theme::*;

const CLOSE_BTN_SIZE: f32 = 26.0;
const LIST_INNER_PAD: f32 = 6.0;
const LIST_HEAD_H: f32 = 24.0;
const ROW_H: f32 = 32.0;
const VISIBLE_ROWS: usize = 8;
const SCROLLBAR_W: f32 = 8.0;

const LIST_AREA_X: f32 = CARD_X + 15.0; // 35
const LIST_AREA_W: f32 = CARD_W - 30.0; // 450
const LIST_AREA_Y: f32 = LIST_CARD_Y + 55.0; // 151
const LIST_AREA_H: f32 = 291.0; // bottom edge at y = 442
const ROWS_X: f32 = LIST_AREA_X + 8.0; // 43
const ROWS_W: f32 = LIST_AREA_W - 24.0; // 426, leaves room for the scrollbar
const HEAD_Y: f32 = LIST_AREA_Y + LIST_INNER_PAD; // 157
const ROWS_Y: f32 = HEAD_Y + LIST_HEAD_H; // 181
const ROWS_VIEW_H: f32 = VISIBLE_ROWS as f32 * ROW_H; // 256
const SCROLLBAR_X: f32 = LIST_AREA_X + LIST_AREA_W - 12.0; // 473

const SLIDER_X: f32 = CARD_X + 11.0; // 31
const SLIDER_W: f32 = CARD_W - 22.0; // 458
const SLIDER_Y: f32 = BORDER_CARD_Y + 38.0; // 504
const SLIDER_H: f32 = 48.0;
const SLIDER_PAD: f32 = 14.0;

const WEBSITE_URL: &str = "https://www.itsmeprince.com";

#[derive(Clone, Copy)]
struct ScrollDrag {
    pointer_y: f32,
    start_scroll: f32,
}

struct ButtonStyle {
    bg: Color32,
    hover: Color32,
    fg: Color32,
}

pub struct CursorLockApp {
    bus: Arc<Bus>,
    commands: Sender<Command>,
    scanner_wake: Sender<()>,
    list_visible: Arc<AtomicBool>,
    fonts: Fonts,

    enabled: bool,
    target_name: String,
    status_kind: StatusKind,
    status_text: String,

    entries: Vec<ProcessEntry>,
    selected: Option<String>,
    scroll: f32,
    scroll_drag: Option<ScrollDrag>,

    border: i32,
    /// Frames left to apply the native rounded window region after startup.
    region_frames_left: u8,
}

impl CursorLockApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let fonts = Fonts::load(ctx);
        let bus = Bus::new(ctx);

        let list_visible = Arc::new(AtomicBool::new(true));

        let (commands, command_rx) = std::sync::mpsc::channel();
        engine::spawn(bus.clone(), command_rx);

        let (scanner_wake, wake_rx) = std::sync::mpsc::channel();
        processes::spawn_scanner(bus.clone(), list_visible.clone(), wake_rx);

        Self {
            bus,
            commands,
            scanner_wake,
            list_visible,
            fonts,
            enabled: false,
            target_name: String::new(),
            status_kind: StatusKind::Stopped,
            status_text: "Stopped — select a program".to_owned(),
            entries: Vec::new(),
            selected: None,
            scroll: 0.0,
            scroll_drag: None,
            border: DEFAULT_BORDER,
            region_frames_left: 5,
        }
    }

    // ------------------------------------------------------------
    // STATE CHANGES
    // ------------------------------------------------------------

    fn apply_event(&mut self, event: Event) {
        match event {
            Event::Status(kind, text) => {
                self.status_kind = kind;
                self.status_text = text;
            }
            Event::HotkeyLocked(name) => {
                // Caps Lock + L selected the focused program for us.
                self.enabled = true;
                self.target_name = name;
                self.list_visible.store(false, Ordering::Relaxed);
                self.status_kind = StatusKind::Waiting;
                self.status_text = format!("Running — waiting for {}", self.target_name);
                self.scroll_drag = None;
            }
            Event::HotkeyUnlocked => {
                self.reset_to_stopped();
                let _ = self.scanner_wake.send(());
            }
            Event::ProcessList(entries) => {
                // Ignore late scans that arrive while the list is hidden.
                if self.enabled {
                    return;
                }
                self.entries = entries;
                if let Some(selected) = &self.selected {
                    if !self.entries.iter().any(|entry| &entry.name == selected) {
                        self.selected = None;
                    }
                }
            }
        }
    }

    fn reset_to_stopped(&mut self) {
        self.enabled = false;
        self.target_name.clear();
        self.list_visible.store(true, Ordering::Relaxed);
        self.status_kind = StatusKind::Stopped;
        self.status_text = "Stopped — select a program".to_owned();
        self.scroll_drag = None;
    }

    fn start_lock(&mut self) {
        if self.enabled {
            return;
        }

        let Some(name) = self.selected.clone() else {
            self.set_status(StatusKind::Stopped, "Select a program from the list first");
            return;
        };

        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else {
            self.set_status(
                StatusKind::Stopped,
                "List refreshing — try again in a moment",
            );
            return;
        };

        let mut pids = processes::find_pids_by_name(&name);
        if pids.is_empty() {
            pids = entry.pids.clone();
        }
        if pids.is_empty() {
            self.set_status(StatusKind::Stopped, "Could not resolve that program");
            return;
        }

        self.target_name = name;
        self.enabled = true;
        self.list_visible.store(false, Ordering::Relaxed);
        self.scroll_drag = None;
        self.status_kind = StatusKind::Waiting;
        self.status_text = format!("Running — waiting for {}", self.target_name);

        let _ = self.commands.send(Command::Start {
            name: self.target_name.clone(),
            pids,
        });
    }

    fn stop_lock(&mut self) {
        if !self.enabled {
            return;
        }
        let _ = self.commands.send(Command::Stop);
        self.reset_to_stopped();
        // Refresh the list right away, like refresh_event.set() in Python.
        let _ = self.scanner_wake.send(());
    }

    fn exit_program(&mut self, ctx: &egui::Context) {
        let _ = self.commands.send(Command::Shutdown);
        native::release_cursor_clip();
        self.list_visible.store(false, Ordering::Relaxed);
        let _ = self.scanner_wake.send(());
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn set_status(&mut self, kind: StatusKind, text: &str) {
        self.status_kind = kind;
        self.status_text = text.to_owned();
    }

    // ------------------------------------------------------------
    // TOP BAR + TITLE
    // ------------------------------------------------------------

    /// Returns true when the close (X) button was clicked.
    fn drag_bar(&self, ui: &egui::Ui, painter: &Painter, origin: Pos2) -> bool {
        let close = rect_at(
            origin,
            WIN_W - 8.0 - CLOSE_BTN_SIZE,
            4.0,
            CLOSE_BTN_SIZE,
            CLOSE_BTN_SIZE,
        );
        // The draggable part of the bar stops before the close button.
        let drag = Rect::from_min_max(
            origin,
            egui::pos2(origin.x + WIN_W, origin.y + DRAG_H),
        );
        let drag = Rect::from_min_max(
            drag.min,
            egui::pos2(close.left() - 2.0, drag.max.y),
        );

        let response = ui.interact(drag, Id::unique("drag_bar"), Sense::click_and_drag());
        if response.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let _ = response.on_hover_cursor(CursorIcon::Grab);

        let close_response = ui
            .interact(close, Id::unique("close_button"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let hovered = close_response.hovered();
        if hovered {
            painter.rect_filled(close, 6.0, CLOSE_HOVER_BG);
        }
        let color = if hovered { CLOSE_HOVER_FG } else { FG_MUTED };
        let pad = 8.0;
        painter.line_segment(
            [
                close.left_top() + Vec2::splat(pad),
                close.right_bottom() - Vec2::splat(pad),
            ],
            Stroke::new(2.0, color),
        );
        painter.line_segment(
            [
                egui::pos2(close.right() - pad, close.top() + pad),
                egui::pos2(close.left() + pad, close.bottom() - pad),
            ],
            Stroke::new(2.0, color),
        );

        close_response.clicked()
    }

    fn title_block(&self, ui: &egui::Ui, painter: &Painter, origin: Pos2, ctx: &egui::Context) {
        let block = rect_at(origin, 20.0, DRAG_H, WIN_W - 40.0, 60.0);
        let response = ui
            .interact(block, Id::unique("title_block"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let hovered = response.hovered();

        let title_color = if hovered { ACCENT } else { FG_PRIMARY };
        let subtitle_color = if hovered { ACCENT } else { FG_SECONDARY };

        painter.text(
            egui::pos2(origin.x + 24.0, origin.y + DRAG_H + 1.0),
            Align2::LEFT_TOP,
            "Cursor Lock",
            self.fonts.bold(28.0),
            title_color,
        );
        painter.text(
            egui::pos2(origin.x + 24.0, origin.y + DRAG_H + 41.0),
            Align2::LEFT_TOP,
            "by @itsmeprinceyt",
            self.fonts.regular(13.0),
            subtitle_color,
        );

        if response.clicked() {
            ctx.open_url(OpenUrl::new_tab(WEBSITE_URL));
        }
    }

    // ------------------------------------------------------------
    // LIST CARD (process list OR locked panel)
    // ------------------------------------------------------------

    fn list_card(&mut self, ui: &egui::Ui, painter: &Painter, origin: Pos2) {
        let card = rect_at(origin, CARD_X, LIST_CARD_Y, CARD_W, LIST_CARD_H);
        draw_card(painter, card);

        painter.text(
            egui::pos2(origin.x + CARD_X + 17.0, origin.y + LIST_CARD_Y + 13.0),
            Align2::LEFT_TOP,
            "Running Programs",
            self.fonts.semibold(15.0),
            FG_PRIMARY,
        );
        painter.text(
            egui::pos2(origin.x + CARD_X + 17.0, origin.y + LIST_CARD_Y + 37.0),
            Align2::LEFT_TOP,
            "sorted by RAM · refreshes every 10s",
            self.fonts.regular(11.0),
            FG_MUTED,
        );

        if self.enabled {
            self.locked_panel(painter, origin);
        } else {
            self.process_list(ui, painter, origin);
        }
    }

    fn process_list(&mut self, ui: &egui::Ui, painter: &Painter, origin: Pos2) {
        let area = rect_at(origin, LIST_AREA_X, LIST_AREA_Y, LIST_AREA_W, LIST_AREA_H);
        painter.rect_filled(area, 6.0, BG_INPUT);

        // ---- column headings ----
        let head = rect_at(origin, ROWS_X, HEAD_Y, ROWS_W, LIST_HEAD_H);
        painter.rect_filled(head, 3.0, BG_CARD);
        let head_cy = head.center().y;
        painter.text(
            egui::pos2(head.left() + 8.0, head_cy),
            Align2::LEFT_CENTER,
            "Process",
            self.fonts.semibold(12.0),
            FG_SECONDARY,
        );
        painter.text(
            egui::pos2(head.right() - 8.0, head_cy),
            Align2::RIGHT_CENTER,
            "Memory",
            self.fonts.semibold(12.0),
            FG_SECONDARY,
        );

        // ---- scroll metrics ----
        let viewport = rect_at(origin, ROWS_X, ROWS_Y, ROWS_W, ROWS_VIEW_H);
        let content_h = self.entries.len() as f32 * ROW_H;
        let max_scroll = (content_h - ROWS_VIEW_H).max(0.0);

        let pointer = ui.input(|i| i.pointer.latest_pos());
        if pointer.is_some_and(|p| area.contains(p)) && max_scroll > 0.0 {
            let delta = ui.input(|i| i.smooth_scroll_delta);
            if delta.y != 0.0 {
                self.scroll = (self.scroll - delta.y).clamp(0.0, max_scroll);
            }
        }
        self.scroll = self.scroll.clamp(0.0, max_scroll);
        let scroll = self.scroll;

        // ---- rows ----
        let clip = painter.with_clip_rect(viewport);
        let name_font = self.fonts.regular(13.5);
        let memory_font = self.fonts.regular(13.5);

        if self.entries.is_empty() {
            painter.text(
                viewport.center(),
                Align2::CENTER_CENTER,
                "Scanning running programs…",
                self.fonts.regular(12.0),
                FG_MUTED,
            );
        }

        let mut clicked_name: Option<String> = None;
        let mut activate = false;

        let first_row = (scroll / ROW_H).floor() as usize;
        for (index, entry) in self.entries.iter().enumerate().skip(first_row) {
            let top = viewport.top() + index as f32 * ROW_H - scroll;
            if top >= viewport.bottom() {
                break;
            }
            let row = Rect::from_min_size(
                egui::pos2(viewport.left(), top),
                Vec2::new(viewport.width(), ROW_H),
            );
            let hit = row.intersect(viewport);
            if hit.height() <= 1.0 {
                continue;
            }

            let selected = self.selected.as_deref() == Some(entry.name.as_str());
            let response = ui
                .interact(hit, Id::unique(("process_row", index)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);

            if selected {
                clip.rect_filled(row, 0.0, SELECT_BG);
            } else if response.hovered() {
                clip.rect_filled(row, 0.0, BG_HOVER);
            }

            let cy = row.center().y;
            let name = ellipsize(&clip, &entry.name, &name_font, viewport.width() - 112.0, FG_PRIMARY);
            clip.text(
                egui::pos2(row.left() + 8.0, cy),
                Align2::LEFT_CENTER,
                name,
                name_font.clone(),
                FG_PRIMARY,
            );
            clip.text(
                egui::pos2(row.right() - 8.0, cy),
                Align2::RIGHT_CENTER,
                format_mb(entry.rss),
                memory_font.clone(),
                FG_PRIMARY,
            );

            if response.double_clicked() {
                clicked_name = Some(entry.name.clone());
                activate = true;
            } else if response.clicked() {
                clicked_name = Some(entry.name.clone());
            }
        }

        if let Some(name) = clicked_name {
            self.selected = Some(name);
        }
        if activate {
            self.start_lock();
        }

        // ---- thin scrollbar ----
        self.scrollbar(ui, painter, origin, content_h, max_scroll);
    }

    fn scrollbar(
        &mut self,
        ui: &egui::Ui,
        painter: &Painter,
        origin: Pos2,
        content_h: f32,
        max_scroll: f32,
    ) {
        if max_scroll <= 0.0 || content_h <= 0.0 {
            self.scroll_drag = None;
            return;
        }

        let track = Rect::from_min_max(
            egui::pos2(origin.x + SCROLLBAR_X, origin.y + HEAD_Y),
            egui::pos2(
                origin.x + SCROLLBAR_X + SCROLLBAR_W,
                origin.y + ROWS_Y + ROWS_VIEW_H,
            ),
        );
        painter.rect_filled(track, 4.0, SCROLL_TRACK);
        let track_h = track.height();
        let thumb_bounds = |scroll: f32| -> (f32, f32) {
            let mut top = (scroll / content_h) * track_h;
            let mut bottom = ((scroll + ROWS_VIEW_H) / content_h) * track_h;
            const MIN_THUMB: f32 = 28.0;
            if bottom - top < MIN_THUMB {
                bottom = (top + MIN_THUMB).min(track_h);
                top = (bottom - MIN_THUMB).max(0.0);
            }
            (top, bottom)
        };

        let pointer = ui.input(|i| i.pointer.latest_pos());
        let pressed = ui.input(|i| i.pointer.primary_pressed());
        let down = ui.input(|i| i.pointer.primary_down());

        let (top, bottom) = thumb_bounds(self.scroll);
        let thumb = Rect::from_min_max(
            egui::pos2(track.left(), track.top() + top),
            egui::pos2(track.right(), track.top() + bottom),
        );

        if pressed {
            if let Some(p) = pointer {
                if track.contains(p) {
                    if thumb.contains(p) {
                        // Start dragging the thumb.
                        self.scroll_drag = Some(ScrollDrag {
                            pointer_y: p.y,
                            start_scroll: self.scroll,
                        });
                    } else {
                        // Click on the track: jump to that position.
                        let frac = ((p.y - track.top()) / track_h).clamp(0.0, 1.0);
                        self.scroll = (frac * content_h).clamp(0.0, max_scroll);
                    }
                }
            }
        }

        if !down {
            self.scroll_drag = None;
        } else if let Some(drag) = self.scroll_drag {
            if let Some(p) = pointer {
                let delta = p.y - drag.pointer_y;
                self.scroll = (drag.start_scroll + delta * (content_h / track_h)).clamp(0.0, max_scroll);
            }
        }

        // Redraw the thumb at its final position.
        let (top, bottom) = thumb_bounds(self.scroll);
        let thumb = Rect::from_min_max(
            egui::pos2(track.left(), track.top() + top),
            egui::pos2(track.right(), track.top() + bottom),
        );
        let active = self.scroll_drag.is_some() || pointer.is_some_and(|p| thumb.contains(p));
        let color = if active { SCROLL_HOVER } else { SCROLL_THUMB };
        painter.rect_filled(thumb, 4.0, color);
    }

    fn locked_panel(&self, painter: &Painter, origin: Pos2) {
        let cx = origin.x + WIN_W / 2.0;

        draw_lock_icon(painter, egui::pos2(cx, origin.y + 231.0));

        painter.text(
            egui::pos2(cx, origin.y + 270.0),
            Align2::CENTER_TOP,
            "Currently locked to",
            self.fonts.regular(12.0),
            FG_MUTED,
        );

        let name_font = self.fonts.semibold(20.0);
        let name = ellipsize(painter, &self.target_name, &name_font, CARD_W - 48.0, FG_PRIMARY);
        painter.text(
            egui::pos2(cx, origin.y + 289.0),
            Align2::CENTER_TOP,
            name,
            name_font,
            FG_PRIMARY,
        );

        painter.text(
            egui::pos2(cx, origin.y + 326.0),
            Align2::CENTER_TOP,
            "The cursor is confined to this program's monitor.",
            self.fonts.regular(12.0),
            FG_SECONDARY,
        );
        painter.text(
            egui::pos2(cx, origin.y + 343.0),
            Align2::CENTER_TOP,
            "Press STOP to release the cursor and pick another program.",
            self.fonts.regular(12.0),
            FG_SECONDARY,
        );
    }

    // ------------------------------------------------------------
    // SAFETY BORDER CARD
    // ------------------------------------------------------------

    fn border_card(&mut self, ui: &egui::Ui, painter: &Painter, origin: Pos2) {
        let card = rect_at(origin, CARD_X, BORDER_CARD_Y, CARD_W, BORDER_CARD_H);
        draw_card(painter, card);

        let top_y = origin.y + BORDER_CARD_Y + 13.0;
        painter.text(
            egui::pos2(origin.x + CARD_X + 17.0, top_y),
            Align2::LEFT_TOP,
            "Safety Border",
            self.fonts.semibold(13.5),
            FG_PRIMARY,
        );
        painter.text(
            egui::pos2(origin.x + CARD_X + CARD_W - 17.0, top_y - 2.0),
            Align2::RIGHT_TOP,
            format!("{} px", self.border),
            self.fonts.semibold(16.0),
            ACCENT,
        );

        let slider = rect_at(origin, SLIDER_X, SLIDER_Y, SLIDER_W, SLIDER_H);
        let track_left = slider.left() + SLIDER_PAD;
        let track_right = slider.right() - SLIDER_PAD;

        let response = ui
            .interact(slider, Id::unique("border_slider"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        if response.is_pointer_button_down_on() {
            if let Some(p) = response.interact_pointer_pos() {
                let frac = ((p.x - track_left) / (track_right - track_left)).clamp(0.0, 1.0);
                let value = ((BORDER_MIN as f32 + frac * (BORDER_MAX - BORDER_MIN) as f32).round()
                    as i32)
                    .clamp(BORDER_MIN, BORDER_MAX);
                if value != self.border {
                    self.border = value;
                    let _ = self.commands.send(Command::SetBorder(value));
                }
            }
        }

        let cy = slider.center().y;
        let track = Rect::from_min_max(
            egui::pos2(track_left, cy - 4.0),
            egui::pos2(track_right, cy + 4.0),
        );
        painter.rect_filled(track, 4.0, SLIDER_TRACK);

        let frac = (self.border - BORDER_MIN) as f32 / (BORDER_MAX - BORDER_MIN) as f32;
        let thumb_x = track_left + frac * (track_right - track_left);
        if thumb_x > track_left + 8.0 {
            let fill = Rect::from_min_max(
                egui::pos2(track_left, cy - 4.0),
                egui::pos2(thumb_x, cy + 4.0),
            );
            painter.rect_filled(fill, 4.0, SLIDER_FILL);
        }

        painter.circle_filled(egui::pos2(thumb_x, cy), 14.0, SLIDER_THUMB_RING);
        painter.circle_filled(egui::pos2(thumb_x, cy), 11.0, SLIDER_THUMB);
        painter.circle_filled(egui::pos2(thumb_x, cy), 4.0, SLIDER_TRACK);

        let hint_y = origin.y + BORDER_CARD_Y + 89.0;
        painter.text(
            egui::pos2(origin.x + CARD_X + 23.0, hint_y),
            Align2::LEFT_TOP,
            "5 px",
            self.fonts.regular(11.0),
            FG_MUTED,
        );
        painter.text(
            egui::pos2(origin.x + CARD_X + CARD_W - 23.0, hint_y),
            Align2::RIGHT_TOP,
            "50 px",
            self.fonts.regular(11.0),
            FG_MUTED,
        );
    }

    // ------------------------------------------------------------
    // STATUS ROW + BUTTONS
    // ------------------------------------------------------------

    fn status_row(&self, painter: &Painter, origin: Pos2) {
        let color = match self.status_kind {
            StatusKind::Running => SUCCESS,
            StatusKind::Waiting => WARNING,
            StatusKind::Stopped => DANGER,
        };
        let cy = origin.y + STATUS_Y;
        painter.circle_filled(egui::pos2(origin.x + 37.0, cy), 5.0, color);

        let font = self.fonts.regular(13.5);
        let text = ellipsize(painter, &self.status_text, &font, WIN_W - 54.0 - 24.0, color);
        painter.text(
            egui::pos2(origin.x + 54.0, cy),
            Align2::LEFT_CENTER,
            text,
            font,
            color,
        );
    }

    /// Returns (start clicked, stop clicked, exit clicked).
    fn buttons(&self, ui: &egui::Ui, painter: &Painter, origin: Pos2) -> (bool, bool, bool) {
        let start_rect = rect_at(origin, 65.0, BUTTON_Y, 140.0, BUTTON_H);
        let stop_rect = rect_at(origin, 215.0, BUTTON_Y, 140.0, BUTTON_H);
        let exit_rect = rect_at(origin, 365.0, BUTTON_Y, 90.0, BUTTON_H);

        let start_style = ButtonStyle {
            bg: ACCENT,
            hover: ACCENT_HOVER,
            fg: BG_WINDOW,
        };
        let stop_style = ButtonStyle {
            bg: STOP_BG,
            hover: STOP_BG_HOVER,
            fg: STOP_FG,
        };
        let exit_style = ButtonStyle {
            bg: BTN_DARK,
            hover: BTN_DARK_HOVER,
            fg: FG_PRIMARY,
        };

        let start = self.button(
            ui,
            painter,
            start_rect,
            "START",
            Id::unique("button_start"),
            !self.enabled,
            &start_style,
        );
        let stop = self.button(
            ui,
            painter,
            stop_rect,
            "STOP",
            Id::unique("button_stop"),
            self.enabled,
            &stop_style,
        );
        let exit = self.button(
            ui,
            painter,
            exit_rect,
            "EXIT",
            Id::unique("button_exit"),
            true,
            &exit_style,
        );

        (start, stop, exit)
    }

    #[allow(clippy::too_many_arguments)]
    fn button(
        &self,
        ui: &egui::Ui,
        painter: &Painter,
        rect: Rect,
        label: &str,
        id: Id,
        enabled: bool,
        style: &ButtonStyle,
    ) -> bool {
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, id, sense);
        let response = if enabled {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        };
        let hovered = enabled && response.hovered();

        let (fill, text_color) = if !enabled {
            (BTN_DISABLED_BG, BTN_DISABLED_FG)
        } else if hovered {
            (style.hover, style.fg)
        } else {
            (style.bg, style.fg)
        };

        painter.rect_filled(rect, 10.0, fill);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            self.fonts.semibold(13.5),
            text_color,
        );

        enabled && response.clicked()
    }
}

impl eframe::App for CursorLockApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Clip our own window to rounded corners once the OS window exists.
        if self.region_frames_left > 0 {
            self.region_frames_left -= 1;
            let _ = native::apply_rounded_window_region("Cursor Lock", CARD_RADIUS as i32);
            if self.region_frames_left > 0 {
                ctx.request_repaint();
            }
        }

        for event in self.bus.drain() {
            self.apply_event(event);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let origin = full.min;
        let painter = ui.painter().clone();

        // Window background (the region outside the rounded corners).
        painter.rect_filled(full, 0.0, BG_MAIN);

        let close_clicked = self.drag_bar(ui, &painter, origin);
        self.title_block(ui, &painter, origin, &ctx);
        self.list_card(ui, &painter, origin);
        self.border_card(ui, &painter, origin);
        self.status_row(&painter, origin);
        let (start, stop, exit) = self.buttons(ui, &painter, origin);

        if close_clicked || exit {
            self.exit_program(&ctx);
            return;
        }
        if start {
            self.start_lock();
        }
        if stop {
            self.stop_lock();
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG_MAIN.to_normalized_gamma_f32()
    }
}

impl Drop for CursorLockApp {
    fn drop(&mut self) {
        // Make sure the cursor is never left clipped when the app closes.
        let _ = self.commands.send(Command::Shutdown);
        native::release_cursor_clip();
        self.list_visible.store(false, Ordering::Relaxed);
        let _ = self.scanner_wake.send(());
    }
}

// ============================================================
// DRAWING HELPERS
// ============================================================

fn rect_at(origin: Pos2, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(origin + Vec2::new(x, y), Vec2::new(w, h))
}

fn draw_card(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, CARD_RADIUS as f32, BG_CARD);
    painter.rect_stroke(
        rect,
        CARD_RADIUS as f32,
        Stroke::new(1.0, BORDER_COLOR),
        StrokeKind::Inside,
    );
}

fn draw_lock_icon(painter: &Painter, center: Pos2) {
    let color = FG_SECONDARY;
    let body_top = center.y - 4.0;

    // Shackle: a half circle that starts and ends on the body top edge.
    let radius = 11.0;
    let mut arc = Vec::with_capacity(25);
    for i in 0..=24 {
        let angle = std::f32::consts::PI * (i as f32) / 24.0;
        arc.push(egui::pos2(
            center.x + radius * angle.cos(),
            body_top - radius * angle.sin(),
        ));
    }
    painter.add(Shape::line(arc, Stroke::new(4.5, color)));

    // Body.
    let body = Rect::from_min_max(
        egui::pos2(center.x - 19.0, body_top),
        egui::pos2(center.x + 19.0, body_top + 30.0),
    );
    painter.rect_filled(body, 7.0, color);

    // Keyhole (cut out with the card color).
    painter.circle_filled(egui::pos2(center.x, body_top + 11.0), 3.0, BG_CARD);
    let slot = Rect::from_min_max(
        egui::pos2(center.x - 1.4, body_top + 11.0),
        egui::pos2(center.x + 1.4, body_top + 20.0),
    );
    painter.rect_filled(slot, 1.0, BG_CARD);
}

/// Shorten `text` with an ellipsis when it is wider than `max_width`.
fn ellipsize(painter: &Painter, text: &str, font: &FontId, max_width: f32, color: Color32) -> String {
    if painter
        .layout_no_wrap(text.to_owned(), font.clone(), color)
        .size()
        .x
        <= max_width
    {
        return text.to_owned();
    }

    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 {
        chars.pop();
        let mut candidate: String = chars.iter().collect();
        candidate.push('…');
        if painter
            .layout_no_wrap(candidate.clone(), font.clone(), color)
            .size()
            .x
            <= max_width
        {
            return candidate;
        }
    }
    "…".to_owned()
}

/// Format bytes as megabytes with one decimal and thousands separators,
/// e.g. `1,234.5 MB` (same as `f"{mb:,.1f} MB"` in the Python app).
fn format_mb(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    let formatted = format!("{:.1}", mb);
    let (integer, fraction) = formatted.split_once('.').unwrap_or((&formatted, "0"));

    let mut grouped = String::with_capacity(integer.len() + integer.len() / 3);
    let len = integer.len();
    for (i, ch) in integer.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }

    format!("{}.{} MB", grouped, fraction)
}
