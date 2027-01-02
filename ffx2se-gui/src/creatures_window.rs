//! The Creatures window: the creatures in the party, their levels, stats and abilities, and adding new ones.

use crate::pop_out::Look;
use crate::widgets::{self, MUTED, WARN};
use crate::App;
use eframe::egui::{self, DragValue, RichText, Ui};
use ffx2se_core::creatures::{self, CHOICES, SLOTS, STAT_NAMES};
use ffx2se_core::save::Save;

const LOOK: Look =
    Look { id: "creatures", title: "Creatures - FFX-2 Save Editor", size: [1120.0, 760.0], min: [900.0, 480.0] };

pub struct State {
    pub open: bool,
    slot: usize,
    /// What to look for in the list of creatures to add.
    search: String,
    /// The number of the kind to add.
    picked: Option<usize>,
    level: u32,
}

impl Default for State {
    fn default() -> Self {
        State { open: false, slot: 0, search: String::new(), picked: None, level: 10 }
    }
}

impl App {
    pub fn creatures_window(&mut self, ctx: &egui::Context) {
        if !self.creatures.open || self.session.is_none() {
            self.creatures.open = false;
            return;
        }
        let open = self.pop_out(ctx, &LOOK, |app, ui| {
            egui::Panel::bottom("creatures_save").show(ui, |ui| {
                ui.add_space(4.0);
                let waiting = app.session.as_ref().filter(|s| s.unsaved());
                let waiting = waiting.map_or(0, |s| creatures::lines(&s.saved, &s.file.save).len());
                app.save_row(ui, waiting);
            });
            let Some(s) = app.session.as_mut() else { return };
            if let Err(e) = show(ui, &mut app.creatures, &mut s.file.save) {
                app.status = format!("That didn't work: {e}");
            }
        });
        self.creatures.open &= open;
    }
}

/// The button that opens the window.
pub fn button(ui: &mut Ui, st: &mut State) {
    let tip = "Opens a window of its own: the creatures in your party, with levels, stats and abilities";
    if ui.button("Creatures…").on_hover_text(tip).clicked() {
        st.open = !st.open;
    }
}

fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let note = "Worked out from the game's tables and not tried in the game yet, so use Save As with a free slot.";
    ui.label(RichText::new(note).color(WARN));
    ui.add_space(6.0);
    let mut result = Ok(());
    egui::Panel::left("creature_list").exact_size(300.0).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for slot in 0..SLOTS {
                if widgets::list_row(ui, st.slot == slot, &title(save, slot)).clicked() {
                    st.slot = slot;
                }
            }
            ui.add_space(12.0);
            result = widgets::card(ui, "Add a creature", "", |ui| adding(ui, st, save));
        });
    });
    result?;
    let frame = egui::Frame::new().inner_margin(egui::Margin { left: 10, ..Default::default() });
    let area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
    frame.show(ui, |ui| area.show(ui, |ui| creature(ui, st.slot, save)).inner).inner
}

fn title(save: &Save, slot: usize) -> String {
    if !creatures::taken(save, slot) {
        return format!("{}  empty", slot + 1);
    }
    format!("{}  {}, level {}", slot + 1, creatures::name(save, slot), creatures::level(save, slot))
}

fn adding(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    ui.add(egui::TextEdit::singleline(&mut st.search).hint_text("Search").desired_width(f32::INFINITY));
    let search = st.search.to_lowercase();
    egui::ScrollArea::vertical().id_salt("kinds").max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
        for kind in creatures::to_add().filter(|k| k.name.to_lowercase().contains(&search)) {
            let text = format!("{}  ({})", kind.name, kind.size());
            if widgets::list_row(ui, st.picked == Some(kind.id), &text).clicked() {
                st.picked = Some(kind.id);
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label("Level");
        ui.add(DragValue::new(&mut st.level).range(1..=99).update_while_editing(false));
        let room = (0..SLOTS).any(|i| !creatures::taken(save, i));
        let add = ui.add_enabled(room && st.picked.is_some(), egui::Button::new("Add"));
        let add = add.on_hover_text("Joins like one that was just caught. Your trap pods stay.");
        if add.on_disabled_hover_text("Pick a kind first. There is room for eight creatures.").clicked() {
            if let Some(kind) = st.picked {
                st.slot = creatures::add(save, kind, st.level)?;
            }
        }
        Ok(())
    })
    .inner
}

