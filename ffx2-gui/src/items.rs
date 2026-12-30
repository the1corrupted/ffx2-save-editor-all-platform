//! Items tab: items, accessories and key items.

use crate::widgets::{self, card, number, ACCENT, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2_core::inventory::{self, Bag, ACCESSORIES, ITEMS};
use ffx2_core::names::KEY_ITEMS;
use ffx2_core::save::Save;
use ffx2_core::supplies;

const MAX: u32 = 99;

#[derive(Default)]
pub struct State {
    search: String,
    key_filter: String,
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let mut result = Ok(());
    egui::Panel::right("key_items").resizable(false).exact_size(210.0).show(ui, |ui| {
        result = key_items(ui, &mut st.key_filter, save);
    });
    egui::CentralPanel::default().show(ui, |ui| {
        ui.add(egui::TextEdit::singleline(&mut st.search).hint_text("Find item…").desired_width(200.0));
        ui.add_space(6.0);
        ui.columns(2, |ui| {
            for (i, (bag, title)) in [(&ITEMS, "Items"), (&ACCESSORIES, "Accessories")].into_iter().enumerate() {
                if let Err(e) = bag_card(&mut ui[i], bag, title, &st.search, save) {
                    result = Err(e);
                }
            }
        });
    });
    result
}

fn bag_card(ui: &mut Ui, bag: &Bag, title: &str, search: &str, save: &mut Save) -> Result<(), String> {
    let list = bag.list(save)?;
    let note = format!("{} of {} kinds", list.len(), bag.names.len());
    let q = search.to_lowercase();
    // What to set, out of the drawing code.
    let mut sets: Vec<(usize, u8)> = Vec::new();
    let mut action = None;
    card(ui, title, &note, |ui| {
        ui.horizontal_wrapped(|ui| {
            widgets::drop_menu(ui, "Actions", |ui| action = actions(ui, bag, save));
            widgets::drop_menu(ui, "Add", |ui| {
                egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    ui.set_min_width(180.0);
                    for (i, name) in bag.names.iter().enumerate() {
                        if !list.iter().any(|&(have, _)| have == i) && ui.button(*name).clicked() {
                            sets.push((i, 1));
                            ui.close();
                        }
                    }
                });
            });
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt(title).auto_shrink([false; 2]).show(ui, |ui| {
            egui::Grid::new(title).num_columns(3).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                for &(i, count) in list.iter().filter(|(i, _)| bag.names[*i].to_lowercase().contains(&q)) {
                    widgets::cell(ui, 170.0, bag.names[i]);
                    if let Some(n) = number(ui, count as u32, MAX, "how many the party has") {
                        sets.push((i, n as u8));
                    }
                    if ui.small_button("×").on_hover_text("Remove").clicked() {
                        sets.push((i, 0));
                    }
                    ui.end_row();
                }
            });
            if list.is_empty() {
                ui.label(RichText::new("None yet").color(MUTED));
            }
        });
    });
    if let Some(action) = action {
        action.run(bag, save)?;
    }
    sets.into_iter().try_for_each(|(i, n)| bag.set(save, i, n))
}

/// What the Actions menu does to a bag.
enum Action {
    /// This many of each of these, by their index. Never less than there is.
    Add(Vec<(usize, u8)>),
    Clear,
    /// In the order of the game's own list, or backwards.
    Sort(bool),
}

impl Action {
    fn run(self, bag: &Bag, save: &mut Save) -> Result<(), String> {
        match self {
            Action::Add(list) if *bag == ITEMS => list.into_iter().try_for_each(|(i, n)| supplies::add(save, i, n)),
            Action::Add(list) => list.into_iter().try_for_each(|(i, n)| bag.set(save, i, n)),
            Action::Clear => bag.clear(save),
            Action::Sort(backwards) => bag.sort(save, backwards),
        }
    }
}

