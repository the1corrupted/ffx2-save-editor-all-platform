//! Characters tab: party order, and the level, stats and equipment of Yuna, Rikku and Paine. They always go by those
//! names here, because the game can't rename them, and saves in other languages use letters that `text` doesn't know.

use crate::misc_tab::field_rows;
use crate::pop_out;
use crate::widgets::{self, card, grouped, number, MUTED, REVIEW};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::fields::{self, Field, Value, CHARACTERS};
use ffx2se_core::inventory;
use ffx2se_core::names::{wearable_dresspheres, worn_dressphere, ACCESSORIES, GARMENT_GRIDS};
use ffx2se_core::save::Save;
use ffx2se_core::stats::{self, Parts};
use ffx2se_core::{abilities, about};

const NAME_W: f32 = 110.0;
const NUMBER_W: f32 = 50.0;
/// The names of `stats::STATS`.
const STAT_NAMES: [&str; 10] =
    ["HP", "MP", "Strength", "Defense", "Magic", "Magic Defense", "Agility", "Accuracy", "Evasion", "Luck"];
const RECORD: &[&str] = &["kills", "deaths", "escapes"];

const TOTAL_TIP: &str =
    "What the game works out. In the game's own saves, this is always the same as the number stored.";
const FOLLOW_TIP: &str = "The totals follow. Full HP and MP stay full.";

fn int(save: &Save, name: &str) -> Result<u32, String> {
    match fields::find(name)?.read(save)? {
        Value::Int(v) => Ok(v),
        Value::Float(_) => Err(format!("{name} is no whole number")),
    }
}

/// Below this width, the cards go under each other.
const TWO_COLUMNS: f32 = 940.0;

pub fn show(ui: &mut Ui, picked: &mut usize, save: &mut Save) -> Result<(), String> {
    ui.add_space(4.0);
    ui.horizontal(|ui| -> Result<(), String> {
        let girls: Vec<_> = CHARACTERS.iter().enumerate().map(|(i, c)| (i, c.to_string())).collect();
        widgets::chips(ui, picked, &girls);
        widgets::divider(ui);
        party_order(ui, save)?;
        ui.add_space(12.0);
        everyone(ui, save)
    })
    .inner?;
    ui.separator();
    let who = *picked;
    let mut result = Ok(());
    ui.horizontal(|ui| {
        ui.label(crate::widgets::heading(CHARACTERS[who]));
        ui.add_space(12.0);
        ui.label("Dressphere");
        result = dressphere(ui, save, who);
    });
    ui.add_space(6.0);
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        let mut add = |ui: &mut Ui, title: &str, f: fn(&mut Ui, &mut Save, usize) -> Result<(), String>| {
            if let Err(e) = card(ui, title, "", |ui| f(ui, save, who)) {
                result = Err(e);
            }
            ui.add_space(10.0);
        };
        let record: fn(&mut Ui, &mut Save, usize) -> Result<(), String> = |ui, save, who| {
            let prefix = CHARACTERS[who].to_lowercase() + "_";
            let names: Vec<_> = RECORD.iter().map(|f| format!("{prefix}{f}")).collect();
            field_rows(ui, save, "record", &names, &prefix)
        };
        if ui.available_width() < TWO_COLUMNS {
            add(ui, "Level", level_card);
            add(ui, "Stats", stats_card);
            add(ui, "Equipment", equipment_card);
            add(ui, "Battle Record", record);
            return;
        }
        ui.columns(2, |ui| {
            add(&mut ui[0], "Stats", stats_card);
            add(&mut ui[1], "Level", level_card);
            add(&mut ui[1], "Equipment", equipment_card);
            add(&mut ui[1], "Battle Record", record);
        });
    });
    result
}

/// A character's field, its value, and the start of its hover text.
fn field(save: &Save, who: usize, name: &str) -> Result<(&'static Field, u32, String), String> {
    let f = fields::find(&format!("{}_{name}", CHARACTERS[who].to_lowercase()))?;
    Ok((f, int(save, &f.name)?, widgets::offset_tip(f.offset, f.kind.size())))
}

