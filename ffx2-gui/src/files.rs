//! Opening, saving and exporting, what the window shows while no save is open, and the questions about unsaved edits.

use crate::history::History;
use crate::widgets::{self, MUTED};
use crate::{App, Ask, Session};
use eframe::egui::{self, RichText};
use ffx2_core::format::{Platform, SaveFile};
use std::path::{Path, PathBuf};

impl App {
    pub fn request_open(&mut self, p: PathBuf) {
        if self.unsaved() {
            self.ask = Some(Ask::Open(p));
        } else {
            self.open(&p);
        }
    }

    /// Ask for a file to open. The dialog starts in `folder`, or wherever the system likes.
    pub fn pick_file(&mut self, folder: Option<&Path>) {
        if let Some(p) = widgets::file_dialog("Open FFX-2 save", folder).pick_file() {
            self.request_open(p);
        }
    }

    pub fn open(&mut self, p: &Path) {
        match SaveFile::open(p) {
            Ok(file) => {
                self.history = History::new(&file.save);
                self.session = Some(Session { path: p.to_path_buf(), saved: file.save.clone(), file });
                self.status.clear();
            }
            Err(e) => self.status = format!("Could not open {}: {e}", p.display()),
        }
    }

    /// Read the open file again, dropping unsaved edits. That is a step to undo like any other.
    pub fn revert(&mut self) {
        let Some(s) = self.session.as_mut() else { return };
        self.history.record(&s.file.save);
        match SaveFile::open(&s.path) {
            Ok(file) => {
                s.saved = file.save.clone();
                s.file = file;
                self.status = "Reloaded the file. Undo brings the edits back.".into();
            }
            Err(e) => self.status = format!("Could not reload the file: {e}"),
        }
    }

    pub fn save(&mut self) {
        if let Some(path) = self.session.as_ref().map(|s| s.path.clone()) {
            self.write(path);
        }
    }

    pub fn save_as(&mut self) {
        let Some(s) = self.session.as_ref() else { return };
        let name = s.path.file_name().unwrap_or_default().to_string_lossy();
        if let Some(p) = widgets::file_dialog("Save As", s.path.parent()).set_file_name(name).save_file() {
            self.write(p);
        }
    }

    fn write(&mut self, path: PathBuf) {
        let Some(s) = self.session.as_mut() else { return };
        self.history.record(&s.file.save);
        match s.file.write(&path) {
            Ok(bak) => {
                s.file.save.update_crc();
                s.saved = s.file.save.clone();
                self.history.replace(&s.saved);
                let kept = bak.map_or(String::new(), |b| format!(". The original is kept as {}", b.display()));
                self.status = format!("Saved {}{kept}", path.display());
                s.path = path;
            }
            Err(e) => self.status = format!("Not saved: {e}"),
        }
    }

    /// Write a copy for another platform. The open file stays as it is.
    pub fn export(&mut self, to: Platform) {
        let Some(s) = self.session.as_ref() else { return };
        let name = match to {
            Platform::Pc => "ffx2_001",
            Platform::Switch => "ffx2_main_001",
        };
        let title = format!("Export for {}", to.name());
        if let Some(p) = widgets::file_dialog(title, None).set_file_name(name).save_file() {
            self.status = match s.file.convert(to).write(&p) {
                Ok(_) => format!("Exported {}", p.display()),
                Err(e) => format!("Not exported: {e}"),
            };
        }
    }

    /// What the window shows while no save is open.
    pub fn first_screen(&mut self, ui: &mut egui::Ui) {
        const GAP: f32 = 16.0;
        let button = egui::vec2(260.0, 32.0);
        let high = widgets::BIG + if self.saves_folder.is_some() { GAP + button.y } else { 0.0 };
        ui.add_space(((ui.available_height() - high) / 2.0).max(0.0));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Drop a Final Fantasy X-2 save here, or use Open…").heading().color(MUTED));
            if let Some(folder) = self.saves_folder.clone() {
                ui.add_space(GAP);
                let b = egui::Button::new("Open detected saves folder").min_size(button);
                if ui.add(b).on_hover_text(folder.display().to_string()).clicked() {
                    self.pick_file(Some(&folder));
                }
            }
        });
    }

    /// Keep the window open if closing it would lose edits, and ask.
    pub fn hold_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.unsaved() && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ask = Some(Ask::Close);
        }
    }

    pub fn questions(&mut self, ctx: &egui::Context) {
        let Some(ask) = self.ask.clone() else { return };
        let (mut go, mut answered) = (false, false);
        widgets::dialog(ctx, "Unsaved edits", |ui| {
            ui.label(match &ask {
                Ask::Open(p) => format!("Opening {} drops the edits you haven't saved.", p.display()),
                Ask::Close => "Closing the app drops the edits you haven't saved.".into(),
            });
            ui.horizontal(|ui| {
                if ui.button("Save first").clicked() {
                    self.save();
                    // If that failed, the status bar says why, and nothing is lost.
                    (go, answered) = (!self.unsaved(), true);
                }
                if ui.button("Drop them").clicked() {
                    (go, answered) = (true, true);
                }
                if ui.button("Cancel").clicked() {
                    answered = true;
                }
            });
        });
        if answered {
            self.ask = None;
        }
        match ask {
            _ if !go => {}
            Ask::Open(p) => self.open(&p),
            Ask::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}
