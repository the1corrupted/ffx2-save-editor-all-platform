//! Items tab: items, accessories, key items and the coins of Sphere Break.

use crate::widgets::{self, card, card_with_hint, number, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::about;
use ffx2se_core::coins;
use ffx2se_core::inventory::{self, Bag, ACCESSORIES, ITEMS};
use ffx2se_core::names::KEY_ITEMS;
use ffx2se_core::pods;
use ffx2se_core::raw;
use ffx2se_core::save::Save;
use ffx2se_core::supplies;
use std::ops::Range;

const MAX: u32 = 99;

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Bag,
    Coins,
    Pods,
}

#[derive(Default)]
pub struct State {
    /// For items, accessories and key items.
    search: [String; 3],
    page: Page,
    /// Asking whether to take everything out of this bag.
    clearing: Option<usize>,
}

impl State {
    pub fn show_bag(&mut self) {
        self.page = Page::Bag;
    }

    pub fn show_coins(&mut self) {
        self.page = Page::Coins;
    }

    pub fn show_pods(&mut self) {
        self.page = Page::Pods;
    }

    pub fn raw(&self) -> Vec<Range<usize>> {
        match self.page {
            Page::Bag => raw::bag(),
            Page::Coins => raw::coins(),
            Page::Pods => raw::pods(),
        }
    }
}

const BAGS: [(&Bag, &str); 2] = [(&ITEMS, "Items"), (&ACCESSORIES, "Accessories")];
/// A bag wider than this shows its list in two columns.
const TWO_COLUMNS: f32 = 560.0;

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    ui.add_space(4.0);
    let pages = [(Page::Bag, "Bag"), (Page::Coins, "Sphere Break Coins"), (Page::Pods, "Trap Pods")];
    ui.horizontal(|ui| widgets::chips(ui, &mut st.page, &pages.map(|(p, name)| (p, name.to_string()))));
    ui.add_space(6.0);
    match st.page {
        Page::Bag => {}
        Page::Coins => return coins_card(ui, save),
        Page::Pods => return pods_card(ui, save),
    }
    if let Some((bag, title)) = st.clearing.and_then(|i| BAGS.get(i)) {
        let text = format!("This takes everything out of {title}. Undo brings it back.");
        match widgets::confirm(ui.ctx(), &text, "Clear") {
            Some(true) => bag.clear(save)?,
            Some(false) => {}
            None => return bags(ui, st, save),
        }
        st.clearing = None;
    }
    bags(ui, st, save)
}

fn bags(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let mut result = Ok(());
    ui.columns(3, |ui| {
        let [items, accessories, keys] = &mut st.search;
        for (i, search) in [items, accessories].into_iter().enumerate() {
            match bag_card(&mut ui[i], BAGS[i].0, BAGS[i].1, search, save) {
                Ok(true) => st.clearing = Some(i),
                Ok(false) => {}
                Err(e) => result = Err(e),
            }
        }
        if let Err(e) = key_items(&mut ui[2], keys, save) {
            result = Err(e);
        }
    });
    result
}