/// Current HP and MP, then what each stat is made of.
fn stats_card(ui: &mut Ui, save: &mut Save, who: usize) -> Result<(), String> {
    egui::Grid::new("current")
        .num_columns(3)
        .min_col_width(NUMBER_W)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            for (name, label) in [("hp", "Current HP"), ("mp", "Current MP")] {
                let (f, now, tip) = field(save, who, name)?;
                let (_, max, _) = field(save, who, &format!("max_{name}"))?;
                widgets::cell(ui, NAME_W, label);
                if let Some(n) = number(ui, now, max, &tip) {
                    f.write(save, Value::Int(n))?;
                }
                ui.label(RichText::new(format!("/ {}", grouped(max))).color(MUTED));
                ui.end_row();
            }
            Ok::<(), String>(())
        })
        .inner?;
    ui.separator();
    let Some(parts) = stats::parts(save, who) else {
        // Without a known dressphere nothing can be worked out, so this shows what the save has.
        let prefix = CHARACTERS[who].to_lowercase() + "_";
        let names: Vec<_> = stats::STATS.iter().map(|f| format!("{prefix}{f}")).collect();
        return field_rows(ui, save, "stored", &names, &prefix);
    };
    let gear = stats::gear(save, who);
    ui.horizontal(|ui| {
        ui.label(RichText::new("LEVEL + GEAR + BONUS = TOTAL").small().color(MUTED));
        let text =
            "Level is what level and dressphere give.\n\nGear is what accessories and garment grid add.\n\nBonus is what is added \
             for good. It is the only part to edit here, and 0 in a normal game.\n\nThe (?) beside a stat has the calculation. \
             Every division in it is rounded down.";
        widgets::hint(ui, text);
    });
    ui.add_space(4.0);
    egui::Grid::new("stats")
        .num_columns(5)
        .min_col_width(NUMBER_W)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            for (i, p) in parts.iter().enumerate() {
                widgets::cell_with_hint(ui, NAME_W, STAT_NAMES[i], stats::explain(save, who, i).as_deref());
                right(ui, RichText::new(grouped(p.level.unsigned_abs())).color(MUTED));
                let adds = gear.iter().filter(|g| g.adds[i] != 0);
                let unit = if i < 2 { "%" } else { "" };
                let tip: Vec<_> = adds.map(|g| format!("{}: {:+}{unit}", g.name, g.adds[i])).collect();
                let text = if p.gear == 0 {
                    "0".into()
                } else {
                    format!("{}{}", if p.gear < 0 { "-" } else { "+" }, grouped(p.gear.unsigned_abs()))
                };
                let r = right(ui, RichText::new(text).color(MUTED));
                if !tip.is_empty() {
                    r.on_hover_text(tip.join("\n"));
                }
                let (f, _, tip) = field(save, who, stats::BONUSES[i])?;
                let tip = format!("{tip}\n0 in a normal game. {FOLLOW_TIP}");
                if let Some(n) = number(ui, p.bonus, f.max.min(99_999), &tip) {
                    stats::set_bonus(save, who, i, n)?;
                }
                total(ui, p);
                ui.end_row();
            }
            Ok::<(), String>(())
        })
        .inner?;
    if parts.iter().any(|p| p.total != p.stored) {
        ui.add_space(6.0);
        ui.label(RichText::new("The save has other totals than the game would work out.").color(REVIEW));
        if ui.button("Use these totals").on_hover_text("Stores the totals shown here.").clicked() {
            stats::recalculate(save, who)?;
        }
    }
    Ok(())
}

/// The total, and the number in the save if that is another.
fn total(ui: &mut Ui, p: &Parts) {
    if p.total == p.stored {
        right(ui, RichText::new(grouped(p.total))).on_hover_text(TOTAL_TIP);
    } else {
        let text = RichText::new(grouped(p.total)).color(REVIEW);
        right(ui, text).on_hover_text(format!("{TOTAL_TIP}\nThis save has {}.", p.stored));
    }
}

