//! Misc tab: whole-save numbers, and the points of minigames and sidequests.

use crate::pop_out::{self, Window};
use crate::side_views;
use crate::widgets::{card, chips, number, offset_tip, MUTED, WARN};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::fields::{self, Value};
use ffx2se_core::raw;
use ffx2se_core::save::Save;
use ffx2se_core::settings::SETTINGS;
use std::ops::Range;

type Cards = &'static [(&'static str, &'static [&'static str])];

const GENERAL: Cards =
    &[("General", &["gil", "play_time_seconds", "battles", "atb_speed", "faction", "oaka_debt", "al_bhed_master"])];
const MINIGAMES: [Cards; 2] = [
    &[(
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
    )],
    &[(
        "Sidequests",
        &[
            "successful_digs",
            "failed_digs",
            "digger_rank",
            "hover_rides",
            "kimahri_self_esteem_ch2",
            "kimahri_self_esteem",
        ],
    )],
];
const CHOCOBOS: [&str; 9] = [
    "pahsana_greens",
    "mimett_greens",
    "sylkis_greens",
    "gysahl_greens",
    "chocobo_success_0",
    "chocobo_success_1",
    "chocobo_success_2",
    "chocobo_success_3",
    "chocobo_success_4",
];
const LOCATION: [&str; 6] = ["chapter", "story_progress", "room", "spawn_point", "last_room", "last_spawn_point"];

/// What to call a number, where its own name doesn't say enough.
fn label(name: &str) -> Option<String> {
    if let Some(level) = name.strip_prefix("chocobo_success_").and_then(|n| n.parse::<u8>().ok()) {
        return Some(format!("Trips by a level {} chocobo", level + 1));
    }
    let text = match name {
        "play_time_seconds" => "Play Time",
        "oaka_debt" => "O'aka's Debt",
        _ => return None,
    };
    Some(text.into())
}

/// Numbers that stand for something, with what each stands for.
fn choices(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "faction" => &["None yet", "Youth League", "New Yevon"],
        "atb_speed" => &["Slow", "Normal", "Fast"],
        "al_bhed_master" => &["No", "Yes"],
        _ => return None,
    })
}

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
            let own = f.label();
            let own = if prefix.is_empty() { own.as_str() } else { &own[prefix.len()..] };
            ui.label(label(&f.name).unwrap_or_else(|| own.into()));
            let mut tip = offset_tip(f.offset, f.kind.size());
            if !f.note.is_empty() {
                tip = format!("{tip}\n{}", f.note);
            }
            let (low, high) = f.usual;
            if !f.why.is_empty() && f.why != f.note {
                tip = format!("{tip}\nIn the game: {low} to {high}. {}", f.why);
            }
            ui.horizontal(|ui| match f.read(save)? {
                Value::Int(v) if choices(&f.name).is_some_and(|c| (v as usize) < c.len()) => {
                    let list = choices(&f.name).unwrap_or_default();
                    let mut pick = v as usize;
                    if list == ["No", "Yes"] {
                        let mut on = pick == 1;
                        ui.checkbox(&mut on, "").on_hover_text(tip);
                        pick = on.into();
                    } else {
                        let shown = egui::ComboBox::from_id_salt(&f.name).selected_text(list[pick]).width(110.0);
                        let r = shown.show_ui(ui, |ui| {
                            for (i, choice) in list.iter().enumerate() {
                                ui.selectable_value(&mut pick, i, *choice);
                            }
                        });
                        r.response.on_hover_text(tip);
                    }
                    if pick != v as usize {
                        f.write(save, Value::Int(pick as u32))?;
                    }
                    Ok(())
                }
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
enum Page {
    #[default]
    General,
    Minigames,
    Settings,
    Advanced,
}

#[derive(Default)]
pub struct State {
    page: Page,
}

impl State {
    pub fn show_general(&mut self) {
        self.page = Page::General;
    }

    pub fn show_minigames(&mut self) {
        self.page = Page::Minigames;
    }

    pub fn raw(&self) -> Vec<Range<usize>> {
        let of = |cards: Cards| cards.iter().flat_map(|(_, names)| raw::of_fields(names)).collect::<Vec<_>>();
        match self.page {
            Page::General => of(GENERAL),
            Page::Minigames => {
                let numbers = MINIGAMES.into_iter().flat_map(of).chain(raw::of_fields(&CHOCOBOS));
                numbers.chain(raw::ranch()).chain(raw::machina()).collect()
            }
            Page::Settings => raw::config(),
            Page::Advanced => raw::progress(),
        }
    }
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    ui.add_space(4.0);
    let pages = [
        (Page::General, "General"),
        (Page::Minigames, "Minigames"),
        (Page::Settings, "Settings"),
        (Page::Advanced, "Advanced"),
    ];
    ui.horizontal(|ui| chips(ui, &mut st.page, &pages.map(|(p, name)| (p, name.to_string()))));
    ui.add_space(6.0);
    let scroll = egui::ScrollArea::vertical().id_salt(st.page as u8).auto_shrink([false; 2]);
    scroll
        .show(ui, |ui| {
            // Room for the scroll bar.
            ui.set_max_width(ui.available_width() - 12.0);
            match st.page {
                Page::General => cards(ui, save, GENERAL),
                Page::Minigames => minigames(ui, save),
                Page::Settings => card(ui, "Settings", "the game's Config menu", |ui| settings(ui, save)),
                Page::Advanced => advanced(ui, save),
            }
        })
        .inner
}

fn cards(ui: &mut Ui, save: &mut Save, list: Cards) -> Result<(), String> {
    list.iter().try_for_each(|(title, names)| {
        card(ui, title, "", |ui| field_rows(ui, save, title, names, ""))?;
        ui.add_space(10.0);
        Ok(())
    })
}

fn minigames(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    ui.columns(3, |ui| {
        cards(&mut ui[0], save, MINIGAMES[0])?;
        cards(&mut ui[1], save, MINIGAMES[1])?;
        card(&mut ui[2], "Greens and trips", "", |ui| field_rows(ui, save, "chocobo numbers", &CHOCOBOS, ""))
    })?;
    ui.add_space(10.0);
    side_views::ranch(ui, save)?;
    ui.add_space(10.0);
    side_views::machina(ui, save)
}

fn advanced(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    card(ui, "Location", "where the save is, and how far the story has got", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("These belong together, and a wrong one can stop the save from loading.").color(WARN),
            );
            ui.label("To move a save safely, use");
            pop_out::link(ui, Window::Chapters);
        });
        ui.add_space(4.0);
        field_rows(ui, save, "location", &LOCATION, "")
    })?;
    ui.add_space(10.0);
    card(ui, "Unmapped values", "the parts of the save that have no field of their own", |ui| {
        ui.label("For experiments, and to find out what they do.");
        pop_out::button(ui, Window::Unmapped, "Show Them…");
    });
    Ok(())
}
