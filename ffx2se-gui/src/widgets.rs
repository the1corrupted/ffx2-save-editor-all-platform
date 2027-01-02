//! Small reusable widgets, in the look of the FFX Save Editor.

use crate::palette;
use eframe::egui::{self, Color32, FontFamily, RichText, Ui};
pub use ffx2se_core::about::grouped;
use std::path::Path;

/// Headings are neutral and stand out by their size. Catppuccin's style guide gives them Text and Subtext.
const HEADING: Color32 = palette::TEXT;
const SUBHEADING: Color32 = palette::SUBTEXT1;
/// As text, this is only for what opens a window. Text of buttons that do something is neutral.
pub const ACCENT: Color32 = palette::BLUE;
pub const OK: Color32 = palette::GREEN;
pub const WARN: Color32 = palette::YELLOW;
/// For what is worth a look, but does no harm.
pub const REVIEW: Color32 = palette::SUBTEXT1;
pub const RED: Color32 = palette::RED;
pub const MUTED: Color32 = palette::SUBTEXT0;

/// The editor's three font sizes: 8, 10 and 13 points. egui counts in pixels at 96 dpi, of which a point has 4/3.
/// `startup::style` gives them to egui's text styles, so `.small()`, `.heading()` or nothing picks one. Big is for
/// headings. Small is for the titles of columns, counts, and labels in drawings, never for what one has to read
/// before doing something.
pub const SMALL: f32 = 8.0 * 4.0 / 3.0;
pub const NORMAL: f32 = 10.0 * 4.0 / 3.0;
pub const BIG: f32 = 13.0 * 4.0 / 3.0;

/// The space between the buttons of the top bar, wide enough that a click just beside one doesn't hit the next.
pub const BAR_GAP: f32 = 12.0;

/// A line with the wider space that sets groups of buttons apart.
pub fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(BAR_GAP, 16.0), egui::Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), egui::Stroke::new(1.0_f32, palette::SURFACE1));
}

/// A button with a curved arrow: to the left for undo, or to the right for redo. As high as the buttons with text.
pub fn arrow_button(ui: &mut Ui, enabled: bool, name: &str, right: bool) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let size = egui::vec2(36.0, ui.spacing().interact_size.y);
        let r = ui.add(egui::Button::new("").min_size(size));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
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

/// The name of the font for `bold`, which `startup::style` loads. egui's own `strong` only changes the color.
pub const BOLD: &str = "bold";

/// Bold text: for the name of what follows, and where a term of the game is explained.
pub fn bold(text: impl Into<String>) -> RichText {
    RichText::new(text).family(FontFamily::Name(BOLD.into())).color(palette::TEXT)
}

/// The heading of a page or window.
pub fn heading(text: impl Into<String>) -> RichText {
    RichText::new(text).heading().color(HEADING)
}

/// A heading within a page or window, such as the title of a card.
pub fn subheading(text: impl Into<String>) -> RichText {
    RichText::new(text).heading().color(SUBHEADING)
}

/// The text of a button that opens a window.
pub fn window_text(text: impl Into<String>) -> RichText {
    RichText::new(text).color(ACCENT)
}

/// How wide the (?) is, as in the FFX Save Editor.
const QUESTION_MARK: f32 = 15.0;

/// A (?) that explains the thing beside it, on a click or when pointed at. It is the sign of the FFX Save Editor: a question mark
/// in a filled circle, drawn because Unicode has no such character.
pub fn hint(ui: &mut Ui, text: &str) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(egui::Vec2::splat(QUESTION_MARK), egui::Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Explain"));
    ui.painter().circle_filled(rect.center(), QUESTION_MARK / 2.0, palette::QUESTION);
    let font = egui::TextStyle::Small.resolve(ui.style());
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "?", font, palette::TEXT);
    let show = |ui: &mut Ui| {
        ui.set_max_width(380.0);
        ui.label(crate::help::styled(text));
    };
    egui::Popup::from_toggle_button_response(&r).show(show);
    if egui::Popup::is_any_open(ui.ctx()) {
        return r;
    }
    r.on_hover_ui(show)
}

