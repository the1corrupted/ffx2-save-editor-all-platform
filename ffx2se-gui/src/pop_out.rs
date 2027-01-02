//! The windows beside the main one. Each is a window of the desktop, so it can stand next to the main one or on another screen.
//! Those that belong to the open save all begin with the same row of buttons and end with the same bar.

use crate::widgets::{self, MUTED, WARN};
use crate::App;
use eframe::egui::{self, Align, Layout, RichText, Ui, ViewportBuilder, ViewportCommand, ViewportId};

/// Where something is edited.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Window {
    /// The tabs of the main window.
    #[default]
    Main,
    Grids,
    Blitzball,
    Creatures,
    Chapters,
    Unmapped,
    Details,
}

impl Window {
    /// Also the name of its topic in Help.
    pub fn name(self) -> &'static str {
        match self {
            Window::Main => "the main window",
            Window::Grids => "Garment Grid",
            Window::Blitzball => "Blitzball",
            Window::Creatures => "Creatures",
            Window::Chapters => "Chapter Skip",
            Window::Unmapped => "Unmapped Values",
            Window::Details => "File Details",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Window::Main => "",
            Window::Grids => "What is on each garment grid, who wears it, and the abilities of each dressphere",
            Window::Blitzball => "The players of your team, attributes, contracts, wins and command points",
            Window::Creatures => "The creatures in your party, with levels, stats and abilities",
            Window::Chapters => "Move the save to another point of the story. Auto-Build can bring the party up to it.",
            Window::Unmapped => "The parts of the save that have no field of their own, for experiments",
            Window::Details => "A summary of this file, your unsaved changes, and what differs from another save",
        }
    }
}

/// What to show when a window is asked for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Open {
    /// Or close it, if it is open.
    Window(Window),
    Show(Window),
    /// A garment grid, by its number.
    Grid(usize),
    /// The abilities of a character's dressphere.
    Sphere(usize, usize),
    /// The Dresspheres tab of the main window.
    Dresspheres,
}

/// Ask for a window from anywhere in the code that draws. It opens with the next frame.
pub fn open(ctx: &egui::Context, what: Open) {
    ctx.data_mut(|d| d.insert_temp(request_id(), Some(what)));
    ctx.request_repaint();
}

pub fn show(ctx: &egui::Context, window: Window) {
    open(ctx, Open::Show(window));
}

fn request_id() -> egui::Id {
    egui::Id::unique("window to open")
}

/// The button that opens a window, or closes it.
pub fn button(ui: &mut Ui, window: Window, text: &str) {
    if ui.button(widgets::window_text(text)).on_hover_text(window.tip()).clicked() {
        open(ui.ctx(), Open::Window(window));
    }
}

/// The name of a window inside a sentence. A click opens it.
pub fn link(ui: &mut Ui, window: Window) {
    if ui.link(window.name()).on_hover_text(window.tip()).clicked() {
        show(ui.ctx(), window);
    }
}

/// How a window looks when it opens.
pub struct Look {
    pub id: &'static str,
    pub title: &'static str,
    pub size: [f32; 2],
    pub min: [f32; 2],
}

impl App {
    /// Do what `open` asked for.
    pub fn open_windows(&mut self, ctx: &egui::Context) {
        let asked = ctx.data_mut(|d| d.remove_temp::<Option<Open>>(request_id()).flatten());
        let Some(asked) = asked.filter(|_| self.session.is_some()) else { return };
        if asked == Open::Dresspheres {
            self.tab = Some(crate::Tab::Dresspheres);
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
            return;
        }
        let window = match asked {
            Open::Window(w) | Open::Show(w) => w,
            Open::Grid(_) | Open::Sphere(..) => Window::Grids,
            Open::Dresspheres => Window::Main,
        };
        match asked {
            Open::Window(_) | Open::Show(_) | Open::Dresspheres => {}
            Open::Grid(g) => self.grids.show_grid(g),
            Open::Sphere(who, s) => self.grids.show_sphere(who, s),
        }
        let toggle = asked == Open::Window(window);
        if let Some(on) = self.open_state(window) {
            *on = !(toggle && *on);
        }
        if window == Window::Chapters {
            self.chapters.scroll_to_save();
        }
    }

    /// Whether a window is open. The main one always is.
    fn open_state(&mut self, window: Window) -> Option<&mut bool> {
        Some(match window {
            Window::Main => return None,
            Window::Grids => &mut self.grids.open,
            Window::Blitzball => &mut self.blitzball.open,
            Window::Creatures => &mut self.creatures.open,
            Window::Chapters => &mut self.chapters.open,
            Window::Unmapped => &mut self.unmapped.open,
            Window::Details => &mut self.compare.open,
        })
    }