/// Text on the right of a cell for a number.
fn right(ui: &mut Ui, text: RichText) -> egui::Response {
    let size = egui::vec2(NUMBER_W, ui.spacing().interact_size.y);
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| ui.label(text)).inner
}

fn level_card(ui: &mut Ui, save: &mut Save, who: usize) -> Result<(), String> {
    egui::Grid::new("level")
        .num_columns(2)
        .spacing([16.0, 6.0])
        .show(ui, |ui| {
            let (_, level, tip) = field(save, who, "level")?;
            ui.label("Level");
            let tip = format!("{tip}\nExperience is moved into this level. {FOLLOW_TIP}");
            if let Some(n) = number(ui, level, stats::MAX_LEVEL, &tip) {
                stats::set_level(save, who, n.max(1))?;
            }
            ui.end_row();
            let (f, experience, tip) = field(save, who, "experience")?;
            ui.label("Experience");
            let tip = format!("{tip}\nThe level follows. {FOLLOW_TIP}");
            if let Some(n) = number(ui, experience, f.max, &tip) {
                stats::set_experience(save, who, n)?;
            }
            ui.end_row();
            let (_, next, tip) = field(save, who, "next_level_exp")?;
            ui.label("Next Level");
            let left = next.saturating_sub(experience);
            let (next, left) = (widgets::grouped(next), widgets::grouped(left));
            let text = if next == "0" { "none".into() } else { format!("at {next}, {left} to go") };
            ui.label(RichText::new(text).color(MUTED)).on_hover_text(tip);
            ui.end_row();
            Ok(())
        })
        .inner
}

fn equipment_card(ui: &mut Ui, save: &mut Save, who: usize) -> Result<(), String> {
    egui::Grid::new("equipment")
        .num_columns(2)
        .spacing([16.0, 6.0])
        .show(ui, |ui| {
            let (_, grid, tip) = field(save, who, "garment_grid")?;
            ui.label("Garment Grid");
            let name = GARMENT_GRIDS.get(grid as usize).map_or(format!("{grid:#06X}"), |n| n.to_string());
            ui.horizontal(|ui| {
                ui.label(name).on_hover_text(tip);
                if let Some(text) = about::garment_grid(grid as usize) {
                    widgets::hint(ui, &text);
                }
                let change = ui.button(widgets::window_text("Change…"));
                if change.on_hover_text("Opens the Garment Grid window at this grid").clicked() {
                    pop_out::open(ui.ctx(), pop_out::Open::Grid(grid as usize));
                }
            });
            ui.end_row();
            for slot in 0..2 {
                let (_, id, tip) = field(save, who, &format!("accessory_{}", slot + 1))?;
                ui.label(format!("Accessory {}", slot + 1));
                let now = stats::accessory(save, who, slot);
                let shown = match now {
                    Some(i) => ACCESSORIES[i].to_string(),
                    None if id == 0 => "None".into(),
                    None => format!("{id:#06X}"),
                };
                let mut pick = None;
                let choices = |ui: &mut Ui| -> Result<(), String> {
                    if ui.selectable_label(id == 0, "None").clicked() {
                        pick = Some(None);
                    }
                    for (i, _) in inventory::ACCESSORIES.list(save)?.into_iter().filter(|e| e.1 > 0) {
                        let r = ui.selectable_label(now == Some(i), ACCESSORIES[i]);
                        if r.on_hover_text(about::accessory(i).unwrap_or_default()).clicked() {
                            pick = Some(Some(i));
                        }
                    }
                    Ok(())
                };
                let list =
                    egui::ComboBox::from_id_salt(("accessory", slot)).selected_text(shown).width(170.0).height(400.0);
                let r = ui.horizontal(|ui| {
                    let r = list.show_ui(ui, choices);
                    if let Some(text) = now.and_then(about::accessory) {
                        widgets::hint(ui, &text);
                    }
                    r
                });
                let r = r.inner;
                r.response.on_hover_text(format!(
                    "{tip}\nLists what is in the party's bag. The old accessory goes back there. {FOLLOW_TIP}"
                ));
                r.inner.unwrap_or(Ok(()))?;
                if let Some(pick) = pick {
                    stats::set_accessory(save, who, slot, pick)?;
                }
                ui.end_row();
            }
            Ok(())
        })
        .inner
}

