//! The About window: the version, the third-party notices and the licence.

use crate::App;
use eframe::egui::{self, RichText};

const REPO: &str = "https://github.com/the1corrupted/ffx2-save-editor-all-platform";

impl App {
    pub fn about_window(&mut self, ctx: &egui::Context) {
        egui::Window::new("About").open(&mut self.show_about).default_size([700.0, 520.0]).show(ctx, |ui| {
            ui.label(RichText::new(concat!("FFX-2 Save Editor ", env!("CARGO_PKG_VERSION"))).heading().strong());
            ui.hyperlink(REPO);
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                ui.label(include_str!("../../THIRD_PARTY_NOTICES.md"));
                ui.separator();
                ui.label(include_str!("../../LICENSE"));
            });
        });
    }
}
