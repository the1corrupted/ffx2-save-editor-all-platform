//! Every color of the app, from the Mocha palette of Catppuccin (https://catppuccin.com/palette, MIT). Only the
//! (?) has one of its own. Nothing else in the app makes a color of its own, so that the meaning of each stays the same.

use eframe::egui::Color32;

pub const TEXT: Color32 = Color32::from_rgb(205, 214, 244);
pub const SUBTEXT1: Color32 = Color32::from_rgb(186, 194, 222);
pub const SUBTEXT0: Color32 = Color32::from_rgb(166, 173, 200);
pub const OVERLAY0: Color32 = Color32::from_rgb(108, 112, 134);
pub const SURFACE2: Color32 = Color32::from_rgb(88, 91, 112);
pub const SURFACE1: Color32 = Color32::from_rgb(69, 71, 90);
pub const SURFACE0: Color32 = Color32::from_rgb(49, 50, 68);
pub const BASE: Color32 = Color32::from_rgb(30, 30, 46);
pub const MANTLE: Color32 = Color32::from_rgb(24, 24, 37);
pub const CRUST: Color32 = Color32::from_rgb(17, 17, 27);

pub const BLUE: Color32 = Color32::from_rgb(137, 180, 250);
pub const GREEN: Color32 = Color32::from_rgb(166, 227, 161);
pub const YELLOW: Color32 = Color32::from_rgb(249, 226, 175);
pub const RED: Color32 = Color32::from_rgb(243, 139, 168);
/// Only for Rikku's and Paine's dots.
pub const PEACH: Color32 = Color32::from_rgb(250, 179, 135);
pub const MAUVE: Color32 = Color32::from_rgb(203, 166, 247);

/// Behind the question mark of a (?). Not from Mocha, but the very color that the FFX Save Editor has for it, so that the sign is
/// the same in both.
pub const QUESTION: Color32 = Color32::from_rgb(38, 48, 75);

/// What is picked: blue, dark enough for light text on it.
pub fn picked() -> Color32 {
    BLUE.gamma_multiply(0.35)
}
