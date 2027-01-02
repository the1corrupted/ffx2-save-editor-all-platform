//! Pages of the Misc tab: the chocobos of the ranch, and what was dug up for the Experiment.

use crate::widgets::{self, card_with_hint, number, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::chocobos::{self, Nature, RUNNERS, TOP_HEART, TOP_LEVEL};
use ffx2se_core::experiment::{self, Side};
use ffx2se_core::save::Save;

const MOST_PARTS: u32 = 99;

pub fn ranch(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let list = chocobos::list(save);
    let mut result = Ok(());
    let note = format!("{} of {}", list.len(), chocobos::ROOM);
    let about = format!("The chocobo ranch. The first {RUNNERS} are runners, which go on trips to look for treasure.");
    card_with_hint(ui, "Chocobos", &note, &about, |ui| {
        egui::Grid::new("ranch").num_columns(6).spacing([16.0, 6.0]).show(ui, |ui| {
            for title in ["", "Level", "Highest Level", "Heart", "Nature", ""] {
                ui.label(RichText::new(title).small().color(MUTED));
            }
            ui.end_row();
            for (i, had) in list.iter().enumerate() {
                let mut c = *had;
                ui.label(match i.checked_sub(RUNNERS) {
                    None => format!("Runner {}", i + 1),
                    Some(n) => format!("Reserve {}", n + 1),
                });
                let field = |ui: &mut Ui, v: &mut u8, max: u8, tip: &str| {
                    if let Some(n) = number(ui, (*v).into(), max.into(), tip) {
                        *v = n as u8;
                    }
                };
                field(ui, &mut c.level, TOP_LEVEL, "From 1, and not above its highest level");
                field(ui, &mut c.max_level, TOP_LEVEL, "How far greens can bring it");
                field(ui, &mut c.heart, TOP_HEART, "It loses some on trips");
                ui.horizontal(|ui| {
                    widgets::chips(ui, &mut c.nature, &Nature::ALL.map(|n| (Some(n), n.label().to_string())));
                });
                // A level above the highest one that it could get to brings that one along.
                if c != *had {
                    result = chocobos::set(save, i, c);
                }
                let away = chocobos::is_away(save, i);
                let tip = if away { "It is on a trip" } else { "Let it go" };
                if ui.add_enabled(!away, egui::Button::new("×").small()).on_hover_text(tip).clicked() {
                    result = chocobos::remove(save, i);
                }
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(list.len() < chocobos::ROOM, egui::Button::new("Add a Chocobo")).clicked() {
                result = chocobos::add(save);
            }
            if ui.button("Max All").on_hover_text("The highest level and a full heart for every chocobo").clicked() {
                result = list.iter().enumerate().try_for_each(|(i, c)| {
                    chocobos::set(save, i, chocobos::Chocobo { level: TOP_LEVEL, heart: TOP_HEART, ..*c })
                });
            }
        });
    });
    result
}

pub fn machina(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let mut result = Ok(());
    card_with_hint(
        ui,
        "The Experiment",
        "",
        "The levels come from the assemblies that are dug up in the desert.",
        |ui| {
            egui::Grid::new("machina").num_columns(5).spacing([16.0, 6.0]).show(ui, |ui| {
                ui.label("");
                for kind in experiment::KINDS {
                    ui.label(RichText::new(format!("Assembly {kind}")).small().color(MUTED));
                }
                ui.label(RichText::new("Level").small().color(MUTED));
                ui.end_row();
                for side in Side::ALL {
                    ui.label(side.label());
                    let had = experiment::parts(save, side);
                    let mut parts = had;
                    for n in &mut parts {
                        if let Some(new) = number(ui, (*n).into(), MOST_PARTS, "How many were found") {
                            *n = new as u16;
                        }
                    }
                    if parts != had {
                        experiment::set_parts(save, side, parts);
                    }
                    // The game shows the levels from 1.
                    let had = experiment::level(save, side);
                    let mut level = had;
                    ui.horizontal(|ui| {
                        widgets::chips(ui, &mut level, &[0, 1, 2, 3, 4].map(|n| (n, (n + 1).to_string())));
                    });
                    if level != had {
                        result = experiment::set_level(save, side, level);
                    }
                    ui.end_row();
                }
            });
        },
    );
    result
}