/// What the Everyone menu does to one of the three.
type ForOne = fn(&mut Save, usize) -> Result<(), String>;

fn heal(save: &mut Save, who: usize) -> Result<(), String> {
    for name in ["hp", "mp"] {
        let (_, max, _) = field(save, who, &format!("max_{name}"))?;
        field(save, who, name)?.0.write(save, Value::Int(max))?;
    }
    Ok(())
}

fn highest_level(save: &mut Save, who: usize) -> Result<(), String> {
    stats::set_level(save, who, stats::MAX_LEVEL)?;
    heal(save, who)
}

/// The dresspheres that the party has.
fn master_owned(save: &mut Save, who: usize) -> Result<(), String> {
    for sphere in abilities::spheres(who) {
        if abilities::owned(save, sphere) {
            abilities::master(save, who, sphere)?;
        }
    }
    Ok(())
}

/// Changes to all three at once.
fn everyone(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let list: [(&str, &str, ForOne); 3] = [
        ("Level 99", "Full HP and MP too. The experience follows.", highest_level),
        ("Full HP and MP", "", heal),
        (
            "Master Owned Dresspheres",
            "Everyone learns all abilities of the dresspheres that the party has.",
            master_owned,
        ),
    ];
    let mut picked = None;
    widgets::drop_menu(ui, "Everyone", |ui| {
        for (text, tip, run) in list {
            let r = ui.button(text);
            let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
            if r.clicked() {
                picked = Some(run);
                ui.close();
            }
        }
    });
    match picked {
        Some(run) => (0..CHARACTERS.len()).try_for_each(|who| run(save, who)),
        None => Ok(()),
    }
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
fn dressphere(ui: &mut Ui, save: &mut Save, who: usize) -> Result<(), String> {
    let (_, now, at) = field(save, who, "dressphere")?;
    let mut pick = None;
    let shown = worn_dressphere(now).map_or(format!("{now:#06X}"), str::to_string);
    let list = egui::ComboBox::from_id_salt("dressphere").selected_text(shown).width(140.0).height(400.0);
    let r = list.show_ui(ui, |ui| {
        // The others are special dresspheres and their parts, which are only worn in battle, or belong to one character.
        for id in wearable_dresspheres(who) {
            if ui.selectable_label(id == now, worn_dressphere(id).unwrap_or("?")).clicked() {
                pick = Some(id);
            }
        }
    });
    let tip = "The ⚠ menu has a warning if the party lacks it, or if it isn't on the garment grid.";
    r.response.on_hover_text(format!("{at}\n{tip}\n{FOLLOW_TIP}"));
    match pick {
        Some(id) if id != now => stats::set_dressphere(save, who, id),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_goes_to_the_top() {
        let raw = include_bytes!("../../ffx2se-core/tests/fixtures/switch_ffx2_main_001");
        let mut save = ffx2se_core::format::SaveFile::parse(raw).unwrap().save;
        for who in 0..3 {
            highest_level(&mut save, who).unwrap();
            master_owned(&mut save, who).unwrap();
            assert_eq!(field(&save, who, "level").unwrap().1, 99);
            assert_eq!(field(&save, who, "hp").unwrap().1, field(&save, who, "max_hp").unwrap().1);
        }
        // Songstress, which everyone can wear.
        assert!((0..3).all(|who| abilities::progress(&save, who, 8).0 == abilities::progress(&save, who, 8).1));
        assert!(ffx2se_core::checks::list(&save).unwrap().iter().all(|p| p.level != ffx2se_core::checks::Level::Risk));
    }
}
