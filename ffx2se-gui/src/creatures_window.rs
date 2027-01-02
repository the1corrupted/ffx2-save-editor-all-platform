//! The Creatures window: the creatures in the party, their levels, stats and abilities, and adding new ones.

use crate::pop_out::{Look, Window};
use crate::widgets::{self, grouped, MUTED, WARN};
use crate::App;
use eframe::egui::{self, DragValue, RichText, Ui};
use ffx2se_core::about;
use ffx2se_core::creatures::{self, CHOICES, LONGEST_NAME, SLOTS, STAT_NAMES};
use ffx2se_core::inventory::{self, ACCESSORIES};
use ffx2se_core::names::{self, GARMENT_GRIDS};
use ffx2se_core::raw;
use ffx2se_core::save::Save;

const LOOK: Look =
    Look { id: "creatures", title: "Creatures - FFX-2 Save Editor", size: [1120.0, 760.0], min: [900.0, 480.0] };

pub struct State {
    pub open: bool,
    slot: usize,
    /// The list of creatures to add is shown instead of the picked one.
    adding: bool,
    /// Asking whether to let the picked one go.
    releasing: bool,
    /// The new name while it is typed.
    name: String,
    /// What to look for in the list of creatures to add.
    search: String,
    /// The number of the kind to add.
    picked: Option<usize>,
    level: u32,
}

impl Default for State {
    fn default() -> Self {
        State {
            open: false,
            slot: 0,
            adding: false,
            releasing: false,
            name: String::new(),
            search: String::new(),
            picked: None,
            level: 10,
        }
    }
}

impl State {
    pub fn show_slot(&mut self, slot: usize) {
        (self.slot, self.adding, self.releasing) = (slot, false, false);
    }
}

impl App {
    pub fn creatures_window(&mut self, ctx: &egui::Context) {
        let waiting = |app: &App| {
            let s = app.session.as_ref().filter(|s| s.unsaved());
            s.map_or(0, |s| creatures::lines(&s.saved, &s.file.save).len())
        };
        self.save_window(ctx, Window::Creatures, &LOOK, waiting, |app, ui| {
            let ui = &mut app.raw_bytes(ui, &raw::creature(app.creatures.slot));
            match app.session.as_mut() {
                Some(s) => show(ui, &mut app.creatures, &mut s.file.save),
                None => Ok(()),
            }
        });
    }
}

fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    widgets::untried(ui, "What this window does was worked out from the game's tables.");
    ui.add_space(6.0);
    egui::Panel::left("creature_list").exact_size(300.0).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for slot in 0..SLOTS {
                if widgets::list_row(ui, st.slot == slot && !st.adding, &title(save, slot)).clicked() {
                    st.show_slot(slot);
                }
            }
            ui.add_space(12.0);
            let room = (0..SLOTS).any(|i| !creatures::taken(save, i));
            let add = ui.add_enabled(room, egui::Button::new("Add a Creature…"));
            if add.on_disabled_hover_text("There is room for eight. Release one first.").clicked() {
                st.adding = true;
            }
        });
    });
    if st.releasing {
        release(ui, st, save)?;
    }
    let frame = egui::Frame::new().inner_margin(egui::Margin { left: 10, ..Default::default() });
    let area = egui::ScrollArea::vertical().auto_shrink([false; 2]);
    frame
        .show(ui, |ui| {
            area.show(ui, |ui| {
                if st.adding {
                    widgets::card(ui, "Add a Creature", "", |ui| adding(ui, st, save))
                } else {
                    creature(ui, st, save)
                }
            })
            .inner
        })
        .inner
}

/// Its kind, and its name if that is another one that the editor can read.
fn title(save: &Save, slot: usize) -> String {
    if !creatures::taken(save, slot) {
        return format!("{}  empty", slot + 1);
    }
    format!("{}  {}, level {}", slot + 1, full_name(save, slot), creatures::level(save, slot))
}

/// A name from a save in another language comes out as a row of odd signs.
fn is_readable(name: &str) -> bool {
    name == "????" || name.chars().all(|c| c.is_alphanumeric() || " -.'!&".contains(c))
}

