//! Dresspheres tab: how many of each dressphere the party has, and its garment grids.

use crate::grid_window;
use crate::widgets::{card, columns, number};
use eframe::egui::{self, Ui};
use ffx2_core::inventory;
use ffx2_core::names::{DRESSPHERES, GARMENT_GRIDS};
use ffx2_core::save::Save;

pub fn show(ui: &mut Ui, save: &mut Save, window: &mut grid_window::State, waiting: usize) -> Result<(), String> {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        grid_window::button(ui, window, waiting);
        ui.label(
            egui::RichText::new("What is on each grid, who wears it, and the abilities of each dressphere.").small(),
        );
    });
    ui.add_space(6.0);
    let mut result = Ok(());
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        result = dresspheres(ui, save).and_then(|()| {
            ui.add_space(10.0);
            garment_grids(ui, save)
        });
    });
    result
}

fn dresspheres(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let mut sets = Vec::new();
    card(ui, "Dresspheres", "how many the party has", |ui| {
        if ui.button("Get All Dresspheres").on_hover_text("One of each that the party lacks.").clicked() {
            let lacks = |&i: &usize| inventory::dressphere(save, i) == Ok(0);
            sets.extend((1..DRESSPHERES.len()).filter(lacks).map(|i| (i, 1)));
        }
        ui.add_space(4.0);
        columns(ui, "dresspheres", DRESSPHERES.len() - 1, 200.0, |ui, i| {
            let i = i + 1;
            let Ok(count) = inventory::dressphere(save, i) else { return };
            if let Some(n) = number(ui, count as u32, 255, "a new one is 1") {
                sets.push((i, n as u8));
            }
            let text = egui::RichText::new(DRESSPHERES[i]);
            ui.label(if count > 0 { text.strong() } else { text });
        });
    });
    sets.into_iter().try_for_each(|(i, n)| inventory::set_dressphere(save, i, n))
}

fn garment_grids(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let mut sets = Vec::new();
    let owned = (0..GARMENT_GRIDS.len()).filter(|&i| inventory::garment_grid(save, i) == Ok(true)).count();
    card(ui, "Garment Grids", &format!("{owned} of {}", GARMENT_GRIDS.len()), |ui| {
        if ui.button("Get All Garment Grids").clicked() {
            sets.extend((0..GARMENT_GRIDS.len()).map(|i| (i, true)));
        }
        ui.add_space(4.0);
        columns(ui, "garment grids", GARMENT_GRIDS.len(), 200.0, |ui, i| {
            let mut on = inventory::garment_grid(save, i).unwrap_or_default();
            if ui.checkbox(&mut on, GARMENT_GRIDS[i]).changed() {
                sets.push((i, on));
            }
        });
    });
    sets.into_iter().try_for_each(|(i, on)| inventory::set_garment_grid(save, i, on))
}
