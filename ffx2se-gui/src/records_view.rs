//! Counts and what they give, the monster list, and the people whose profiles can be read.

use crate::chains_view::Filter;
use crate::widgets::{self, blocks, card_with_hint, cell, columns, MUTED, OK, WARN};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::bestiary::{self, Known, MONSTERS, PEOPLE};
use ffx2se_core::fields;
use ffx2se_core::save::Save;
use ffx2se_core::story::chests::CHESTS;
use ffx2se_core::story::goals::{Goal, TierState, GOALS};
use ffx2se_core::tales::{self, TALES};

/// What there is to know about `goal`.
pub const ABOUT_GOALS: &str =
    "Some counts give something once they are high enough. Changing a count gives no prize by itself: the game does that when you \
     talk to the right person.";

pub fn goals(ui: &mut Ui, save: &mut Save, filter: &Filter) -> Result<bool, String> {
    let Filter { search, spoilers, .. } = *filter;
    let mut result = Ok(());
    let fits = |g: &&Goal| {
        let words = [g.name, g.place].into_iter().chain(g.tiers.iter().filter(|_| spoilers).map(|t| t.reward));
        words.into_iter().any(|w| w.to_lowercase().contains(search))
    };
    // The others are on the Misc tab, with the rest of their minigame.
    let list = || GOALS.iter().filter(|g| !g.is_minigame()).filter(fits);
    if list().next().is_none() {
        return Ok(true);
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        widgets::untried(ui, &format!("{ABOUT_GOALS}\n\nThose of the minigames are on the Misc tab, under Minigames."));
        ui.add_space(4.0);
        // Room for the scroll bar.
        ui.set_max_width(ui.available_width() - 12.0);
        ui.columns(2, |ui| {
            for (i, g) in list().enumerate() {
                if let Err(e) = goal(&mut ui[i % 2], save, g, spoilers) {
                    result = Err(e);
                }
            }
        });
    });
    result.map(|()| false)
}

pub fn goal(ui: &mut Ui, save: &mut Save, g: &Goal, spoilers: bool) -> Result<(), String> {
    let r = card_with_hint(ui, g.name, g.place, g.about(), |ui| {
        let now = g.now(save)?;
        ui.horizontal(|ui| {
            match g.field().map(fields::find).transpose()? {
                Some(f) => {
                    let mut n = now;
                    let most = f.valid.1.min(99_999);
                    if ui.add(egui::DragValue::new(&mut n).range(0..=most).clamp_existing_to_range(false)).changed() {
                        f.write_as_game_reads(save, n)?;
                    }
                }
                None => {
                    ui.label(now.to_string());
                }
            }
            ui.label(RichText::new(format!("of {}", g.top())).color(MUTED));
            blocks(ui, now, g.top(), OK);
            if g.finished(save)? {
                ui.label(RichText::new("done").color(OK));
            }
            Ok::<(), String>(())
        })
        .inner?;
        for (t, state) in g.tiers.iter().zip(g.states(save)?) {
            let reward = if spoilers { t.reward } else { "a reward" };
            let (state, color) = match state {
                TierState::Given => (", given", OK),
                TierState::Reached => (", reached", WARN),
                TierState::Open => ("", MUTED),
            };
            ui.label(RichText::new(format!("{}: {reward}{state}", t.need)).color(color));
        }
        if g.until > 0 {
            let until = format!("It can be raised until the end of Chapter {}.", g.until);
            ui.label(RichText::new(until).color(MUTED));
        }
        Ok(())
    });
    ui.add_space(8.0);
    r
}

pub fn chests(ui: &mut Ui, save: &mut Save, filter: &Filter) -> Result<bool, String> {
    let Filter { chapter, search, spoilers } = *filter;
    let mut result = Ok(());
    let now = fields::find("chapter")?.as_game_reads(save)?;
    let shown: Vec<_> = CHESTS
        .iter()
        .filter(|c| [0, c.chapter].contains(&chapter) || c.chapter == 0)
        .filter(|c| c.place.to_lowercase().contains(search) || (spoilers && c.contents.to_lowercase().contains(search)))
        .collect();
    if shown.is_empty() {
        return Ok(true);
    }
    let opened = shown.iter().filter(|c| c.opened(save) == Ok(true)).count();
    let about = "Most chests are filled again in a later chapter. Changing one here doesn't give or take what is in it: the party can \
                 open it again in the game, if its chapter isn't over.";
    card_with_hint(ui, "Chests", &format!("{opened} of {} opened", shown.len()), about, |ui| {
        ui.label(RichText::new(widgets::UNTRIED).color(MUTED));
        ui.horizontal(|ui| {
            let choices = [("Opened", true), ("Not Opened", false)];
            if let Some(on) = widgets::mark_all(ui, shown.len(), CHESTS.len(), &choices) {
                result = shown.iter().try_for_each(|c| c.set_opened(save, on));
            }
        });
        ui.add_space(4.0);
        let scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        scroll.show_rows(ui, ui.spacing().interact_size.y, shown.len(), |ui, rows| {
            for c in &shown[rows] {
                ui.horizontal(|ui| {
                    ui.set_min_height(ui.spacing().interact_size.y);
                    let mut on = c.opened(save) == Ok(true);
                    if ui.checkbox(&mut on, "").changed() {
                        result = c.set_opened(save, on);
                    }
                    cell(ui, 190.0, RichText::new(format!("{}, Chest {}", c.place, c.number)));
                    let when = if c.chapter == 0 { "Any chapter".into() } else { format!("Chapter {}", c.chapter) };
                    cell(ui, 110.0, RichText::new(when).color(MUTED));
                    if spoilers {
                        cell(ui, 190.0, RichText::new(c.contents));
                    }
                    if !on && c.chapter > 0 && now > c.chapter.into() {
                        ui.label(RichText::new("missed").color(WARN));
                    }
                });
            }
        });
    });
    result.map(|()| false)
}