fn creature(ui: &mut Ui, slot: usize, save: &mut Save) -> Result<(), String> {
    if !creatures::taken(save, slot) {
        ui.heading("Nobody is here");
        ui.label("Catch a creature in the game, or add one from the list on the left.");
        return Ok(());
    }
    let Some(kind) = creatures::species(save, slot) else {
        ui.heading(creatures::name(save, slot));
        ui.label("The editor doesn't know this kind of creature, so it leaves it alone.");
        return Ok(());
    };
    let mut worn = creatures::worn(save, slot).join(", ");
    if !worn.is_empty() {
        worn = format!(", wears {worn}");
    }
    let title = format!("{}, size {}{worn}", kind.name, kind.size());
    widgets::card(ui, &creatures::name(save, slot), &title, |ui| numbers(ui, slot, save))?;
    ui.add_space(10.0);
    widgets::card(ui, "In use", "four commands and four auto-abilities", |ui| chosen(ui, slot, save))?;
    ui.add_space(10.0);
    widgets::card(ui, "Abilities", "what its kind can learn, and anything else it knows", |ui| {
        if ui.button("Learn all of its kind").clicked() {
            creatures::learn_all(save, slot)?;
        }
        ui.add_space(6.0);
        let mut list: Vec<u16> = kind.first.iter().chain(kind.more).copied().collect();
        list.extend(creatures::abilities(save, slot));
        list.sort_unstable();
        list.dedup();
        let mut result = Ok(());
        widgets::columns(ui, "creature abilities", list.len(), 190.0, |ui, i| {
            let id = list[i];
            let mut on = creatures::knows(save, slot, id);
            let tip =
                format!("ability {id:#06X}{}", if creatures::is_automatic(id) { ", works by itself" } else { "" });
            if ui.checkbox(&mut on, creatures::ability_name(id)).on_hover_text(tip).changed() {
                result = creatures::learn(save, slot, id, on);
            }
        });
        result
    })
}

fn numbers(ui: &mut Ui, slot: usize, save: &mut Save) -> Result<(), String> {
    ui.horizontal(|ui| {
        ui.label("Level");
        let mut level = creatures::level(save, slot);
        let old = level;
        if ui.add(DragValue::new(&mut level).range(1..=99).update_while_editing(false)).changed() && level != old {
            creatures::set_level(save, slot, level)?;
        }
        ui.add_space(12.0);
        ui.label("Experience");
        let (experience, next) = creatures::experience(save, slot);
        if let Some(n) = widgets::number(ui, experience, u32::MAX, "The level follows") {
            creatures::set_experience(save, slot, n)?;
        }
        if next > 0 {
            ui.label(RichText::new(format!("next level at {next}")).color(MUTED));
        }
        ui.add_space(12.0);
        let [hp, mp] = creatures::condition(save, slot);
        let most = creatures::stats(save, slot);
        ui.label(format!("HP {hp} / {}   MP {mp} / {}", most[0], most[1]));
        if ui.add_enabled([hp, mp] != most[..2], egui::Button::new("Heal")).clicked() {
            creatures::heal(save, slot);
        }
        Ok::<(), String>(())
    })
    .inner?;
    ui.add_space(8.0);
    let mut result = Ok(());
    widgets::columns(ui, "creature stats", STAT_NAMES.len(), 290.0, |ui, i| {
        widgets::cell(ui, 110.0, STAT_NAMES[i]);
        widgets::cell(ui, 50.0, creatures::stats(save, slot)[i].to_string());
        ui.label(RichText::new("added").small().color(MUTED));
        let tip = "Added for good, on top of level and equipment. In the game this comes from feeding it.";
        if let Some(n) = widgets::number(ui, creatures::bonus(save, slot, i), creatures::most_bonus(i), tip) {
            result = creatures::set_bonus(save, slot, i, n);
        }
    });
    result?;
    if !creatures::agrees(save, slot) {
        let text = "These stats aren't what the game would work out from the level, so they stay as they are here.";
        ui.label(RichText::new(text).small().color(WARN));
    }
    Ok(())
}

fn chosen(ui: &mut Ui, slot: usize, save: &mut Save) -> Result<(), String> {
    let known = creatures::abilities(save, slot);
    for (automatic, title) in [(false, "Commands"), (true, "Auto-abilities")] {
        ui.horizontal(|ui| {
            widgets::cell(ui, 100.0, title);
            for place in 0..CHOICES {
                let now = creatures::chosen(save, slot, automatic)[place];
                let mut pick = now;
                let text = now.map_or("None", creatures::ability_name);
                let list = egui::ComboBox::from_id_salt((automatic, place)).selected_text(text).width(140.0);
                list.show_ui(ui, |ui| {
                    ui.selectable_value(&mut pick, None, "None");
                    for &id in known.iter().filter(|&&id| creatures::is_automatic(id) == automatic) {
                        ui.selectable_value(&mut pick, Some(id), creatures::ability_name(id));
                    }
                });
                match pick {
                    _ if pick == now => {}
                    Some(id) => creatures::set_chosen(save, slot, place, id)?,
                    None => creatures::clear_chosen(save, slot, automatic, place),
                }
            }
            Ok::<(), String>(())
        })
        .inner?;
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn draw() -> impl FnMut(&mut Ui, &mut Save) {
        let mut st = State { open: true, ..State::default() };
        move |ui, save| show(ui, &mut st, save).unwrap()
    }
}