    /// Draw one of these windows. The keys for saving and undo work in it too. Returns whether it stays open.
    pub fn pop_out(&mut self, ctx: &egui::Context, look: &Look, mut add: impl FnMut(&mut App, &mut Ui)) -> bool {
        let builder =
            ViewportBuilder::default().with_title(look.title).with_inner_size(look.size).with_min_inner_size(look.min);
        let asked = self.ask.is_some();
        let open = ctx.show_viewport_immediate(ViewportId::from_hash_of(look.id), builder, |ui, _| {
            let ctx = ui.ctx().clone();
            self.shortcuts(&ctx);
            egui::CentralPanel::default().show(ui, |ui| add(self, ui));
            self.busy |= ctx.input(|i| i.pointer.any_down());
            !ctx.input(|i| i.viewport().close_requested())
        });
        // The questions are in the main window, which may be behind this one.
        if self.ask.is_some() && !asked {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
        }
        open
    }

    /// Draw a window that belongs to the open save, if it is open. `waiting` counts its own changes that aren't saved.
    /// What `add` changes in the save is known as an edit of this window.
    pub fn save_window(
        &mut self,
        ctx: &egui::Context,
        window: Window,
        look: &Look,
        waiting: impl Fn(&App) -> usize,
        mut add: impl FnMut(&mut App, &mut Ui) -> Result<(), String>,
    ) {
        let has_save = self.session.is_some();
        let Some(on) = self.open_state(window) else { return };
        *on &= has_save;
        if !*on {
            return;
        }
        let open = self.pop_out(ctx, look, |app, ui| {
            egui::Panel::top("actions").show(ui, |ui| app.action_row(ui, window));
            egui::Panel::bottom("message").show(ui, |ui| app.message_bar(ui, waiting(app)));
            let before = app.session.as_ref().map(|s| s.file.save.clone());
            egui::CentralPanel::default().show(ui, |ui| {
                if let Err(e) = add(app, ui) {
                    app.status = format!("That didn't work: {e}");
                }
            });
            if app.session.as_ref().map(|s| &s.file.save) != before.as_ref() {
                app.edited_in = window;
            }
        });
        if let Some(on) = self.open_state(window) {
            *on &= open;
        }
    }

    /// Undo, Redo, Discard, Save and Help, in the same place in every window.
    fn action_row(&mut self, ui: &mut Ui, window: Window) {
        ui.horizontal(|ui| {
            ui.label(crate::widgets::heading(window.name()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(widgets::window_text("Help")).on_hover_text("Opens Help at this window").clicked() {
                    self.help.open_at(window.name());
                }
                self.save_button(ui);
                // That window lists the changes of all the others.
                if window == Window::Details {
                    self.discard_all_button(ui);
                } else {
                    self.discard_button(ui, window);
                }
                self.undo_buttons(ui);
            });
        });
        ui.add_space(4.0);
    }

    pub fn save_button(&mut self, ui: &mut Ui) {
        let save = ui.add_enabled(self.unsaved(), egui::Button::new("Save"));
        let tip = "Ctrl+S. Writes the whole file, with the changes of every window and tab. The first time, the original is kept \
                   beside it as .bak.";
        if save.on_hover_text(tip).on_disabled_hover_text("Everything is saved").clicked() {
            self.save();
        }
    }

    /// Discard is for the changes of one window, and this for those of all of them.
    pub fn discard_all_button(&mut self, ui: &mut Ui) {
        let r = ui.add_enabled(self.unsaved(), egui::Button::new("Discard All"));
        let tip = "Takes back every unsaved change, whichever tab or window it was made in, by reading the file again. Undo brings \
                   them back.";
        if r.on_hover_text(tip).on_disabled_hover_text("Everything is saved").clicked() {
            self.discard_all();
        }
    }

    fn discard_button(&mut self, ui: &mut Ui, window: Window) {
        let can = self.can_discard(window);
        let r = ui.add_enabled(can.is_ok(), egui::Button::new("Discard"));
        let tip = if window == Window::Chapters {
            "Takes the last skip or Auto-Build back, as Undo does"
        } else {
            "Takes back every unsaved change made in this window, with all that came along with it. Nothing from \
             other windows. Undo brings it back."
        };
        if r.on_hover_text(tip).on_disabled_hover_text(can.err().unwrap_or_default()).clicked() {
            self.discard(window);
        }
    }

    /// Undo and Redo, for a row that is laid out from right to left.
    pub fn undo_buttons(&mut self, ui: &mut Ui) {
        for (undo, name) in [(false, "Redo"), (true, "Undo")] {
            let r = widgets::arrow_button(ui, self.history.can(undo), name, !undo);
            let r = r.on_disabled_hover_text(format!("Nothing to {}", name.to_lowercase()));
            let r = r.on_hover_ui(|ui| {
                ui.label(format!("{name}: {}", self.history.next(undo).unwrap_or_default()));
            });
            if r.clicked() {
                if undo {
                    self.undo();
                } else {
                    self.redo();
                }
            }
        }
    }

    /// The bar at the bottom: how many of the window's own changes wait to be saved, and the last message.
    fn message_bar(&mut self, ui: &mut Ui, waiting: usize) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (text, color) = match waiting {
                0 => ("Nothing changed here".into(), MUTED),
                1 => ("1 change here waits to be saved".into(), WARN),
                n => (format!("{n} changes here wait to be saved"), WARN),
            };
            ui.label(RichText::new(text).small().color(color));
            ui.add(egui::Label::new(RichText::new(&self.status)).truncate());
        });
    }
}
