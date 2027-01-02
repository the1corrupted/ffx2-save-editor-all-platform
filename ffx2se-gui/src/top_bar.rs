//! The top of the main window: a row for the app and its files, one for the open save, and one for the tabs.

use crate::misc_tab;
use crate::pop_out::{self, Window};
use crate::widgets::{self, ACCENT, HEADING, MUTED, OK, WARN};
use crate::{App, Tab};
use eframe::egui::{self, Color32, RichText};
use ffx2se_core::fields;
use ffx2se_core::format::Platform;
use ffx2se_core::names::SAVE_PLACES;
use ffx2se_core::save::{CrcStatus, Save};
use ffx2se_core::story;

impl App {
    pub fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = widgets::BAR_GAP;
            self.bar_buttons(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.bar_end(ui));
        });
        if self.session.is_none() {
            ui.add_space(6.0);
            return;
        }
        ui.add_space(2.0);
        self.file_row(ui);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for t in Tab::ALL {
                let selected = self.tab() == t;
                let text = RichText::new(t.name());
                // Selected: filled accent. Others: outlined chips that light up on hover, so they read as clickable
                // tabs rather than labels.
                let b = if selected {
                    egui::Button::new(text.color(Color32::WHITE))
                        .fill(ACCENT.linear_multiply(0.55))
                        .stroke(egui::Stroke::new(1.5_f32, ACCENT))
                } else {
                    egui::Button::new(text.color(Color32::from_gray(200)))
                        .fill(Color32::from_rgb(38, 42, 52))
                        .stroke(egui::Stroke::new(1.0_f32, Color32::from_gray(90)))
                };
                if ui.add(b.corner_radius(14.0).min_size(egui::vec2(80.0, 30.0))).clicked() {
                    self.tab = Some(t);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for w in [Window::Chapters, Window::Creatures, Window::Blitzball, Window::Grids] {
                    pop_out::button(ui, w, &format!("{}…", w.name()));
                }
            });
        });
        ui.add_space(4.0);
    }

    fn bar_buttons(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("FFX-2 Save Editor").heading().color(HEADING));
        if ui.button("Open…").clicked() {
            let folder = self.saves_folders.first().cloned();
            self.pick_file(folder.as_deref());
        }
        widgets::drop_menu(ui, "New", |ui| self.new_menu(ui));
        let has = self.session.is_some();
        let save = ui.add_enabled(self.unsaved(), egui::Button::new("Save"));
        if save.on_hover_text("Ctrl+S. A .bak of the original is kept the first time.").clicked() {
            self.save();
        }
        if ui.add_enabled(has, egui::Button::new("Save As…")).clicked() {
            self.save_as();
        }
        // There are two platforms, so there is one to export to.
        let to = match self.session.as_ref().map(|s| s.file.platform()) {
            Some(Platform::Switch) => Platform::Pc,
            _ => Platform::Switch,
        };
        let export = ui.add_enabled(has, egui::Button::new(format!("Export for {}…", to.short())));
        if export.on_hover_text("Writes a copy for the other platform. The open file stays as it is.").clicked() {
            self.export(to);
        }
    }

    /// The right end of the top row, from right to left. Files stay on the left, so nothing that takes edits back is
    /// beside something that writes them.
    fn bar_end(&mut self, ui: &mut egui::Ui) {
        if ui.button(widgets::window_text("About")).on_hover_text("Version, licence and third-party notices").clicked()
        {
            self.show_about = !self.show_about;
        }
        if ui
            .button(widgets::window_text("Help"))
            .on_hover_text("How the editor behaves, one topic for each tab and window")
            .clicked()
        {
            self.help.open = !self.help.open;
        }
        widgets::divider(ui);
        let revert = ui.add_enabled(self.session.is_some(), egui::Button::new("Revert"));
        if revert.on_hover_text("Reload the file from disk, dropping unsaved edits. Undo brings them back.").clicked() {
            self.revert();
        }
        widgets::divider(ui);
        self.undo_buttons(ui);
    }

    /// The open file, with Details and the warnings at the right edge of the window.
    fn file_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.warnings(ui);
                pop_out::button(ui, Window::Details, "Details…");
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| self.bar_file(ui));
            });
        });
    }

    fn bar_file(&self, ui: &mut egui::Ui) {
        let Some(s) = self.session.as_ref() else { return };
        let save = &s.file.save;
        let name = s.path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        ui.scope(|ui| {
            ui.set_max_width(160.0);
            let name = egui::Label::new(RichText::new(name).color(MUTED)).truncate();
            ui.add(name).on_hover_text(s.path.display().to_string());
        });
        pill(ui, s.file.platform().name(), OK);
        if s.unsaved() {
            pill(ui, "Unsaved", WARN);
        } else {
            match s.saved.crc_status() {
                CrcStatus::Valid(c) => pill(ui, "CRC ok", OK).on_hover_text(format!("{c:#06X}")),
                CrcStatus::Mismatch { stored: (a, b), computed } => pill(ui, "CRC mismatch", WARN)
                    .on_hover_text(format!("stored {a:#06X} and {b:#06X}, computed {computed:#06X}")),
            };
        }
        ui.separator();
        if let Ok(fields::Value::Int(t)) = fields::find("play_time_seconds").and_then(|f| f.read(save)) {
            ui.label(RichText::new(format!("Play time: {}", misc_tab::clock(t))).color(MUTED));
        }
        ui.separator();
        let place = fields::find("save_place").and_then(|f| f.read(save));
        if let Ok(fields::Value::Int(place)) = place {
            completion(ui, save);
            ui.separator();
            let place = egui::Label::new(RichText::new(format!("Saved at: {}", place_name(place))).color(MUTED));
            ui.add(place.truncate());
        } else {
            completion(ui, save);
        }
    }
}

fn completion(ui: &mut egui::Ui, save: &Save) {
    if let Ok(p) = story::percent(save) {
        ui.label(RichText::new(format!("Completion: {p}%")).color(MUTED));
    }
}

/// The name of a place from the game's list. Some have none there.
pub fn place_name(index: u32) -> &'static str {
    match SAVE_PLACES.get(index as usize) {
        None | Some(&"NONAME" | &"") => "Unknown place",
        Some(name) => name,
    }
}

fn pill(ui: &mut egui::Ui, text: &str, c: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(c.linear_multiply(0.18))
        .stroke(egui::Stroke::new(1.0_f32, c))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| ui.label(RichText::new(text).color(c).small()))
        .response
}
