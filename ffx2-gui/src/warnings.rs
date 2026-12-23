//! The ⚠ menu at the right end of the open save's row: the one place for everything the app finds wrong in the save.
//!
//! To add a warning, write a function that looks at the save and add it to `CHECKS`. Only add what is known to cause
//! trouble in the game or the file, and say in the comment how it is known.

use crate::widgets::WARN;
use crate::{App, Session, Tab};
use eframe::egui::{self, Color32, RichText, Ui};
use ffx2_core::save::CrcStatus;

/// The room the button takes in its row, kept free when there is nothing to warn about.
pub const BUTTON_W: f32 = 52.0;
const TEXT_W: f32 = 450.0;

pub struct Warning {
    pub text: String,
    /// More about it, on hover.
    pub tip: &'static str,
    /// The tab to go to when it is clicked.
    pub place: Option<Tab>,
}

const CHECKS: &[fn(&Session) -> Option<Warning>] = &[wrong_checksum];

/// About the file as it was opened: an edit leaves the checksum out of date until it is saved, which is no fault.
fn wrong_checksum(s: &Session) -> Option<Warning> {
    matches!(s.saved.crc_status(), CrcStatus::Mismatch { .. }).then(|| Warning {
        text: "The checksum of this file is wrong, so it may be damaged.".into(),
        tip: "Saving writes a correct checksum, but doesn't repair anything else.",
        place: None,
    })
}

impl App {
    pub fn warning_list(&self) -> Vec<Warning> {
        self.session.iter().flat_map(|s| CHECKS.iter().filter_map(|check| check(s))).collect()
    }

    pub fn warnings(&mut self, ui: &mut Ui) {
        let list = self.warning_list();
        if list.is_empty() {
            return;
        }
        let button = egui::Button::new(RichText::new("⚠ ⏷").color(Color32::BLACK)).fill(WARN);
        let mut go = None;
        egui::menu::menu_custom_button(ui, button, |ui| {
            ui.set_width(TEXT_W);
            for w in &list {
                let text = egui::Button::new(RichText::new(&w.text).color(WARN)).wrap();
                if ui.add(text).on_hover_text(w.tip).clicked() {
                    go = w.place;
                    ui.close_menu();
                }
            }
        });
        if go.is_some() {
            self.tab = go;
        }
    }
}
