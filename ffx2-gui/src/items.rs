//! Items tab: items, accessories and key items.

use crate::widgets::{self, card, number, ACCENT, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2_core::inventory::{self, Bag, ACCESSORIES, ITEMS};
use ffx2_core::names::KEY_ITEMS;
use ffx2_core::save::Save;

const MAX: u32 = 99;

#[derive(Default)]
pub struct State {
    search: String,
    key_filter: String,
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let mut result = Ok(());
    egui::SidePanel::right("key_items").resizable(false).exact_width(210.0).show_inside(ui, |ui| {
        result = key_items(ui, &mut st.key_filter, save);
    });
    egui::CentralPanel::default().show_inside(ui, |ui| {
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
    card(ui, title, &note, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Set owned to 99").clicked() {
                sets.extend(list.iter().map(|&(i, _)| (i, MAX as u8)));
            }
            if ui.button("Get 99 of all").clicked() {
                sets.extend((0..bag.names.len()).map(|i| (i, MAX as u8)));
            }
            widgets::drop_menu(ui, "Add", |ui| {
                egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    ui.set_min_width(180.0);
                    for (i, name) in bag.names.iter().enumerate() {
                        if !list.iter().any(|&(have, _)| have == i) && ui.button(*name).clicked() {
                            sets.push((i, 1));
                            ui.close_menu();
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
    sets.into_iter().try_for_each(|(i, n)| bag.set(save, i, n))
}

fn key_items(ui: &mut Ui, filter: &mut String, save: &mut Save) -> Result<(), String> {
    ui.add_space(6.0);
    ui.label(RichText::new("Key Items").color(ACCENT));
    ui.add(egui::TextEdit::singleline(filter).hint_text("Filter…").desired_width(f32::INFINITY));
    if ui.button("Get All Al Bhed Primers").clicked() {
        (0..KEY_ITEMS.len())
            .filter(|&i| KEY_ITEMS[i].starts_with("Al Bhed"))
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
