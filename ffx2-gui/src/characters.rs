//! Characters tab: party order, and the level, stats and dressphere of Yuna, Rikku and Paine.

use crate::misc_tab::field_rows;
use crate::widgets::{self, card, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2_core::fields::{self, character_name, Value, CHARACTERS};
use ffx2_core::names::DRESSPHERES;
use ffx2_core::save::Save;

const FIRST_DRESSPHERE: u32 = 0x5000;

const PROGRESS: &[&str] = &["level", "experience", "next_level_exp"];
const STATS: &[&str] = &[
    "hp",
    "max_hp",
    "mp",
    "max_mp",
    "strength",
    "defense",
    "magic",
    "magic_defense",
    "agility",
    "accuracy",
    "evasion",
    "luck",
];
const BONUSES: &[&str] = &[
    "hp_bonus",
    "mp_bonus",
    "strength_bonus",
    "defense_bonus",
    "magic_bonus",
    "magic_defense_bonus",
    "agility_bonus",
    "accuracy_bonus",
    "evasion_bonus",
    "luck_bonus",
];
const RECORD: &[&str] = &["kills", "deaths", "escapes"];

fn int(save: &Save, name: &str) -> Result<u32, String> {
    match fields::find(name)?.read(save)? {
        Value::Int(v) => Ok(v),
        Value::Float(_) => Err(format!("{name} is no whole number")),
    }
}

pub fn show(ui: &mut Ui, picked: &mut usize, save: &mut Save) -> Result<(), String> {
    party_order(ui, save)?;
    ui.separator();
    egui::SidePanel::left("characters").resizable(false).exact_width(200.0).show_inside(ui, |ui| {
        ui.label(RichText::new("CHARACTERS").small().color(MUTED));
        ui.separator();
        for (i, who) in CHARACTERS.iter().enumerate() {
            let name = character_name(save, i).unwrap_or(who.to_string());
            if widgets::list_row(ui, *picked == i, &name).clicked() {
                *picked = i;
            }
        }
    });
    let who = CHARACTERS[*picked].to_lowercase();
    let mut result = Ok(());
    egui::CentralPanel::default().show_inside(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(character_name(save, *picked).unwrap_or_default()).heading().strong());
            ui.add_space(12.0);
            ui.label("Dressphere");
            result = dressphere(ui, save, &who);
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let mut rows = |ui: &mut Ui, title: &str, note: &str, list: &[&str]| {
                card(ui, title, note, |ui| {
                    let names: Vec<_> = list.iter().map(|f| format!("{who}_{f}")).collect();
                    if let Err(e) = field_rows(ui, save, title, &names, &(who.clone() + "_")) {
                        result = Err(e);
                    }
                })
            };
            ui.columns(3, |ui| {
                rows(&mut ui[0], "Stats", "", STATS);
                rows(&mut ui[1], "Bonuses", "added to the stats", BONUSES);
                rows(&mut ui[2], "Level", "", PROGRESS);
                ui[2].add_space(10.0);
                rows(&mut ui[2], "Battle Record", "", RECORD);
                ui[2].add_space(10.0);
                card(&mut ui[2], "Note", "", |ui| {
                    ui.label(
                        RichText::new(
                            "Stats depend on level and dressphere. The game may work them out again, which would undo \
                             what you set under Stats. That hasn't been tried yet.",
                        )
                        .color(MUTED),
                    );
                });
            });
        });
    });
    result
}

/// Three lists. Picking someone from another slot swaps the two.
fn party_order(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let slots = ["party_1", "party_2", "party_3"];
    let mut swap = None;
    ui.add_space(4.0);
    let row = ui.horizontal(|ui| -> Result<(), String> {
        ui.label(RichText::new("PARTY ORDER").small().color(MUTED));
        for (i, slot) in slots.iter().enumerate() {
            let now = int(save, slot)? as usize;
            ui.add_space(8.0);
            ui.label(RichText::new((i + 1).to_string()).color(MUTED));
            let shown = CHARACTERS.get(now).copied().unwrap_or("Someone else");
            egui::ComboBox::from_id_salt(slot).selected_text(shown).width(90.0).show_ui(ui, |ui| {
                for (j, other) in slots.iter().enumerate() {
                    let Ok(who) = int(save, other) else { continue };
                    let name = CHARACTERS.get(who as usize).copied().unwrap_or("Someone else");
                    if ui.selectable_label(i == j, name).clicked() && i != j {
                        swap = Some((i, j));
                    }
                }
            });
        }
        Ok(())
    });
    row.inner?;
    if let Some((i, j)) = swap {
        let (a, b) = (int(save, slots[i])?, int(save, slots[j])?);
        fields::find(slots[i])?.write(save, Value::Int(b))?;
        fields::find(slots[j])?.write(save, Value::Int(a))?;
    }
    Ok(())
}

/// The dressphere worn, out of those this character can wear.
fn dressphere(ui: &mut Ui, save: &mut Save, who: &str) -> Result<(), String> {
    let field = fields::find(&format!("{who}_dressphere"))?;
    let now = int(save, &field.name)?;
    let name = |id: u32| DRESSPHERES.get(id.wrapping_sub(FIRST_DRESSPHERE) as usize).copied();
    let mut pick = None;
    let shown = name(now).map_or(format!("{now:#06X}"), str::to_string);
    let list = egui::ComboBox::from_id_salt("dressphere").selected_text(shown).width(140.0).height(400.0);
    let r = list.show_ui(ui, |ui| {
        // The others are special dresspheres and their parts, which are only worn in battle, or belong to one character.
        for id in (1..=14).chain(28..=29).map(|i| FIRST_DRESSPHERE + i) {
            if ui.selectable_label(id == now, name(id).unwrap_or("?")).clicked() {
                pick = Some(id);
            }
        }
    });
    let tip = "The editor doesn't check that the party has it, or that it is on the garment grid.";
    r.response.on_hover_text(format!("{}\n{tip}", widgets::offset_tip(field.offset, 2)));
    match pick {
        Some(id) if id != now => field.write(save, Value::Int(id)),
        _ => Ok(()),
    }
}
