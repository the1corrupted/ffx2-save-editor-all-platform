//! The bar at the bottom: what a save would change, and the last message.

use crate::widgets::{MUTED, WARN};
use crate::App;
use eframe::egui::{self, RichText};
use ffx2se_core::changes;

/// How many changes the hover text lists.
const NAMED_ON_HOVER: usize = 30;

impl App {
    pub fn status_bar(&mut self, ui: &mut egui::Ui) {
        self.update_changes();
        let mut show = false;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let changes = self.changes.as_ref().map_or(&[][..], |(_, list)| list);
            if changes.is_empty() {
                ui.label(RichText::new("Saving keeps the first original as .bak").small().color(MUTED));
            } else if !self.status.is_empty() {
                ui.set_max_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(&self.status).small().color(MUTED)).truncate());
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if changes.is_empty() {
                    ui.add(egui::Label::new(RichText::new(&self.status).small()).truncate());
                    return;
                }
                ui.label(RichText::new("Unsaved:").color(WARN));
                let mut all = changes[..changes.len().min(NAMED_ON_HOVER)].join("\n");
                if changes.len() > NAMED_ON_HOVER {
                    all += &format!("\n… and {} more", changes.len() - NAMED_ON_HOVER);
                }
                let list = egui::Label::new(changes.join(" · ")).truncate().sense(egui::Sense::click());
                show |= ui.add(list).on_hover_text(all + "\n\nClick for the full list.").clicked();
            });
        });
        if show {
            self.show_unsaved();
        }
    }

    /// Work the list of changes out again if the save is another one than last time.
    fn update_changes(&mut self) {
        match self.session.as_ref() {
            Some(s) if s.unsaved() => {
                if self.changes.as_ref().is_none_or(|(seen, _)| *seen != s.file.save) {
                    let first = self.changes.is_none();
                    self.changes = Some((s.file.save.clone(), changes::between(&s.saved, &s.file.save)));
                    // An old message, such as the last save's, gives way to the changes.
                    if first && self.status.starts_with("Saved") {
                        self.status.clear();
                    }
                }
            }
            _ => self.changes = None,
        }
    }
}
