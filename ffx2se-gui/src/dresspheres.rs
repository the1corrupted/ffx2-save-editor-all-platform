//! Dresspheres tab: how many of each dressphere the party has, and its garment grids.

use crate::pop_out::{self, Open, Window};
use crate::widgets::{card, columns, found, nothing_matches, number, search};
use eframe::egui::{self, Ui};
use ffx2se_core::abilities;
use ffx2se_core::fields::CHARACTERS;
use ffx2se_core::inventory;
use ffx2se_core::names::{party_number, DRESSPHERES, GARMENT_GRIDS};
use ffx2se_core::save::Save;

#[derive(Default)]
pub struct State {
    search: String,
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    ui.add_space(4.0);
    search(ui, &mut st.search, "dresspheres and garment grids");
    ui.horizontal_wrapped(|ui| {
        ui.label("Click a name to see it in the");
        pop_out::link(ui, Window::Grids);
        ui.label("window: what is on each grid, who wears it, and the abilities of each dressphere.");
    });
    ui.add_space(6.0);
    let mut result = Ok(());
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        let fits = |name: &str| found(&st.search, &[name]);
        if !DRESSPHERES.iter().skip(1).chain(&GARMENT_GRIDS).any(|n| fits(n)) {
            nothing_matches(ui, &mut st.search);
            return;
        }
        result = dresspheres(ui, save, fits).and_then(|()| {
            ui.add_space(10.0);
            garment_grids(ui, save, fits)
        });
    });
    result
}

/// Whose page to show for a dressphere of the party, and its number there.
fn wearer(sphere: usize) -> Option<Open> {
    let of = |who| abilities::spheres(who).find(|&s| party_number(s) == sphere).map(|s| Open::Sphere(who, s));
    (0..CHARACTERS.len()).find_map(of)
}

/// A name that opens its page in the Garment Grid window.
fn name(ui: &mut Ui, text: &str, page: Option<Open>) {
    match page {
        Some(page) => {
            if ui.link(text).on_hover_text("Opens the Garment Grid window here").clicked() {
                pop_out::open(ui.ctx(), page);
            }
        }
        None => {
            ui.label(text);
        }
    }
}

fn dresspheres(ui: &mut Ui, save: &mut Save, fits: impl Fn(&str) -> bool) -> Result<(), String> {
    let mut sets = Vec::new();
    // The others are parts of special ones and versions for one girl. The party never owns those by themselves.
    let given = |i: &usize| party_number(*i) == *i;
    let has = |i: &usize| inventory::dressphere(save, *i).is_ok_and(|n| n > 0);
    let all: Vec<usize> = (1..DRESSPHERES.len()).filter(|i| given(i) || has(i)).collect();
    let shown: Vec<usize> = all.iter().copied().filter(|&i| fits(DRESSPHERES[i])).collect();
    if shown.is_empty() {
        return Ok(());
    }
    let note = format!("{} of {}", all.iter().filter(|i| has(i)).count(), all.len());
    card(ui, "Dresspheres", &note, |ui| {
        if ui.button("Get All").on_hover_text("One of each dressphere that the party lacks").clicked() {
            sets.extend(all.iter().filter(|i| !has(i)).map(|&i| (i, 1)));
        }
        ui.add_space(4.0);
        columns(ui, "dresspheres", shown.len(), 200.0, |ui, i| {
            let i = shown[i];
            let Ok(count) = inventory::dressphere(save, i) else { return };
            if let Some(n) = number(ui, count as u32, 255, "How many the party has. A new one is 1.") {
                sets.push((i, n as u8));
            }
            name(ui, DRESSPHERES[i], wearer(i));
        });
    });
    sets.into_iter().try_for_each(|(i, n)| inventory::set_dressphere(save, i, n))
}

fn garment_grids(ui: &mut Ui, save: &mut Save, fits: impl Fn(&str) -> bool) -> Result<(), String> {
    let mut sets = Vec::new();
    let owned = (0..GARMENT_GRIDS.len()).filter(|&i| inventory::garment_grid(save, i) == Ok(true)).count();
    let shown: Vec<usize> = (0..GARMENT_GRIDS.len()).filter(|&i| fits(GARMENT_GRIDS[i])).collect();
    if shown.is_empty() {
        return Ok(());
    }
    card(ui, "Garment Grids", &format!("{owned} of {}", GARMENT_GRIDS.len()), |ui| {
        if ui.button("Get All").on_hover_text("Every garment grid").clicked() {
            sets.extend((0..GARMENT_GRIDS.len()).map(|i| (i, true)));
        }
        ui.add_space(4.0);
        columns(ui, "garment grids", shown.len(), 200.0, |ui, i| {
            let i = shown[i];
            let mut on = inventory::garment_grid(save, i).unwrap_or_default();
            if ui.checkbox(&mut on, "").on_hover_text("Whether the party has it").changed() {
                sets.push((i, on));
            }
            name(ui, GARMENT_GRIDS[i], Some(Open::Grid(i)));
        });
    });
    sets.into_iter().try_for_each(|(i, on)| inventory::set_garment_grid(save, i, on))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn draw(ui: &mut Ui, save: &mut Save) {
        dresspheres(ui, save, |_| true).unwrap();
    }

    #[test]
    fn every_dressphere_of_the_party_has_a_page() {
        for i in (1..DRESSPHERES.len()).filter(|&i| party_number(i) == i) {
            let page = wearer(i);
            let part = abilities::spheres(0).chain(abilities::spheres(1)).chain(abilities::spheres(2));
            assert!(page.is_some() || !part.map(party_number).any(|s| s == i), "{}", DRESSPHERES[i]);
        }
        assert_eq!(wearer(1), Some(Open::Sphere(0, 1)));
    }
}
