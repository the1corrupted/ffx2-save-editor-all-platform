//! Opening, saving and exporting, what the window shows while no save is open, and the questions about unsaved edits.

use crate::history::History;
use crate::pop_out::Window;
use crate::startup::takes_drops;
use crate::widgets::{self, MUTED, WARN};
use crate::{App, Ask, Leave, Session, Write};
use eframe::egui::{self, RichText};
use ffx2se_core::format::{Platform, SaveFile};
use ffx2se_core::new_save;
use ffx2se_core::save::CrcStatus;
use std::path::{Path, PathBuf};

/// How many yellow warnings the question before saving names.
const RISKS_NAMED: usize = 5;

const NEW_TIP: &str =
    "A new Steam save at the first point where the game lets you save, put together from known values. No file \
    is replaced. No generated save has been loaded in the game yet.";
const PLUS_TIP: &str = "A copy of a save that you pick, back at the start. The next question says what it keeps.";
const PLUS_KEEPS: &str = "Keeps: dresspheres, garment grids, abilities, gil, items, accessories and the completion.";
const PLUS_RESETS: &str =
    "Resets: levels, the story and its choices, key items that no ability needs, and the chocobos' greens. \
    Everyone wears the First Steps garment grid, without accessories.";

/// A New Game+ of the save in a file, which must not be damaged.
fn new_game_plus(from: &Path) -> Result<SaveFile, String> {
    let mut file = SaveFile::open(from).map_err(|e| e.to_string())?;
    if let CrcStatus::Mismatch { .. } = file.save.crc_status() {
        return Err(format!("the checksum of {} is wrong, so it may be damaged", from.display()));
    }
    file.save = new_save::plus(&file.save)?;
    Ok(file)
}

fn welcome(drops: bool) -> &'static str {
    if drops {
        "Drop a Final Fantasy X-2 save here, or use Open…"
    } else {
        "Use Open… to pick a Final Fantasy X-2 save"
    }
}

