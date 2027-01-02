//! Misc tab: whole-save numbers, and the points of minigames and sidequests.

use crate::blitzball_window;
use crate::creatures_window;
use crate::side_views;
use crate::unmapped_window;
use crate::widgets::{card, chips, number, offset_tip, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::fields::{self, Value};
use ffx2se_core::save::Save;
use ffx2se_core::settings::SETTINGS;

const COLUMNS: [&[(&str, &[&str])]; 3] = [
    &[
        ("General", &["gil", "play_time_seconds", "battles", "atb_speed", "faction", "oaka_debt", "al_bhed_master"]),
        ("Location", &["chapter", "story_progress", "room", "spawn_point", "last_room", "last_spawn_point"]),
    ],
    &[
        (
            "Points and Credits",
            &[
                "open_air_points",
                "open_air_credits",
                "argent_points",
                "argent_credits",
                "marriage_points",
                "sl_credits",
                "sl_credits_ch5",
                "gunner_points",
            ],
        ),
        (
            "Sidequests",
            &[
                "successful_digs",
                "failed_digs",
                "digger_rank",
                "hover_rides",
                "kimahri_self_esteem_ch2",
                "kimahri_self_esteem",
            ],
        ),
    ],
    &[(
        "Chocobos",
        &[
            "pahsana_greens",
            "mimett_greens",
            "sylkis_greens",
            "gysahl_greens",
            "chocobo_success_0",
            "chocobo_success_1",
            "chocobo_success_2",
            "chocobo_success_3",
            "chocobo_success_4",
        ],
    )],
];

/// Seconds as h:mm:ss, the way the game shows play time.
pub fn clock(secs: u32) -> String {
    format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// Rows of a name and its value. `prefix` is left out of the names.
pub fn field_rows(
    ui: &mut Ui,
    save: &mut Save,
    id: &str,
    list: &[impl AsRef<str>],
    prefix: &str,
) -> Result<(), String> {
    let grid = egui::Grid::new(id).num_columns(2).spacing([16.0, 6.0]);
    grid.show(ui, |ui| {
        for name in list {
            let f = fields::find(name.as_ref())?;
            let label = f.label();
            ui.label(if prefix.is_empty() { &label } else { &label[prefix.len()..] });
            let mut tip = offset_tip(f.offset, f.kind.size());
            if !f.note.is_empty() {
                tip = format!("{tip}\n{}", f.note);
            }
            let (low, high) = f.usual;
            if !f.why.is_empty() && f.why != f.note {
                tip = format!("{tip}\nIn the game: {low} to {high}. {}", f.why);
            }
            ui.horizontal(|ui| match f.read(save)? {
                Value::Int(v) => {
                    if let Some(n) = number(ui, v, f.max, &tip) {
                        f.write(save, Value::Int(n))?;
                    }
                    if f.name == "play_time_seconds" {
                        ui.label(RichText::new(clock(v)).color(MUTED));
                    }
                    Ok(())
                }
                Value::Float(v) => {
                    let mut n = v;
                    let field = egui::DragValue::new(&mut n).range(f32::MIN..=f32::MAX).update_while_editing(false);
                    if ui.add(field).on_hover_text(tip).changed() && n != v {
                        f.write(save, Value::Float(n))?;
                    }
                    Ok::<(), String>(())
                }
            })
            .inner?;
            ui.end_row();
        }
        Ok(())
    })
    .inner
}

fn settings(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let grid = egui::Grid::new("settings").num_columns(2).spacing([16.0, 6.0]);
    grid.show(ui, |ui| {
        for s in SETTINGS {
            ui.label(s.name).on_hover_text(s.note);
            let mut pick = s.get(save);
            let list = egui::ComboBox::from_id_salt(s.name).selected_text(s.text(save)).width(90.0);
            list.show_ui(ui, |ui| {
                for (i, choice) in s.choices.iter().enumerate() {
                    ui.selectable_value(&mut pick, i, *choice);
                }
            });
            if pick != s.get(save) {
                s.set(save, pick)?;
            }
            ui.end_row();
        }
        Ok(())
    })
    .inner
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Page {
    #[default]
    Numbers,
    Chocobos,
    Machina,
}

/// The windows that open from this tab.
pub struct Windows<'a> {
    pub unmapped: &'a mut unmapped_window::State,
    pub blitzball: &'a mut blitzball_window::State,
    pub creatures: &'a mut creatures_window::State,
}

pub fn show(ui: &mut Ui, page: &mut Page, save: &mut Save, windows: Windows) -> Result<(), String> {
    let mut result = Ok(());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let pages =
            [(Page::Numbers, "Numbers"), (Page::Chocobos, "Chocobo ranch"), (Page::Machina, "Machina assemblies")];
        chips(ui, page, &pages.map(|(p, name)| (p, name.to_string())));
        blitzball_window::button(ui, windows.blitzball);
        creatures_window::button(ui, windows.creatures);
    });
    ui.add_space(6.0);
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        match page {
            Page::Numbers => {}
            Page::Chocobos => return result = side_views::ranch(ui, save),
            Page::Machina => return result = side_views::machina(ui, save),
        }
        ui.columns(COLUMNS.len(), |ui| {
            for (ui, cards) in ui.iter_mut().zip(COLUMNS) {
                for (title, list) in cards {
                    if let Err(e) = card(ui, title, "", |ui| field_rows(ui, save, title, list, "")) {
                        result = Err(e);
                    }
                    ui.add_space(10.0);
                }
            }
            if let [_, ui, _] = ui {
                unmapped_window::button(ui, windows.unmapped);
            }
            if let Some(ui) = ui.last_mut() {
                if let Err(e) = card(ui, "Settings", "the game's Config menu", |ui| settings(ui, save)) {
                    result = Err(e);
                }
            }
        });
    });
    result
}
