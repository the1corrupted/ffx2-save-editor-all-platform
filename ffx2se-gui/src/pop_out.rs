//! The windows beside the main one. Each is a window of the desktop, so it can stand next to the main one or on another screen.

use crate::App;
use eframe::egui::{self, Ui, ViewportBuilder, ViewportCommand, ViewportId};

/// How a window looks when it opens.
pub struct Look {
    pub id: &'static str,
    pub title: &'static str,
    pub size: [f32; 2],
    pub min: [f32; 2],
}

impl App {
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

    /// The row at the bottom of a window that edits: save everything, and how many of its own changes wait for that.
    pub fn save_row(&mut self, ui: &mut Ui, waiting: usize) {
        ui.horizontal(|ui| {
            let save = ui.add_enabled(self.unsaved(), egui::Button::new("Save all"));
            if save.on_hover_text("Saves the changes of every window and tab, like Save in the main window.").clicked()
            {
                self.save();
            }
            let text = match waiting {
                0 => "Nothing changed here".into(),
                1 => "1 change here waits to be saved".into(),
                n => format!("{n} changes here wait to be saved"),
            };
            ui.label(egui::RichText::new(text).small().color(if waiting == 0 {
                crate::widgets::MUTED
            } else {
                crate::widgets::WARN
            }));
            ui.add(egui::Label::new(egui::RichText::new(&self.status).small()).truncate());
        });
    }
}