impl App {
    pub fn request_open(&mut self, p: PathBuf) {
        if self.unsaved() {
            self.ask = Some(Ask::Leave(Leave::Open(p)));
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
                self.accepted.clear();
                self.chapters.new_save();
                self.session = Some(Session { path: p.to_path_buf(), saved: file.save.clone(), file });
                self.status.clear();
            }
            Err(e) => self.status = format!("Could not open {}: {e}", p.display()),
        }
    }

    /// Read the open file again, dropping unsaved edits. That is a step to undo like any other.
    pub fn revert(&mut self) {
        let Some(s) = self.session.as_mut() else { return };
        self.history.record(&s.file.save, self.edited_in);
        match SaveFile::open(&s.path) {
            Ok(file) => {
                s.saved = file.save.clone();
                s.file = file;
                self.history.record(&s.saved, Window::Main);
                self.history.saved(&s.saved);
                self.status = "Reloaded the file. Undo brings the edits back.".into();
            }
            Err(e) => self.status = format!("Could not reload the file: {e}"),
        }
    }

    pub fn save(&mut self) {
        self.request_write(Write::Save);
    }

    pub fn save_as(&mut self) {
        self.request_write(Write::SaveAs);
    }

    /// Write a copy for another platform. The open file stays as it is.
    pub fn export(&mut self, to: Platform) {
        self.request_write(Write::Export(to));
    }

    /// Everything that writes the open save goes through here, and asks first if there are yellow warnings.
    fn request_write(&mut self, what: Write) {
        if self.risks().is_empty() {
            self.write(what);
        } else {
            self.ask = Some(Ask::Write(what));
        }
    }

    /// Don't ask again about the yellow warnings there are now.
    pub fn accept_risks(&mut self) {
        let risks = self.risks();
        self.accepted.extend(risks);
    }

    fn write(&mut self, what: Write) {
        match what {
            Write::Save | Write::Then(_) => {
                if self.changed_on_disk() {
                    self.ask = Some(Ask::Changed(what));
                } else {
                    self.replace_file();
                }
            }
            Write::SaveAs => self.pick_and_write(),
            Write::Export(to) => self.pick_and_export(to),
        }
    }

    fn replace_file(&mut self) {
        if let Some(path) = self.session.as_ref().map(|s| s.path.clone()) {
            self.write_to(path);
        }
    }

    /// Whether the file has another save in it than when it was opened or last saved here.
    fn changed_on_disk(&self) -> bool {
        self.session.as_ref().is_some_and(|s| SaveFile::open(&s.path).is_ok_and(|now| now.save != s.saved))
    }

    fn pick_and_write(&mut self) {
        let Some(s) = self.session.as_ref() else { return };
        let name = new_save::next_name(&s.path);
        if let Some(p) = widgets::file_dialog("Save As", s.path.parent()).set_file_name(name).save_file() {
            self.write_to(p);
        }
    }

    fn write_to(&mut self, path: PathBuf) {
        self.record_now();
        let Some(s) = self.session.as_mut() else { return };
        match s.file.write(&path) {
            Ok(bak) => {
                s.file.save.update_crc();
                s.saved = s.file.save.clone();
                self.history.saved(&s.saved);
                let kept = bak.map_or(String::new(), |b| format!(". The original is kept as {}", b.display()));
                self.status = format!("Saved {}{kept}", path.display());
                s.path = path;
            }
            Err(e) => self.status = format!("Not saved: {e}"),
        }
    }

    fn pick_and_export(&mut self, to: Platform) {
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
        let buttons = if self.saves_folder.is_some() { 2.0 } else { 1.0 };
        let high = widgets::BIG + buttons * (GAP + button.y);
        ui.add_space(((ui.available_height() - high) / 2.0).max(0.0));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(welcome(takes_drops())).heading().color(MUTED));
            if let Some(folder) = self.saves_folder.clone() {
                ui.add_space(GAP);
                let b = egui::Button::new("Open detected saves folder").min_size(button);
                if ui.add(b).on_hover_text(folder.display().to_string()).clicked() {
                    self.pick_file(Some(&folder));
                }
            }
            ui.add_space(GAP);
            let b = egui::Button::new("Generate me a save ⏷").min_size(button);
            egui::containers::menu::MenuButton::from_button(b).ui(ui, |ui| self.new_menu(ui));
        });
    }

    /// The menu for new saves, on the first screen and in the top bar.
    pub fn new_menu(&mut self, ui: &mut egui::Ui) {
        if ui.button("New game").on_hover_text(NEW_TIP).clicked() {
            ui.close();
            self.request_new(Leave::New);
        }
        if ui.button("New Game+…").on_hover_text(PLUS_TIP).clicked() {
            ui.close();
            let open = self.session.as_ref().and_then(|s| s.path.parent().map(Path::to_path_buf));
            let folder = open.or(self.saves_folder.clone());
            if let Some(p) = widgets::file_dialog("New Game+ from which save?", folder.as_deref()).pick_file() {
                self.ask = Some(Ask::Plus(p));
            }
        }
    }

    /// Make a new save, but ask first if that would drop edits.
    pub fn request_new(&mut self, new: Leave) {
        if self.unsaved() {
            self.ask = Some(Ask::Leave(new));
        } else if let Leave::Plus(from) = new {
            self.create(Some(&from));
        } else {
            self.create(None);
        }
    }

    /// Write a new save under a free name in the saves folder, or where the user says if that wasn't found, and open it.
    /// With `from`, it is a New Game+ of that save.
    fn create(&mut self, from: Option<&Path>) {
        let made = match from {
            Some(path) => new_game_plus(path),
            None => new_save::create().map(SaveFile::for_pc),
        };
        let file = match made {
            Ok(file) => file,
            Err(e) => {
                self.status = format!("Could not make a save: {e}");
                return;
            }
        };
        let folder = self.saves_folder.clone().filter(|_| file.platform() == Platform::Pc);
        let path = match &folder {
            Some(folder) => match new_save::free_name(folder) {
                Some(name) => folder.join(name),
                None => {
                    self.ask = Some(Ask::Full);
                    return;
                }
            },
            None => match widgets::file_dialog("New save", None).set_file_name("ffx2_001").save_file() {
                Some(path) => path,
                None => return,
            },
        };
        match new_save::write_new(&path, &file) {
            Ok(()) => {
                self.open(&path);
                self.status = format!("Created {}", path.display());
            }
            Err(e) => self.status = format!("Could not make a save: {e}"),
        }
    }

    /// Keep the window open if closing it would lose edits, and ask.
    pub fn hold_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.unsaved() && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ask = Some(Ask::Leave(Leave::Close));
        }
    }

    pub fn questions(&mut self, ctx: &egui::Context) {
        match self.ask.clone() {
            Some(Ask::Leave(leave)) => self.ask_about_edits(ctx, leave),
            Some(Ask::Write(what)) => self.ask_about_risks(ctx, what),
            Some(Ask::Changed(what)) => self.ask_about_change(ctx, what),
            Some(Ask::Plus(from)) => self.ask_about_plus(ctx, from),
            Some(Ask::Full) => self.say_full(ctx),
            None => {}
        }
    }

    fn ask_about_plus(&mut self, ctx: &egui::Context, from: PathBuf) {
        widgets::dialog(ctx, "New Game+", |ui| {
            ui.set_max_width(460.0);
            let name = from.file_name().unwrap_or_default().to_string_lossy();
            ui.label(format!("This makes a new file from {name}, back at the start. {name} stays as it is."));
            ui.label(PLUS_KEEPS);
            ui.label(PLUS_RESETS);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Make it").clicked() {
                    self.ask = None;
                    self.request_new(Leave::Plus(from.clone()));
                }
                if ui.button("Cancel").clicked() {
                    self.ask = None;
                }
            });
        });
    }

    fn say_full(&mut self, ctx: &egui::Context) {
        widgets::dialog(ctx, "No room for another save", |ui| {
            ui.set_max_width(460.0);
            ui.label(
                "Every number from ffx2_001 to ffx2_199 is taken in this folder. Move a save to another folder first.",
            );
            ui.add_space(4.0);
            if ui.button("OK").clicked() {
                self.ask = None;
            }
        });
    }

    fn ask_about_change(&mut self, ctx: &egui::Context, what: Write) {
        widgets::dialog(ctx, "The file has changed", |ui| {
            ui.set_max_width(460.0);
            ui.label(
                "The game or another program has written this file since you opened it. Saving replaces that version.",
            );
            ui.label("Save As keeps both. Revert, at the top, reads the new version and drops your edits.");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let copy = ui.button("Save As…").clicked();
                let replace = ui.button("Replace it").clicked();
                if ui.button("Cancel").clicked() {
                    self.ask = None;
                }
                if copy {
                    self.ask = None;
                    self.pick_and_write();
                } else if replace {
                    self.ask = None;
                    self.replace_file();
                } else {
                    return;
                }
                if let Write::Then(leave) = &what {
                    self.leave_if_saved(ctx, leave);
                }
            });
        });
    }

    fn ask_about_edits(&mut self, ctx: &egui::Context, leave: Leave) {
        widgets::dialog(ctx, "Unsaved edits", |ui| {
            ui.label(match &leave {
                Leave::Open(p) => format!("Opening {} drops the edits you haven't saved.", p.display()),
                Leave::New | Leave::Plus(_) => {
                    "The new save opens in place of this one, which drops the edits you haven't saved.".into()
                }
                Leave::Close => "Closing the app drops the edits you haven't saved.".into(),
            });
            ui.horizontal(|ui| {
                if ui.button("Save first").clicked() {
                    self.ask = None;
                    self.request_write(Write::Then(leave.clone()));
                    // Otherwise the next question goes on with it.
                    if self.ask.is_none() {
                        self.leave_if_saved(ctx, &leave);
                    }
                }
                if ui.button("Discard").clicked() {
                    self.ask = None;
                    self.leave(ctx, &leave);
                }
                if ui.button("Cancel").clicked() {
                    self.ask = None;
                }
            });
        });
    }

    /// The window behind it still works, to look at the warnings or to fix them first.
    fn ask_about_risks(&mut self, ctx: &egui::Context, what: Write) {
        let export = matches!(what, Write::Export(_));
        let risks = self.risks();
        widgets::dialog(ctx, if export { "Check before exporting" } else { "Check before saving" }, |ui| {
            ui.set_max_width(460.0);
            if risks.is_empty() {
                ui.label("The risky values are fixed.");
            } else {
                ui.label("Values that can break something in the game have been set. The ⚠ menu has the details and a Fix for each.");
                ui.add_space(4.0);
                for text in risks.iter().take(RISKS_NAMED) {
                    ui.label(RichText::new(text).color(WARN));
                }
                if risks.len() > RISKS_NAMED {
                    ui.label(RichText::new(format!("and {} more", risks.len() - RISKS_NAMED)).color(WARN));
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let go = match (export, risks.is_empty()) {
                    (true, true) => "Export",
                    (true, false) => "Export anyway",
                    (false, true) => "Save",
                    (false, false) => "Save anyway",
                };
                if ui.button(go).clicked() {
                    self.ask = None;
                    self.accept_risks();
                    self.write(what.clone());
                    if let Write::Then(leave) = &what {
                        self.leave_if_saved(ctx, leave);
                    }
                }
                if ui.button("Cancel").clicked() {
                    self.ask = None;
                }
            });
        });
    }

    /// If saving failed, the status bar says why, and nothing is lost.
    fn leave_if_saved(&mut self, ctx: &egui::Context, leave: &Leave) {
        if !self.unsaved() {
            self.leave(ctx, leave);
        }
    }

    pub fn leave(&mut self, ctx: &egui::Context, leave: &Leave) {
        match leave {
            Leave::Open(p) => self.open(p),
            Leave::New => self.create(None),
            Leave::Plus(from) => self.create(Some(from)),
            Leave::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}
