//! Colors, fonts and layout constants shared by the UI.
//!
//! The palette is the same stone / black / dark gray theme as the Python app.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId};

// Window / surfaces
pub const BG_WINDOW: Color32 = Color32::from_rgb(0x0c, 0x0a, 0x09);
pub const BG_MAIN: Color32 = Color32::from_rgb(0x0c, 0x0a, 0x09);
pub const BG_CARD: Color32 = Color32::from_rgb(0x1c, 0x19, 0x17);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x17, 0x14, 0x12);
pub const BG_HOVER: Color32 = Color32::from_rgb(0x29, 0x25, 0x24);

// Text
pub const FG_PRIMARY: Color32 = Color32::from_rgb(0xfa, 0xfa, 0xf9);
pub const FG_SECONDARY: Color32 = Color32::from_rgb(0xa8, 0xa2, 0x9e);
pub const FG_MUTED: Color32 = Color32::from_rgb(0x78, 0x71, 0x6c);

// Accent
pub const ACCENT: Color32 = Color32::from_rgb(0xe7, 0xe5, 0xe4);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xd6, 0xd3, 0xd1);

// Buttons
pub const BTN_DARK: Color32 = Color32::from_rgb(0x29, 0x25, 0x24);
pub const BTN_DARK_HOVER: Color32 = Color32::from_rgb(0x44, 0x40, 0x3c);
pub const BTN_DISABLED_BG: Color32 = Color32::from_rgb(0x1c, 0x19, 0x17);
pub const BTN_DISABLED_FG: Color32 = Color32::from_rgb(0x57, 0x53, 0x4e);

pub const STOP_BG: Color32 = Color32::from_rgb(0x2a, 0x1a, 0x1a);
pub const STOP_BG_HOVER: Color32 = Color32::from_rgb(0x3a, 0x20, 0x20);
pub const STOP_FG: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

// Status
pub const SUCCESS: Color32 = Color32::from_rgb(0x4a, 0xde, 0x80);
pub const WARNING: Color32 = Color32::from_rgb(0xfb, 0xbf, 0x24);
pub const DANGER: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub const BORDER_COLOR: Color32 = Color32::from_rgb(0x29, 0x25, 0x24);
pub const SELECT_BG: Color32 = Color32::from_rgb(0x44, 0x40, 0x3c);

pub const SCROLL_TRACK: Color32 = Color32::from_rgb(0x17, 0x14, 0x12);
pub const SCROLL_THUMB: Color32 = Color32::from_rgb(0x44, 0x40, 0x3c);
pub const SCROLL_HOVER: Color32 = Color32::from_rgb(0x57, 0x53, 0x4e);

pub const SLIDER_TRACK: Color32 = Color32::from_rgb(0x29, 0x25, 0x24);
pub const SLIDER_FILL: Color32 = Color32::from_rgb(0xa8, 0xa2, 0x9e);
pub const SLIDER_THUMB: Color32 = Color32::from_rgb(0xfa, 0xfa, 0xf9);
pub const SLIDER_THUMB_RING: Color32 = Color32::from_rgb(0x0c, 0x0a, 0x09);

pub const CLOSE_HOVER_BG: Color32 = Color32::from_rgb(0x3a, 0x20, 0x20);
pub const CLOSE_HOVER_FG: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

// Window layout (logical pixels, 520 x 780 fixed window).
pub const WIN_W: f32 = 520.0;
pub const WIN_H: f32 = 780.0;
pub const DRAG_H: f32 = 34.0;
pub const CARD_X: f32 = 20.0;
pub const CARD_W: f32 = 480.0;
pub const CARD_RADIUS: u8 = 14;
pub const LIST_CARD_Y: f32 = 96.0;
pub const LIST_CARD_H: f32 = 360.0;
pub const BORDER_CARD_Y: f32 = 466.0;
pub const BORDER_CARD_H: f32 = 150.0;
pub const STATUS_Y: f32 = 698.0;
pub const BUTTON_Y: f32 = 718.0;
pub const BUTTON_H: f32 = 44.0;

const FAMILY_SEMIBOLD: &str = "segoe-semibold";
const FAMILY_BOLD: &str = "segoe-bold";

/// The Python app uses "Segoe UI", "Segoe UI Semibold" and "Segoe UI" bold.
/// We load those files from the Windows font folder so text looks identical.
/// If a file is missing, egui's built-in font is used as a fallback.
#[derive(Clone, Copy, Debug)]
pub struct Fonts {
    semibold: bool,
    bold: bool,
}

impl Fonts {
    pub fn load(ctx: &egui::Context) -> Self {
        let dir = windows_fonts_dir();
        let mut fonts = FontDefinitions::default();

        let regular = add_font(&mut fonts, &dir, "segoe-regular", "segoeui.ttf");
        let semibold = add_font(&mut fonts, &dir, "segoe-semibold", "seguisb.ttf");
        let bold = add_font(&mut fonts, &dir, "segoe-bold", "segoeuib.ttf");

        let fallbacks = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();

        if regular {
            if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
                list.insert(0, "segoe-regular".to_owned());
            }
        }

        for (loaded, key, family) in [
            (semibold, "segoe-semibold", FAMILY_SEMIBOLD),
            (bold, "segoe-bold", FAMILY_BOLD),
        ] {
            if !loaded {
                continue;
            }
            let mut list = vec![key.to_owned()];
            if regular {
                list.push("segoe-regular".to_owned());
            }
            list.extend(fallbacks.iter().cloned());
            fonts.families.insert(FontFamily::Name(family.into()), list);
        }

        ctx.set_fonts(fonts);

        Self { semibold, bold }
    }

    pub fn regular(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Proportional)
    }

    pub fn semibold(&self, size: f32) -> FontId {
        let family = if self.semibold {
            FontFamily::Name(FAMILY_SEMIBOLD.into())
        } else {
            FontFamily::Proportional
        };
        FontId::new(size, family)
    }

    pub fn bold(&self, size: f32) -> FontId {
        let family = if self.bold {
            FontFamily::Name(FAMILY_BOLD.into())
        } else {
            FontFamily::Proportional
        };
        FontId::new(size, family)
    }
}

fn windows_fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts")
}

fn add_font(fonts: &mut FontDefinitions, dir: &Path, key: &str, file: &str) -> bool {
    let Ok(bytes) = std::fs::read(dir.join(file)) else {
        return false;
    };
    fonts
        .font_data
        .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
    true
}