/// Text on the left of a cell of this width, with a (?) right behind it if there is something to explain.
pub fn cell_with_hint(ui: &mut Ui, width: f32, text: &str, about: Option<&str>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = HINT_GAP;
        let size = egui::vec2(width, ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(width);
            let Some(about) = about else {
                ui.add(egui::Label::new(text).truncate());
                return;
            };
            let room = width - QUESTION_MARK - HINT_GAP;
            let job = egui::WidgetText::from(text).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                room,
                egui::TextStyle::Body,
            );
            ui.scope(|ui| {
                ui.set_max_width(room.min(job.size().x + 1.0));
                ui.add(egui::Label::new(text).truncate());
            });
            hint(ui, about);
        });
    });
}

/// Between a thing and its (?).
pub const HINT_GAP: f32 = 5.0;

/// The box to search a list with, as wide as its list: `what` is what it searches. Ctrl+F goes to it, and Esc clears it.
pub fn search(ui: &mut Ui, text: &mut String, what: &str) {
    ui.horizontal(|ui| {
        let clear = 24.0;
        let width = (ui.available_width() - clear - ui.spacing().item_spacing.x).max(60.0);
        let r = ui.add(egui::TextEdit::singleline(text).hint_text(format!("Search {what}…")).desired_width(width));
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            r.request_focus();
        }
        // egui takes the focus away with Esc.
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            text.clear();
        }
        let b = ui.add_enabled(!text.is_empty(), egui::Button::new("×").min_size(egui::vec2(clear, 0.0)));
        if b.on_hover_text("Clear the search").clicked() {
            text.clear();
        }
    });
}

/// Whether one of these texts has what is searched for. Capitals and spaces around it don't matter.
pub fn found(search: &str, texts: &[&str]) -> bool {
    let q = search.trim().to_lowercase();
    texts.iter().any(|t| t.to_lowercase().contains(&q))
}

/// In place of a list in which nothing fits the search.
pub fn nothing_matches(ui: &mut Ui, search: &mut String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Nothing matches.").color(MUTED));
        if !search.trim().is_empty() && ui.button("Clear the search").clicked() {
            search.clear();
        }
    });
}

/// A bar of `need` blocks, as many of them filled as are done. With many, one block stands for several.
pub fn blocks(ui: &mut Ui, done: i64, need: i64, color: Color32) {
    const MOST: i64 = 20;
    if need <= 0 {
        return;
    }
    let worth = (need + MOST - 1) / MOST;
    let count = (need + worth - 1) / worth;
    let filled = if done >= need { count } else { done.max(0) / worth };
    let size = egui::vec2(9.0, 9.0);
    let gap = 2.0;
    let (rect, r) =
        ui.allocate_exact_size(egui::vec2(count as f32 * (size.x + gap) - gap, size.y), egui::Sense::hover());
    for i in 0..count {
        let at = egui::Rect::from_min_size(rect.min + egui::vec2(i as f32 * (size.x + gap), 0.0), size);
        let stroke = egui::Stroke::new(1.0_f32, if i < filled { color } else { palette::OVERLAY0 });
        let fill = if i < filled { color } else { Color32::TRANSPARENT };
        ui.painter().rect(at, 2.0, fill, stroke, egui::StrokeKind::Inside);
    }
    let each = if worth > 1 { format!(". One block is {worth}") } else { String::new() };
    r.on_hover_text(format!("{done} of {need}{each}"));
}

/// An "Are you sure?" before something that takes a lot away. Returns the answer once there is one.
pub fn confirm(ctx: &egui::Context, text: &str, yes: &str) -> Option<bool> {
    let mut answer = None;
    dialog(ctx, "Are you sure?", |ui| {
        ui.set_max_width(420.0);
        ui.label(text);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button(yes).clicked() {
                answer = Some(true);
            }
            if ui.button("Cancel").clicked() {
                answer = Some(false);
            }
        });
    });
    answer
}

/// A question or warning in the middle of the window, over the tabs.
pub fn dialog(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut Ui)) {
    egui::Window::new(heading(title))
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

/// Above everything that nobody has tried in the game.
pub const UNTRIED: &str = "Not tried in the game yet, so use Save As with a free slot.";

/// That line, with a (?) for what else there is to know.
pub fn untried(ui: &mut Ui, about: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(UNTRIED).color(MUTED));
        hint(ui, about);
    });
}

/// Whether texts that give the story away are shown. This is one choice for all of the app, until it is closed.
pub fn spoilers(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(spoilers_id())).unwrap_or(false)
}