fn full_name(save: &Save, slot: usize) -> String {
    let name = creatures::name(save, slot);
    let readable = is_readable(&name);
    match creatures::species(save, slot) {
        Some(kind) if kind.name == name || !readable || name.is_empty() => kind.name.to_owned(),
        Some(kind) => format!("{name} ({})", kind.name),
        None => name,
    }
}

fn release(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let story = creatures::species(save, st.slot).is_some_and(|k| k.is_story_character());
    let mut text = format!(
        "This lets {} go for good, with its level, abilities and name. Its accessories go back to the bag. Undo brings it back.",
        full_name(save, st.slot)
    );
    if story {
        text += " Players report that somebody from the story can't be recruited again after that.";
    }
    let Some(yes) = widgets::confirm(ui.ctx(), &text, "Release") else { return Ok(()) };
    st.releasing = false;
    if yes {
        creatures::release(save, st.slot)?;
    }
    Ok(())
}

/// In place of a name that gives something away.
const HIDDEN: &str = "Somebody";

fn adding(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    widgets::search(ui, &mut st.search, "creatures");
    widgets::spoilers_box(ui);
    let spoilers = widgets::spoilers(ui.ctx());
    // Who from the story can join gives something away.
    let hidden = |k: &creatures::Species| k.is_story_character() && !spoilers;
    let fits =
        |k: &creatures::Species, search: &str| widgets::found(search, &[if hidden(k) { HIDDEN } else { k.name }]);
    if !creatures::to_add().any(|k| fits(k, &st.search)) {
        widgets::nothing_matches(ui, &mut st.search);
    }
    let search = st.search.clone();
    egui::ScrollArea::vertical()
        .id_salt("kinds")
        .max_height((ui.available_height() - 90.0).max(160.0))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for kind in creatures::to_add().filter(|k| fits(k, &search)) {
                let name = if hidden(kind) {
                    HIDDEN
                } else if kind.name == "????" {
                    "????, probably Tidus"
                } else {
                    kind.name
                };
                let what = match (kind.is_story_character(), kind.is_listed()) {
                    (true, _) => ", from the story",
                    (_, false) => ", not on the list of Shinra's computer",
                    _ => "",
                };
                let text = format!("{name}  ({}{what})", kind.size());
                if widgets::list_row(ui, st.picked == Some(kind.id), &text).clicked() {
                    st.picked = Some(kind.id);
                }
            }
        });
    ui.add_space(4.0);
    if st.picked.and_then(|id| creatures::to_add().find(|k| k.id == id)).is_some_and(|k| k.is_story_character()) {
        let text = "The game may not notice that somebody from the story has joined this way.";
        ui.label(RichText::new(text).color(MUTED));
    }
    ui.horizontal(|ui| {
        ui.label("Level");
        ui.add(DragValue::new(&mut st.level).range(1..=99).update_while_editing(false));
        let room = (0..SLOTS).any(|i| !creatures::taken(save, i));
        let add = ui.add_enabled(room && st.picked.is_some(), egui::Button::new("Add"));
        let add = add.on_hover_text("Joins like one that was just caught. Your trap pods stay.");
        if add.on_disabled_hover_text("Pick a kind first. There is room for eight creatures.").clicked() {
            if let Some(kind) = st.picked {
                let slot = creatures::add(save, kind, st.level)?;
                st.show_slot(slot);
            }
        }
        Ok(())
    })
    .inner
}

