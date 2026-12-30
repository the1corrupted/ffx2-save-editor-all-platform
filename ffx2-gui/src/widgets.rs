//! Small reusable widgets, in the look of the FFX Save Editor.

use eframe::egui::{self, Color32, RichText, Ui};
use std::path::Path;

pub const ACCENT: Color32 = Color32::from_rgb(86, 156, 214);
pub const OK: Color32 = Color32::from_rgb(106, 190, 120);
pub const WARN: Color32 = Color32::from_rgb(230, 180, 80);
/// For what is worth a look, but does no harm.
pub const REVIEW: Color32 = Color32::from_rgb(170, 175, 185);
pub const RED: Color32 = Color32::from_rgb(224, 108, 108);
pub const MUTED: Color32 = Color32::from_rgb(130, 136, 148);

/// The editor's three font sizes: 8, 10 and 13 points. egui counts in pixels at 96 dpi, of which a point has 4/3.
/// `startup::style` gives them to egui's text styles, so `.small()`, `.heading()` or nothing picks one.
pub const SMALL: f32 = 8.0 * 4.0 / 3.0;
pub const NORMAL: f32 = 10.0 * 4.0 / 3.0;
pub const BIG: f32 = 13.0 * 4.0 / 3.0;

/// The space between the buttons of the top bar, wide enough that a click just beside one doesn't hit the next.
pub const BAR_GAP: f32 = 12.0;

/// A line with the wider space that sets groups of buttons apart.
pub fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(BAR_GAP, 16.0), egui::Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), egui::Stroke::new(1.0_f32, Color32::from_gray(70)));
}

/// A button with a curved arrow: to the left for undo, or to the right for redo. As high as the buttons with text.
pub fn arrow_button(ui: &mut Ui, enabled: bool, name: &str, right: bool) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let size = egui::vec2(36.0, ui.spacing().interact_size.y);
        let r = ui.add(egui::Button::new("").min_size(size));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
        let color = ui.style().interact(&r).fg_stroke.color;
        let at = |x: f32, y: f32| r.rect.center() + egui::vec2(if right { -x } else { x }, y);
        let stroke = egui::Stroke::new(1.75_f32, color);
        // From the tip along the top, round the bend and a little way back.
        let bend = [at(-6.0, -2.5), at(8.5, -5.0), at(8.5, 6.5), at(-1.5, 5.5)];
        ui.painter().add(egui::epaint::CubicBezierShape::from_points_stroke(bend, false, Color32::TRANSPARENT, stroke));
        ui.painter().add(egui::Shape::line(vec![at(-2.5, -6.5), at(-6.5, -2.5), at(-2.5, 1.5)], stroke));
        r
    })
    .inner
}

/// A question or warning in the middle of the window, over the tabs.
pub fn dialog(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut Ui)) {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, add);
}

/// A system dialog to pick a file, starting in `folder` or wherever the system likes.
pub fn file_dialog(title: impl Into<String>, folder: Option<&Path>) -> rfd::FileDialog {
    let d = rfd::FileDialog::new().set_title(title);
    match folder {
        Some(f) => d.set_directory(f),
        None => d,
    }
}

/// A titled card that fills the width it is given.
pub fn card<R>(ui: &mut Ui, title: &str, note: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::group(ui.style())
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(title).color(ACCENT));
                    if !note.is_empty() {
                        ui.label(RichText::new(note).small().color(MUTED));
                    }
                });
                ui.add_space(4.0);
                add(ui)
            })
            .inner
        })
        .inner
}

/// Where a value is in the save, for hover text.
pub fn offset_tip(off: usize, len: usize) -> String {
    format!("offset {off:#07X}, {len} byte{}", if len == 1 { "" } else { "s" })
}

/// Integer field. Returns the new value when the user changed it. A stored value above `max` can stay.
pub fn number(ui: &mut Ui, value: u32, max: u32, tip: &str) -> Option<u32> {
    let mut v = value;
    let field = egui::DragValue::new(&mut v).range(0..=max.max(value)).speed(1.0).update_while_editing(false);
    let r = ui.add(field).on_hover_text(format!("{tip}\nmax {max}"));
    (r.changed() && v != value).then_some(v)
}

/// A button that opens a menu.
pub fn drop_menu(ui: &mut Ui, label: &str, contents: impl FnOnce(&mut Ui)) {
    ui.menu_button(format!("{label} ⏷"), contents);
}

/// A row of chips to pick one of a few choices.
pub fn chips<T: Copy + PartialEq>(ui: &mut Ui, picked: &mut T, choices: &[(T, String)]) {
    for (value, name) in choices {
        let on = picked == value;
        let text = RichText::new(name).color(if on { Color32::WHITE } else { Color32::from_gray(180) });
        let fill = if on { ACCENT.linear_multiply(0.55) } else { Color32::TRANSPARENT };
        if ui.add(egui::Button::new(text).fill(fill)).clicked() {
            *picked = *value;
        }
    }
}

/// Lay out cells in as many equal columns as fit.
pub fn columns(ui: &mut Ui, id: &str, count: usize, min_width: f32, mut cell: impl FnMut(&mut Ui, usize)) {
    let gap = 12.0;
    let room = ui.available_width();
    let cols = (((room + gap) / (min_width + gap)) as usize).clamp(1, count.max(1));
    let width = (room - gap * (cols - 1) as f32) / cols as f32;
    egui::Grid::new(id).num_columns(cols).min_col_width(width).max_col_width(width).spacing([gap, 6.0]).show(
        ui,
        |ui| {
            for i in 0..count {
                ui.horizontal(|ui| cell(ui, i));
                if (i + 1) % cols == 0 {
                    ui.end_row();
                }
            }
        },
    );
}

/// Text on the left of a cell of this width, cut off if it is longer.
pub fn cell(ui: &mut Ui, width: f32, text: impl Into<egui::WidgetText>) {
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(width);
        ui.add(egui::Label::new(text).truncate());
    });
}

/// A row of a list to pick from, clickable across its whole width.
pub fn list_row(ui: &mut Ui, selected: bool, text: &str) -> egui::Response {
    let layout =
        egui::Layout::left_to_right(egui::Align::Center).with_main_justify(true).with_main_align(egui::Align::Min);
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, layout, |ui| ui.selectable_label(selected, text)).inner
}