/// The checkbox for that.
pub fn spoilers_box(ui: &mut Ui) {
    let mut on = spoilers(ui.ctx());
    let r = ui.checkbox(&mut on, "Show spoilers");
    if r.on_hover_text("Shows names and texts that give something away, in every tab and window.").changed() {
        ui.ctx().data_mut(|d| d.insert_temp(spoilers_id(), on));
    }
}

fn spoilers_id() -> egui::Id {
    egui::Id::unique("show spoilers")
}

/// The buttons, or the lines of an Actions menu, that tick or untick a whole list. `listed` says how many of `total` the search and
/// the filters leave. Returns the value of the one that was clicked.
pub fn mark_all<T: Copy>(ui: &mut Ui, listed: usize, total: usize, choices: &[(&str, T)]) -> Option<T> {
    let (which, tip) = if listed == total {
        ("All", format!("All {total}"))
    } else {
        ("Listed", format!("Only the {listed} that the list shows now"))
    };
    let mut picked = None;
    for &(name, value) in choices {
        if ui.button(format!("Mark {which} as {name}")).on_hover_text(&tip).clicked() {
            picked = Some(value);
        }
    }
    picked
}

/// A titled card that fills the width it is given. The note is for a count or a state, never for an explanation.
pub fn card<R>(ui: &mut Ui, title: &str, note: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with_hint(ui, title, note, "", add)
}

/// A card with a (?) for what there is to know about it.
pub fn card_with_hint<R>(ui: &mut Ui, title: &str, note: &str, about: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::group(ui.style())
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(subheading(title));
                    if !note.is_empty() {
                        ui.label(RichText::new(note).color(MUTED));
                    }
                    if !about.is_empty() {
                        hint(ui, about);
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
    let field =
        field.custom_formatter(|n, _| grouped(n as u32)).custom_parser(|s| s.replace([',', ' '], "").parse().ok());
    let r = ui.add(field).on_hover_text(format!("{tip}\nmax {}", grouped(max)));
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
        let text = RichText::new(name).color(if on { palette::TEXT } else { palette::SUBTEXT1 });
        let fill = if on { palette::picked() } else { Color32::TRANSPARENT };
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
    cell_of(ui, width, |ui| {
        ui.add(egui::Label::new(text).truncate());
    });
}

/// Something on the left of a cell of this width.
pub fn cell_of(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(width);
        add(ui);
    });
}

/// A row of a list to pick from, clickable across its whole width.
pub fn list_row(ui: &mut Ui, selected: bool, text: &str) -> egui::Response {
    let layout =
        egui::Layout::left_to_right(egui::Align::Center).with_main_justify(true).with_main_align(egui::Align::Min);
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, layout, |ui| ui.selectable_label(selected, text)).inner
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All text on screen after some events, with a (?) at the top left.
    fn with_hint(ctx: &egui::Context, events: Vec<egui::Event>) -> String {
        let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
            hint(ui, "What it does");
        });
        output.textures_delta.clear();
        let text = output.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_string()),
            _ => None,
        });
        text.collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn a_question_mark_explains_when_pointed_at_and_stays_after_a_click() {
        let ctx = egui::Context::default();
        crate::startup::style(&ctx);
        ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
        let (on_it, away) = (egui::pos2(7.0, 7.0), egui::pos2(300.0, 300.0));
        let look = |events: Vec<egui::Event>| {
            with_hint(&ctx, events);
            // Long enough for the pointer to count as still.
            for _ in 0..30 {
                with_hint(&ctx, vec![]);
            }
            with_hint(&ctx, vec![]).contains("What it does")
        };
        assert!(!look(vec![egui::Event::PointerMoved(away)]));
        assert!(look(vec![egui::Event::PointerMoved(on_it)]));
        assert!(!look(vec![egui::Event::PointerMoved(away)]));
        look(vec![egui::Event::PointerMoved(on_it)]);
        for pressed in [true, false] {
            let (button, modifiers) = (egui::PointerButton::Primary, Default::default());
            look(vec![egui::Event::PointerButton { pos: on_it, button, pressed, modifiers }]);
        }
        assert!(look(vec![egui::Event::PointerMoved(away)]), "a click keeps it open");
    }

    #[test]
    fn a_search_ignores_capitals_and_spaces_around_it() {
        assert!(found(" pot ", &["Hi-Potion"]) && found("", &["x"]) && found("B", &["a", "b"]));
        assert!(!found("potion x", &["Hi-Potion"]));
    }
}
