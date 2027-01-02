//! "Raw bytes" at the bottom of each screen: the part of the save behind it. Only to look at. Values are changed in Unmapped
//! Values.

use crate::palette;
use crate::widgets::{MUTED, WARN};
use crate::{App, Session};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, FontId, RichText, Ui};
use ffx2se_core::raw;
use std::ops::Range;

const HEIGHT: f32 = 170.0;

impl App {
    /// Draw before the rest of the screen, as it takes its room from the bottom. Returns the room above it.
    pub fn raw_bytes(&self, ui: &mut Ui, parts: &[Range<usize>]) -> Ui {
        if let Some(s) = self.session.as_ref() {
            fold(ui, s, parts);
        }
        // Without this, `Ui::columns` and whatever else goes by `max_rect` would draw over the panel.
        ui.new_child(egui::UiBuilder::new().max_rect(ui.available_rect_before_wrap()))
    }
}

fn fold(ui: &mut Ui, s: &Session, parts: &[Range<usize>]) {
    egui::Panel::bottom("raw bytes").show(ui, |ui| {
        let heading = RichText::new("Raw bytes").color(MUTED);
        let fold = egui::CollapsingHeader::new(heading).show(ui, |ui| {
            let rows = raw::rows(parts);
            let height = ui.text_style_height(&egui::TextStyle::Monospace);
            let scroll = egui::ScrollArea::vertical().max_height(HEIGHT).auto_shrink([false, true]);
            scroll.show_rows(ui, height, rows.len(), |ui, shown| {
                for row in &rows[shown] {
                    ui.add(egui::Label::new(line(row, s.saved.bytes(), s.file.save.bytes())).truncate());
                }
            });
        });
        fold.header_response
            .on_hover_text("What the save has for this screen, by address. Only to look at. Unsaved bytes are yellow.");
    });
}

fn line(row: &raw::Row, saved: &[u8], now: &[u8]) -> LayoutJob {
    let font = FontId::monospace(crate::widgets::NORMAL);
    let mut job = LayoutJob::default();
    let mut add = |text: &str, color| job.append(text, 0.0, TextFormat::simple(font.clone(), color));
    add(&format!("{:05X}  ", row.bytes.start), MUTED);
    for i in row.bytes.clone() {
        add(&format!("{:02X} ", now[i]), if saved[i] == now[i] { palette::TEXT } else { WARN });
    }
    add(&"   ".repeat(16 - row.bytes.len().min(16)), MUTED);
    add(if row.name.is_empty() { "unknown" } else { &row.name }, MUTED);
    job
}
