//! Misc tab: whole-save numbers, and the points of minigames and sidequests.

use crate::pop_out::{self, Window};
use crate::records_view;
use crate::side_views;
use crate::widgets::{self, card, card_with_hint, chips, hint, number, offset_tip, MUTED, WARN};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::fields::{self, Value};
use ffx2se_core::raw;
use ffx2se_core::save::Save;
use ffx2se_core::settings::{Setting, SETTINGS};
use ffx2se_core::story::goals::{Goal, GOALS};
use std::ops::Range;

type Cards = &'static [(&'static str, &'static [&'static str])];

const GENERAL: [&str; 7] =
    ["gil", "play_time_seconds", "battles", "atb_speed", "faction", "oaka_debt", "al_bhed_master"];
/// The one setting of the Config menu that has its place beside a number, ATB Speed.
const ATB_MODE: &str = "ATB Mode";
const MINIGAMES: [Cards; 2] = [
    &[("Points and Credits", &["open_air_credits", "argent_credits", "sl_credits", "sl_credits_ch5", "gunner_points"])],
    &[("Sidequests", &["failed_digs", "digger_rank", "kimahri_self_esteem_ch2", "kimahri_self_esteem"])],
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
        return Some(format!("Trips at Chocobo Level {}", level + 1));
    }
    let text = match name {
        "play_time_seconds" => "Play Time",
        "oaka_debt" => "O'aka's Debt",
        _ => return None,
    };
    Some(text.into())
}

/// What there is to know about a number, where the list of fields doesn't say it.
fn about(name: &str) -> Option<&'static str> {
    Some(match name {
        "faction" => {
            "Chosen in Chapter 2. The choice locks out the missions and scenes of the other one. Those that were seen already \
             stay seen."
        }
        _ => return None,
    })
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
            let mut known: Vec<String> = Vec::new();
            match about(&f.name) {
                Some(text) => known.push(text.into()),
                None if !f.note.is_empty() => known.push(format!("{}{}.", f.note[..1].to_uppercase(), &f.note[1..])),
                None => {}
            }
            let (low, high) = f.usual;
            if !f.why.is_empty() && f.why != f.note && about(&f.name).is_none() {
                known.push(format!("In the game: {low} to {high}. {}", f.why));
            }
            named(ui, &label(&f.name).unwrap_or_else(|| own.into()), &known.join("\n"));
            let tip = offset_tip(f.offset, f.kind.size());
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
                    let field = egui::DragValue::new(&mut n)
                        .range(f32::MIN..=f32::MAX)
                        .clamp_existing_to_range(false)
                        .update_while_editing(false);
                    // What is not a number differs from itself, so the field always says that it changed.
                    if ui.add(field).on_hover_text(tip).changed() && n != v && !n.is_nan() {
                        f.write(save, Value::Float(n))?;
                    }
                    Ok::<(), String>(())
                }
            })
            .inner?;
            ui.end_row();
            if f.name == "atb_speed" {
                SETTINGS.iter().filter(|s| s.name == ATB_MODE).try_for_each(|s| setting(ui, save, s))?;
            }
        }
        Ok(())
    })
    .inner
}

/// The name of a row, with a (?) if there is something to know.
fn named(ui: &mut Ui, name: &str, about: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = widgets::HINT_GAP;
        ui.label(name);
        if !about.is_empty() {
            hint(ui, about);
        }
    });
}

fn setting(ui: &mut Ui, save: &mut Save, s: &Setting) -> Result<(), String> {
    named(ui, s.name, s.note);
    let mut pick = s.get(save);
    let list = egui::ComboBox::from_id_salt(s.name).selected_text(s.text(save)).width(110.0);
    list.show_ui(ui, |ui| {
        for (i, choice) in s.choices.iter().enumerate() {
            ui.selectable_value(&mut pick, i, *choice);
        }
    });
    if pick != s.get(save) {
        s.set(save, pick)?;
    }
    ui.end_row();
    Ok(())
}

fn settings(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let grid = egui::Grid::new("settings").num_columns(2).spacing([16.0, 6.0]);
    grid.show(ui, |ui| SETTINGS.iter().filter(|s| s.name != ATB_MODE).try_for_each(|s| setting(ui, save, s))).inner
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
            Page::General => raw::of_fields(&GENERAL).into_iter().chain(raw::config()).collect(),
            Page::Minigames => {
                let numbers = MINIGAMES.into_iter().flat_map(of).chain(raw::of_fields(&CHOCOBOS));
                let goals: Vec<_> = minigame_goals().filter_map(Goal::field).collect();
                numbers.chain(raw::of_fields(&goals)).chain(raw::ranch()).chain(raw::machina()).collect()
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
                Page::General => card(ui, "General", "", |ui| field_rows(ui, save, "general", &GENERAL, "")),
                Page::Minigames => minigames(ui, save),
                Page::Settings => {
                    let about = "The game's Config menu. ATB Mode is on the General page, beside ATB Speed.";
                    card_with_hint(ui, "Settings", "", about, |ui| settings(ui, save))
                }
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

fn minigame_goals() -> impl Iterator<Item = &'static Goal> {
    GOALS.iter().filter(|g| g.is_minigame())
}

fn minigames(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    ui.columns(3, |ui| {
        cards(&mut ui[0], save, MINIGAMES[0])?;
        cards(&mut ui[1], save, MINIGAMES[1])?;
        card(&mut ui[2], "Greens and Trips", "", |ui| field_rows(ui, save, "chocobo numbers", &CHOCOBOS, ""))
    })?;
    ui.add_space(10.0);
    side_views::ranch(ui, save)?;
    ui.add_space(10.0);
    side_views::machina(ui, save)?;
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.label(widgets::subheading("Goals"));
        hint(ui, records_view::ABOUT_GOALS);
        ui.add_space(8.0);
        widgets::spoilers_box(ui);
    });
    ui.add_space(4.0);
    let spoilers = widgets::spoilers(ui.ctx());
    ui.columns(2, |ui| {
        minigame_goals().try_for_each(|g| {
            // The next one goes where there is more room.
            let side = usize::from(ui[1].cursor().top() < ui[0].cursor().top());
            records_view::goal(&mut ui[side], save, g, spoilers)
        })
    })
}

fn advanced(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    card_with_hint(ui, "Location", "", "Where the save is, and how far the story has got.", |ui| {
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
    let about = "The parts of the save that have no field of their own. They are here for experiments, and to find out what they do.";
    card_with_hint(ui, "Unmapped Values", "", about, |ui| {
        pop_out::button(ui, Window::Unmapped, "Unmapped Values…");
    });
    Ok(())
}
