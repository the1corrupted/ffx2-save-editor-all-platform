//! The Unmapped Values window, for experiments: the parts of the save that no other part of the editor covers.

use crate::pop_out::Look;
use crate::widgets::{self, cell, list_row, offset_tip, MUTED, WARN};
use crate::App;
use eframe::egui::{self, DragValue, RichText, Ui};
use ffx2se_core::save::Save;
use ffx2se_core::unmapped::{self, Value, GROUPS};

const LOOK: Look = Look { id: "unmapped", title: "Unmapped Values", size: [1000.0, 700.0], min: [700.0, 360.0] };

/// The widths of the columns.
const ADDRESS: f32 = 76.0;
const NUMBER: f32 = 104.0;
const BIT: f32 = 24.0;

#[derive(Default)]
pub struct State {
    pub open: bool,
    /// Index into `GROUPS`, and whether it is the values that have a name.
    picked: (usize, bool),
    search: String,
    hide_zeros: bool,
}

impl App {
    pub fn unmapped_window(&mut self, ctx: &egui::Context) {
        if !self.unmapped.open || self.session.is_none() {
            self.unmapped.open = false;
            return;
        }
        let open = self.pop_out(ctx, &LOOK, |app, ui| {
            egui::Panel::bottom("save").show(ui, |ui| {
                ui.add_space(4.0);
                let waiting = app.session.as_ref().map_or(0, |s| {
                    let differs = |v: &&Value| v.read(&s.saved) != v.read(&s.file.save);
                    if s.unsaved() {
                        unmapped::values().iter().filter(differs).count()
                    } else {
                        0
                    }
                });
                app.save_row(ui, waiting);
            });
            let Some(s) = app.session.as_mut() else { return };
            if let Err(e) = show(ui, &mut app.unmapped, &mut s.file.save) {
                app.status = format!("That didn't work: {e}");
            }
        });
        self.unmapped.open &= open;
    }
}

fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let warning = "Nobody fully knows what these do. A wrong one can break quests, lock you out of places or stop the \
                   save from loading, so try it on a copy made with Save As.";
    ui.label(RichText::new(warning).color(WARN));
    ui.add_space(6.0);
    egui::Panel::left("groups").resizable(false).exact_size(220.0).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for (title, named) in [("Someone has an idea", true), ("Nobody knows", false)] {
                ui.label(RichText::new(title).small().color(MUTED));
                for (i, (name, _)) in GROUPS.iter().enumerate() {
                    let count = unmapped::in_group(i)[usize::from(!named)].len();
                    if count > 0 && list_row(ui, st.picked == (i, named), &format!("{name} ({count})")).clicked() {
                        st.picked = (i, named);
                        st.search.clear();
                    }
                }
                ui.add_space(8.0);
            }
        });
    });
    egui::CentralPanel::default().show(ui, |ui| table(ui, st, save)).inner
}

fn table(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    ui.horizontal(|ui| {
        let hint = "Search every group: name, 697 or 0x2B9";
        ui.add(egui::TextEdit::singleline(&mut st.search).hint_text(hint).desired_width(290.0));
        ui.checkbox(&mut st.hide_zeros, "Hide values that are 0");
    });
    let (group, named) = st.picked;
    let mut rows: Vec<&Value> = match st.search.trim() {
        "" => unmapped::in_group(group)[usize::from(!named)].clone(),
        search => unmapped::values().iter().filter(|v| v.matches(search)).collect(),
    };
    if st.hide_zeros {
        rows.retain(|v| v.read(save) != 0);
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        for (width, title) in [
            (ADDRESS, "Address"),
            (NUMBER, "Decimal"),
            (NUMBER, "Hex"),
            (8.0 * BIT, "Bits 7 to 0"),
            (200.0, "Might be"),
        ] {
            cell(ui, width, RichText::new(title).small().color(MUTED));
        }
    });
    ui.separator();
    if rows.is_empty() {
        ui.label(RichText::new("Nothing here fits.").color(MUTED));
        return Ok(());
    }
    let mut result = Ok(());
    let height = ui.spacing().interact_size.y;
    let scroll = egui::ScrollArea::vertical().id_salt(st.picked).auto_shrink([false; 2]);
    scroll.show_rows(ui, height, rows.len(), |ui, range| {
        for v in &rows[range] {
            let old = v.read(save);
            let new = ui.push_id(v.offset, |ui| row(ui, v, old)).inner;
            if new != old {
                result = v.write(save, new);
            }
        }
    });
    result
}

/// Something in a column of this width.
fn column<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let show = |ui: &mut Ui| {
        ui.set_min_size(size);
        add(ui)
    };
    ui.allocate_ui_with_layout(size, layout, show).inner
}

/// Draw a value. Returns what it is set to.
fn row(ui: &mut Ui, v: &Value, old: u32) -> u32 {
    const COVERED: &str = "Some of its bits have a field elsewhere in the editor. Only the others can be changed here.";
    let (mut new, tip) = (old, offset_tip(v.offset, v.size));
    ui.horizontal(|ui| {
        column(ui, ADDRESS, |ui| {
            ui.label(RichText::new(format!("0x{:05X}", v.offset)).monospace()).on_hover_text(&tip)
        });
        let digits = 2 * v.size;
        column(ui, NUMBER, |ui| {
            let mut decimal = f32::from_bits(old);
            if v.covered != 0 {
                ui.label(old.to_string()).on_hover_text(COVERED);
            } else if !v.float {
                let field = DragValue::new(&mut new).range(0..=v.max()).update_while_editing(false);
                ui.add(field).on_hover_text(format!("{tip}\nmax {}", v.max()));
            } else if ui.add(DragValue::new(&mut decimal).speed(0.1).update_while_editing(false)).changed() {
                new = decimal.to_bits();
            }
        });
        column(ui, NUMBER, |ui| {
            if v.covered != 0 {
                ui.label(format!("0x{old:0digits$X}")).on_hover_text(COVERED);
                return;
            }
            let mut hex = old;
            let field = DragValue::new(&mut hex).range(0..=v.max()).hexadecimal(digits, false, true).prefix("0x");
            if ui.add(field.update_while_editing(false)).on_hover_text(&tip).changed() {
                new = hex;
            }
        });
        column(ui, 8.0 * BIT, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for bit in (0..8).rev().filter(|_| v.size == 1) {
                column(ui, BIT, |ui| {
                    let mut on = old >> bit & 1 == 1;
                    let free = v.covered >> bit & 1 == 0;
                    let r = ui.add_enabled(free, egui::Checkbox::without_text(&mut on));
                    let r = r.on_hover_text(format!("bit {bit} of 0x{:05X}", v.offset));
                    if r.on_disabled_hover_text("This bit has a field elsewhere in the editor.").changed() {
                        new ^= 1 << bit;
                    }
                });
            }
        });
        let name = if v.name.is_empty() { RichText::new("No idea").color(MUTED) } else { RichText::new(&v.name) };
        ui.add(egui::Label::new(name).truncate());
    });
    new
}

/// The button that opens the window.
pub fn button(ui: &mut Ui, st: &mut State) {
    widgets::card(ui, "Unmapped values", "for experiments", |ui| {
        let tip = "Raw values of the save that have no field of their own yet";
        if ui.button("Show Them…").on_hover_text(tip).clicked() {
            st.open = !st.open;
        }
    });
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Draw one of the groups.
    pub fn draw_group(ui: &mut Ui, save: &mut Save) {
        let mut st = State { open: true, picked: (2, false), ..Default::default() };
        show(ui, &mut st, save).unwrap();
    }
}