fn creature(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let slot = st.slot;
    if !creatures::taken(save, slot) {
        ui.label(crate::widgets::heading("Nobody is here"));
        ui.label("Catch a creature in the game, or use Add a Creature… on the left.");
        return Ok(());
    }
    let Some(kind) = creatures::species(save, slot) else {
        ui.heading(creatures::name(save, slot));
        ui.label("The editor doesn't know this kind of creature, so it leaves it alone.");
        return Ok(());
    };
    let note = format!("size {}{}", kind.size(), if kind.is_story_character() { ", from the story" } else { "" });
    widgets::card(ui, &full_name(save, slot), &note, |ui| {
        named(ui, st, save)?;
        ui.add_space(6.0);
        numbers(ui, slot, save)
    })?;
    ui.add_space(10.0);
    let about = "Which of these the game allows for each creature is not known. Accessories come out of the bag, as they do for the girls.";
    widgets::card_with_hint(ui, "Equipment", "", about, |ui| equipment(ui, slot, save))?;
    ui.add_space(10.0);
    let about = "The four commands and four auto-abilities that it fights with. It has to know them first.";
    widgets::card_with_hint(ui, "In Use", "", about, |ui| chosen(ui, slot, save))?;
    ui.add_space(10.0);
    widgets::card_with_hint(ui, "Abilities", "", "What its kind can learn, and anything else that it knows.", |ui| {
        if ui.button("Learn All").clicked() {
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
            let about = about::ability(id).map_or(String::new(), |t| format!("{t}\n"));
            let works = if creatures::is_automatic(id) { ", works by itself" } else { "" };
            let tip = format!("{about}ability {id:#06X}{works}");
            if ui.checkbox(&mut on, creatures::ability_name(id)).on_hover_text(tip).changed() {
                result = creatures::learn(save, slot, id, on);
            }
        });
        result
    })
}

/// Its name, and the button to let it go.
fn named(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let slot = st.slot;
    ui.horizontal(|ui| {
        ui.label("Name");
        let id = ui.scope_id().with(("creature name", slot));
        // What is typed counts when the field is left, so that it is one step to undo.
        if !ui.memory(|m| m.has_focus(id)) {
            st.name = creatures::name(save, slot);
        }
        let r = ui.add(egui::TextEdit::singleline(&mut st.name).id(id).char_limit(LONGEST_NAME).desired_width(180.0));
        let r =
            r.on_hover_text(format!("Up to {LONGEST_NAME} letters, as long as the longest name that the game gives"));
        let done = r.lost_focus() && !ui.input(|i| i.key_pressed(egui::Key::Escape));
        if done && st.name != creatures::name(save, slot) {
            creatures::rename(save, slot, &st.name)?;
        }
        let original = creatures::original_name(save, slot);
        let can = !original.is_empty() && original != creatures::name(save, slot);
        let b = ui.add_enabled(can, egui::Button::new("Original Name"));
        if b.on_hover_text("The name it came with. The save keeps it.").clicked() {
            creatures::restore_name(save, slot);
        }
        ui.add_space(12.0);
        if ui.button("Release…").on_hover_text("Lets it go, to make room. Asks first.").clicked() {
            st.releasing = true;
        }
        Ok::<(), String>(())
    })
    .inner?;
    if !is_readable(&creatures::name(save, slot)) {
        let text = "This name is in letters that the editor can't read. It stays as it is until you type another one.";
        ui.label(RichText::new(text).color(MUTED));
    }
    Ok(())
}