fn actions(ui: &mut Ui, bag: &Bag, save: &Save) -> Option<Action> {
    let mut picked = None;
    let mut entry = |ui: &mut Ui, enabled: bool, text: &str, tip: &str, action: Action| {
        if ui.add_enabled(enabled, egui::Button::new(text)).on_hover_text(tip).clicked() {
            picked = Some(action);
            ui.close();
        }
    };
    let list = bag.list(save).unwrap_or_default();
    let (all, some) = ((0..bag.names.len()).map(|i| (i, MAX as u8)).collect(), !list.is_empty());
    entry(ui, true, "Get 99 of All", "Every kind there is.", Action::Add(all));
    let owned = list.iter().map(|&(i, _)| (i, MAX as u8)).collect();
    entry(ui, some, "Set Owned to 99", "Only what the party has already.", Action::Add(owned));
    if *bag == ITEMS {
        let lacks = supplies::lacking(save).unwrap_or_default();
        let tip = match lacks.as_slice() {
            [] => "The party has all that the developers had at this point of the story.".into(),
            lacks => lacks.iter().map(|&(i, n)| format!("+{n} {}", bag.names[i])).collect::<Vec<_>>().join("\n"),
        };
        let r = ui.add_enabled(!lacks.is_empty(), egui::Button::new("Add Suggested Missing Items"));
        if r.on_hover_text(&tip).on_disabled_hover_text(&tip).clicked() {
            picked = Some(Action::Add(lacks));
            ui.close();
        }
        ui.separator();
        for kind in supplies::KINDS {
            let items = kind.first..=kind.last;
            ui.menu_button(format!("{} ⏵", kind.name), |ui| {
                let all = items.clone().map(|i| (i, kind.count)).collect();
                if ui.button(RichText::new("All of these").strong()).clicked() {
                    picked = Some(Action::Add(all));
                    ui.close();
                }
                egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    for i in items {
                        if ui.button(format!("+{} {}", kind.count, bag.names[i])).clicked() {
                            picked = Some(Action::Add(vec![(i, kind.count)]));
                            ui.close();
                        }
                    }
                });
            });
        }
    }
    ui.separator();
    let mut entry = |ui: &mut Ui, text: &str, tip: &str, action: Action| {
        if ui.add_enabled(some, egui::Button::new(text)).on_hover_text(tip).clicked() {
            picked = Some(action);
            ui.close();
        }
    };
    let tip = "Moves them in the save too, so the game shows them in this order.";
    entry(ui, "Sort by Type", tip, Action::Sort(false));
    entry(ui, "Sort by Type, Backwards", tip, Action::Sort(true));
    entry(ui, "Clear", "Takes everything out of this list.", Action::Clear);
    picked
}

fn key_items(ui: &mut Ui, filter: &mut String, save: &mut Save) -> Result<(), String> {
    ui.add_space(6.0);
    ui.label(RichText::new("Key Items").color(ACCENT));
    ui.add(egui::TextEdit::singleline(filter).hint_text("Filter…").desired_width(f32::INFINITY));
    let mut get = None;
    widgets::drop_menu(ui, "Actions", |ui| {
        for (text, start) in
            [("Get All Al Bhed Primers", "Al Bhed"), ("Get All Crimson Spheres", "Crimson"), ("Get All Key Items", "")]
        {
            if ui.button(text).clicked() {
                get = Some(start);
                ui.close();
            }
        }
    });
    if let Some(start) = get {
        (0..KEY_ITEMS.len())
            .filter(|&i| KEY_ITEMS[i].starts_with(start))
            .try_for_each(|i| inventory::set_key_item(save, i, true))?;
    }
    ui.separator();
    let q = filter.to_lowercase();
    let scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]);
    scroll
        .show(ui, |ui| {
            for (i, name) in KEY_ITEMS.iter().enumerate().filter(|(_, n)| n.to_lowercase().contains(&q)) {
                let mut on = inventory::key_item(save, i)?;
                if ui.checkbox(&mut on, *name).changed() {
                    inventory::set_key_item(save, i, on)?;
                }
            }
            Ok(())
        })
        .inner
}
