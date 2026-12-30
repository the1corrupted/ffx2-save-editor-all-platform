//! The About window: the version, the third-party notices and the licence.

use crate::pop_out::Look;
use crate::App;
use eframe::egui::{self, RichText};

const REPO: &str = "https://github.com/the1corrupted/ffx2-save-editor-all-platform";
const LOOK: Look = Look { id: "about", title: "About FFX-2 Save Editor", size: [700.0, 560.0], min: [420.0, 300.0] };

impl App {
    pub fn about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        self.show_about = self.pop_out(ctx, &LOOK, |_, ui| {
            ui.label(RichText::new(concat!("FFX-2 Save Editor ", env!("CARGO_PKG_VERSION"))).heading().strong());
            ui.hyperlink(REPO);
            ui.separator();
            // The licence texts travel inside the program, which may be a single file.
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                ui.label(include_str!("../../THIRD_PARTY_NOTICES.md"));
                ui.separator();
                ui.label(include_str!("../../LICENSE"));
            });
        });
    }
}