fn equipment(ui: &mut Ui, slot: usize, save: &mut Save) -> Result<(), String> {
    let old = creatures::gear(save, slot);
    let mut new = old;
    let sphere = |i: usize| match i {
        0 => "None".to_owned(),
        i => names::worn_dressphere(0x5000 + i as u32).map_or_else(|| format!("{i:#X}"), str::to_owned),
    };
    let named = |list: &[&str], i: usize| list.get(i).map_or_else(|| format!("{i:#X}"), |n| (*n).to_owned());
    let spheres: Vec<_> = creatures::dresspheres().filter(|&d| creatures::owned(save, d)).collect();
    let grids: Vec<_> = (0..GARMENT_GRIDS.len()).filter(|&g| inventory::garment_grid(save, g) == Ok(true)).collect();
    let bag = ACCESSORIES.list(save)?;
    egui::Grid::new("creature equipment").num_columns(4).spacing([16.0, 6.0]).show(ui, |ui| {
        ui.label("Dressphere");
        let list = egui::ComboBox::from_id_salt("dressphere").selected_text(sphere(old.dressphere)).width(190.0);
        list.show_ui(ui, |ui| {
            for i in std::iter::once(0).chain(spheres) {
                ui.selectable_value(&mut new.dressphere, i, sphere(i));
            }
        });
        ui.label("Garment Grid");
        let now = named(&GARMENT_GRIDS, old.garment_grid);
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("grid").selected_text(now).width(190.0).show_ui(ui, |ui| {
                for i in grids {
                    let r = ui.selectable_value(&mut new.garment_grid, i, GARMENT_GRIDS[i]);
                    r.on_hover_text(about::garment_grid(i).unwrap_or_default());
                }
            });
            if let Some(text) = about::garment_grid(old.garment_grid) {
                widgets::hint(ui, &text);
            }
        });
        ui.end_row();
        for place in 0..2 {
            ui.label(format!("Accessory {}", place + 1));
            let now = old.accessories[place].map_or("None".into(), |i| named(ACCESSORIES.names, i));
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt(("accessory", place)).selected_text(now).width(190.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut new.accessories[place], None, "None");
                    for (i, count) in &bag {
                        let text = format!("{} ({count} in the bag)", ACCESSORIES.names[*i]);
                        let r = ui.selectable_value(&mut new.accessories[place], Some(*i), text);
                        r.on_hover_text(about::accessory(*i).unwrap_or_default());
                    }
                });
                if let Some(text) = old.accessories[place].and_then(about::accessory) {
                    widgets::hint(ui, &text);
                }
            });
        }
        ui.end_row();
    });
    if !creatures::grid_is_known(save, slot) {
        let text = "What this garment grid adds to a creature is not known, so the game may work out other stats.";
        ui.label(RichText::new(text).color(WARN));
    }
    if new != old {
        creatures::set_gear(save, slot, new)?;
    }
    Ok(())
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
            ui.label(RichText::new(format!("next level at {}", grouped(next))).color(MUTED));
        }
        ui.add_space(12.0);
        let [hp, mp] = creatures::condition(save, slot);
        let most = creatures::stats(save, slot);
        ui.label(format!("HP {} / {}   MP {mp} / {}", grouped(hp), grouped(most[0]), most[1]));
        if ui.add_enabled([hp, mp] != most[..2], egui::Button::new("Heal")).clicked() {
            creatures::heal(save, slot);
        }
        Ok::<(), String>(())
    })
    .inner?;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("TOTAL AND ADDED").small().color(MUTED));
        let text = "Total is what level, equipment and the added part give together.\n\nAdded is what a stat has gained for good. In the \
                    game that comes from feeding.\n\nThe (?) beside a stat has the calculation. Every division in it is \
                    rounded down.";
        widgets::hint(ui, text);
    });
    ui.add_space(4.0);
    let mut result = Ok(());
    widgets::columns(ui, "creature stats", STAT_NAMES.len(), 306.0, |ui, i| {
        widgets::cell_with_hint(ui, 126.0, STAT_NAMES[i], creatures::explain(save, slot, i).as_deref());
        widgets::cell(ui, 50.0, grouped(creatures::stats(save, slot)[i]));
        ui.label(RichText::new("added").small().color(MUTED));
        let tip = "Added for good, on top of level and equipment. In the game this comes from feeding it.";
        if let Some(n) = widgets::number(ui, creatures::bonus(save, slot, i), creatures::most_bonus(i), tip) {
            result = creatures::set_bonus(save, slot, i, n);
        }
    });
    result?;
    if creatures::grid_is_known(save, slot) && !creatures::agrees(save, slot) {
        let text = "These stats aren't what the game would work out from the level, so they stay as they are here.";
        ui.label(RichText::new(text).color(WARN));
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
                let list = egui::ComboBox::from_id_salt((automatic, place)).selected_text(text).width(125.0);
                list.show_ui(ui, |ui| {
                    ui.selectable_value(&mut pick, None, "None");
                    for &id in known.iter().filter(|&&id| creatures::is_automatic(id) == automatic) {
                        let r = ui.selectable_value(&mut pick, Some(id), creatures::ability_name(id));
                        if let Some(text) = about::ability(id) {
                            r.on_hover_text(text);
                        }
                    }
                });
                if let Some(text) = now.and_then(about::ability) {
                    widgets::hint(ui, text);
                }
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

    pub fn look_for(st: &mut State, name: &str) {
        st.search = name.into();
    }

    /// The window with one creature picked, whatever the clicks in the list say.
    pub fn draw(slot: usize) -> impl FnMut(&mut Ui, &mut Save) {
        let mut st = State { open: true, ..State::default() };
        move |ui, save| {
            (st.slot, st.adding) = (slot, false);
            show(ui, &mut st, save).unwrap();
        }
    }
}