const KNOWN: [(Known, &str); 3] =
    [(Known::Met, "Met"), (Known::Defeated, "Defeated"), (Known::Oversoul, "Defeated in Oversoul")];

pub fn monsters(ui: &mut Ui, save: &mut Save, filter: &Filter) -> Result<bool, String> {
    let Filter { search, spoilers, .. } = *filter;
    let mut result = Ok(());
    let all = MONSTERS.iter().enumerate();
    // Like the people, those that the party hasn't met only have a number.
    let all = all.map(|(i, m)| match spoilers || m.known(save, Known::Met) == Ok(true) {
        true => (m, m.name.to_string()),
        false => (m, format!("Monster {}", i + 1)),
    });
    let shown: Vec<_> = all.filter(|(_, name)| name.to_lowercase().contains(search)).collect();
    if shown.is_empty() {
        return Ok(true);
    }
    let [met, defeated, oversoul] = Known::ALL.map(|k| bestiary::count(save, k));
    let note = format!("{} met, {} defeated, {} in Oversoul, of {}", met?, defeated?, oversoul?, MONSTERS.len());
    let about = "In **Oversoul**, after enough monsters of one kind are defeated, the next one is stronger and fights in another way. \
                 The game remembers for each monster if the party has defeated it like that.\n\nThose not met yet have a number \
                 instead of a name until the spoilers are shown.";
    card_with_hint(ui, "Monsters", &note, about, |ui| {
        widgets::drop_menu(ui, "Actions", |ui| {
            let choices = [
                ("Defeated in Oversoul", (Known::Oversoul, true)),
                ("Defeated", (Known::Defeated, true)),
                ("Not Met", (Known::Met, false)),
            ];
            if let Some((how, on)) = widgets::mark_all(ui, shown.len(), MONSTERS.len(), &choices) {
                result = shown.iter().try_for_each(|(m, _)| m.set_known(save, how, on));
                ui.close();
            }
        });
        ui.add_space(4.0);
        let scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        scroll.show_rows(ui, ui.spacing().interact_size.y, shown.len(), |ui, rows| {
            for (m, name) in &shown[rows] {
                ui.horizontal(|ui| {
                    cell(ui, 180.0, name.as_str());
                    for (how, name) in KNOWN {
                        let mut on = m.known(save, how) == Ok(true);
                        if ui.checkbox(&mut on, name).changed() {
                            result = m.set_known(save, how, on);
                        }
                    }
                });
            }
        });
    });
    result.map(|()| false)
}

pub fn people(ui: &mut Ui, save: &mut Save, filter: &Filter) -> Result<bool, String> {
    let Filter { search, spoilers, .. } = *filter;
    let mut result = Ok(());
    let mut met = [false; PEOPLE.len()];
    for (i, m) in met.iter_mut().enumerate() {
        *m = bestiary::person(save, i)?;
    }
    let known = met.iter().filter(|m| **m).count();
    let about = "Their profiles can be read on the airship.\n\nThose not met yet have a number instead of a name until the spoilers are \
                 shown.";
    card_with_hint(ui, "People", &format!("{known} of {} met", PEOPLE.len()), about, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            ui.columns(3, |ui| {
                let named = |i: &usize| spoilers || met[*i];
                let list = (0..PEOPLE.len())
                    .filter(|i| search.is_empty() || (named(i) && PEOPLE[*i].to_lowercase().contains(search)));
                for (at, i) in list.enumerate() {
                    let mut on = met[i];
                    let name = if named(&i) { PEOPLE[i].to_string() } else { format!("Person {}", i + 1) };
                    if ui[at % 3].checkbox(&mut on, name).changed() {
                        result = bestiary::set_person(save, i, on);
                    }
                }
            });
        });
    });
    result.map(|()| false)
}

pub fn tales(ui: &mut Ui, save: &mut Save, filter: &Filter) -> Result<bool, String> {
    let Filter { search, spoilers, .. } = *filter;
    let mut result = Ok(());
    let shown: Vec<_> = TALES.iter().filter(|t| t.name.to_lowercase().contains(search)).collect();
    if shown.is_empty() {
        return Ok(true);
    }
    let note = format!("{} of {} complete", tales::count(save)?, TALES.len());
    let about = "The stories of creatures in the Creature Creator. Some give a prize, which the spoilers show.";
    card_with_hint(ui, "Fiend Tales", &note, about, |ui| {
        ui.horizontal(|ui| {
            let choices = [("Complete", true), ("Not Complete", false)];
            if let Some(on) = widgets::mark_all(ui, shown.len(), TALES.len(), &choices) {
                result = shown.iter().try_for_each(|t| t.set_complete(save, on));
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            columns(ui, "tales", shown.len(), 300.0, |ui, i| {
                let t = shown[i];
                let mut on = t.complete(save) == Ok(true);
                if ui.checkbox(&mut on, t.name).changed() {
                    result = t.set_complete(save, on);
                }
                if let (true, Some(prize)) = (spoilers, t.prize) {
                    ui.label(RichText::new(prize).color(MUTED));
                }
            });
        });
    });
    result.map(|()| false)
}