/// Returns whether to ask about clearing it.
fn bag_card(ui: &mut Ui, bag: &Bag, title: &str, search: &mut String, save: &mut Save) -> Result<bool, String> {
    let list = bag.list(save)?;
    // What to set, out of the drawing code.
    let mut sets: Vec<(usize, u8)> = Vec::new();
    let mut action = None;
    card(ui, title, &format!("{} of {}", list.len(), bag.names.len()), |ui| {
        widgets::search(ui, search, &title.to_lowercase());
        ui.horizontal_wrapped(|ui| {
            widgets::drop_menu(ui, "Actions", |ui| action = actions(ui, bag, save));
            widgets::drop_menu(ui, "Add", |ui| {
                egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    ui.set_min_width(180.0);
                    for (i, name) in bag.names.iter().enumerate() {
                        if list.iter().any(|&(have, _)| have == i) {
                            continue;
                        }
                        if ui.button(*name).on_hover_text(about(bag, i).unwrap_or_default()).clicked() {
                            sets.push((i, 1));
                            ui.close();
                        }
                    }
                });
            });
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt(title).auto_shrink([false; 2]).show(ui, |ui| {
            let shown: Vec<_> = list.iter().filter(|(i, _)| widgets::found(search, &[bag.names[*i]])).collect();
            if list.is_empty() {
                ui.label(RichText::new("None yet").color(MUTED));
            } else if shown.is_empty() {
                widgets::nothing_matches(ui, search);
            }
            let columns = if ui.available_width() > TWO_COLUMNS { 2 } else { 1 };
            let name_w = ((ui.available_width() / columns as f32) - 110.0).clamp(60.0, 190.0);
            let grid = egui::Grid::new(title).num_columns(3 * columns).striped(true).spacing([10.0, 4.0]);
            grid.show(ui, |ui| {
                for (n, &&(i, count)) in shown.iter().enumerate() {
                    widgets::cell_with_hint(ui, name_w, bag.names[i], about(bag, i).as_deref());
                    if let Some(n) = number(ui, count as u32, MAX, "How many the party has") {
                        sets.push((i, n as u8));
                    }
                    if ui.small_button("×").on_hover_text("Remove").clicked() {
                        sets.push((i, 0));
                    }
                    if (n + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });
        });
    });
    let clear = matches!(action, Some(Action::Clear));
    if let Some(action) = action {
        action.run(bag, save)?;
    }
    sets.into_iter().try_for_each(|(i, n)| bag.set(save, i, n))?;
    Ok(clear)
}

/// What something in a bag does.
fn about(bag: &Bag, i: usize) -> Option<String> {
    if *bag == ITEMS {
        about::item(i)
    } else {
        about::accessory(i)
    }
}

/// What the Actions menu does to a bag.
enum Action {
    /// This many of each of these, by their index. Never less than there is.
    Add(Vec<(usize, u8)>),
    /// Asks first, so this changes nothing yet.
    Clear,
    /// In the order of the game's own list, or backwards.
    Sort(bool),
}

impl Action {
    fn run(self, bag: &Bag, save: &mut Save) -> Result<(), String> {
        match self {
            Action::Add(list) if *bag == ITEMS => list.into_iter().try_for_each(|(i, n)| supplies::add(save, i, n)),
            Action::Add(list) => list.into_iter().try_for_each(|(i, n)| bag.set(save, i, n)),
            Action::Clear => Ok(()),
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
    entry(ui, true, "Max All", "99 of every kind there is.", Action::Add(all));
    let owned = list.iter().map(|&(i, _)| (i, MAX as u8)).collect();
    entry(ui, some, "Max Owned", "99 of each kind that the party has already.", Action::Add(owned));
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
                if ui.button("All of These").clicked() {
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
    entry(ui, "Clear…", "Takes everything out of this list. Asks first.", Action::Clear);
    picked
}

fn coins_card(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let counts: Vec<u8> = (0..coins::COUNT).map(|i| coins::count(save, i)).collect::<Result<_, _>>()?;
    let kinds = counts.iter().filter(|&&n| n > 0).count();
    let mut sets: Vec<(usize, u8)> = Vec::new();
    card(ui, "Sphere Break Coins", &format!("{kinds} of {}", coins::COUNT), |ui| {
        if ui.button("Max All").on_hover_text("99 of every coin").clicked() {
            sets.extend((0..coins::COUNT).map(|i| (i, coins::MOST)));
        }
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            ui.columns(3, |ui| {
                // Down the columns, as the game's own list goes.
                let rows = coins::COUNT.div_ceil(ui.len());
                for (i, &count) in counts.iter().enumerate() {
                    ui[i / rows].horizontal(|ui| {
                        let on_it = coins::number(i).unwrap_or(0);
                        widgets::cell(ui, 60.0, format!("Coin {}", i + 1));
                        widgets::cell(ui, 70.0, RichText::new(format!("shows {on_it}")).color(MUTED));
                        if let Some(n) = number(ui, count.into(), coins::MOST.into(), "how many the party has") {
                            sets.push((i, n as u8));
                        }
                    });
                }
            });
        });
    });
    sets.into_iter().try_for_each(|(i, n)| coins::set_count(save, i, n))
}

fn pods_card(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let mut list = pods::list(save);
    let had = list.clone();
    let about = "These catch creatures for the Fiend Arena.";
    card_with_hint(ui, "Trap Pods", &format!("{} of {}", list.len(), pods::ROOM), about, |ui| {
        let mut gone = None;
        for (i, size) in list.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                widgets::cell(ui, 60.0, format!("Pod {}", i + 1));
                widgets::chips(ui, size, &pods::SIZES.map(|(n, name)| (n, name.to_string())));
                if ui.small_button("×").on_hover_text("Remove").clicked() {
                    gone = Some(i);
                }
            });
        }
        if let Some(i) = gone {
            list.remove(i);
        }
        if ui.add_enabled(list.len() < pods::ROOM, egui::Button::new("Add a Pod")).clicked() {
            list.push(pods::SIZES[pods::SIZES.len() - 1].0);
        }
    });
    if list == had {
        return Ok(());
    }
    pods::set(save, &list)
}

fn key_items(ui: &mut Ui, search: &mut String, save: &mut Save) -> Result<(), String> {
    let has: Vec<bool> = (0..KEY_ITEMS.len()).map(|i| inventory::key_item(save, i)).collect::<Result<_, _>>()?;
    let note = format!("{} of {}", has.iter().filter(|h| **h).count(), KEY_ITEMS.len());
    let mut sets: Vec<(usize, bool)> = Vec::new();
    card(ui, "Key Items", &note, |ui| {
        widgets::search(ui, search, "key items");
        widgets::drop_menu(ui, "Actions", |ui| {
            for (text, start) in [
                ("Get All Al Bhed Primers", "Al Bhed"),
                ("Get All Crimson Spheres", "Crimson"),
                ("Get All Key Items", ""),
            ] {
                if ui.button(text).clicked() {
                    sets.extend((0..KEY_ITEMS.len()).filter(|&i| KEY_ITEMS[i].starts_with(start)).map(|i| (i, true)));
                    ui.close();
                }
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("key items").auto_shrink([false; 2]).show(ui, |ui| {
            let shown: Vec<usize> = (0..KEY_ITEMS.len()).filter(|&i| widgets::found(search, &[KEY_ITEMS[i]])).collect();
            if shown.is_empty() {
                widgets::nothing_matches(ui, search);
            }
            for i in shown {
                let mut on = has[i];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = widgets::HINT_GAP;
                    if ui.checkbox(&mut on, KEY_ITEMS[i]).changed() {
                        sets.push((i, on));
                    }
                    if let Some(text) = about::key_item(i) {
                        widgets::hint(ui, text);
                    }
                });
            }
        });
    });
    sets.into_iter().try_for_each(|(i, on)| inventory::set_key_item(save, i, on))
}
