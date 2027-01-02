//! The Blitzball window: the party's team, what it has won, and the players it can sign.

use crate::pop_out::Look;
use crate::widgets::{self, MUTED, OK, WARN};
use crate::App;
use eframe::egui::{self, DragValue, RichText, Ui};
use ffx2se_core::blitzball::{self, Attribute, Extra, Opponent, EXTRA_TRAINING, SHOTS, TEAMS};
use ffx2se_core::save::Save;

const LOOK: Look =
    Look { id: "blitzball", title: "Blitzball - FFX-2 Save Editor", size: [1120.0, 760.0], min: [900.0, 480.0] };

#[derive(Default)]
pub struct State {
    pub open: bool,
    /// The player to sign.
    picked: Option<u8>,
}

impl App {
    pub fn blitzball_window(&mut self, ctx: &egui::Context) {
        if !self.blitzball.open || self.session.is_none() {
            self.blitzball.open = false;
            return;
        }
        let open = self.pop_out(ctx, &LOOK, |app, ui| {
            egui::Panel::bottom("blitzball_save").show(ui, |ui| {
                ui.add_space(4.0);
                let waiting = app.session.as_ref().filter(|s| s.unsaved());
                let waiting = waiting.map_or(0, |s| blitzball::lines(&s.saved, &s.file.save).len());
                app.save_row(ui, waiting);
            });
            let Some(s) = app.session.as_mut() else { return };
            if let Err(e) = show(ui, &mut app.blitzball, &mut s.file.save) {
                app.status = format!("That didn't work: {e}");
            }
        });
        self.blitzball.open &= open;
    }
}

/// The button that opens the window.
pub fn button(ui: &mut Ui, st: &mut State) {
    let tip = "Opens a window of its own: the players of your team, attributes, contracts, wins and command points";
    if ui.button("Blitzball…").on_hover_text(tip).clicked() {
        st.open = !st.open;
    }
}

fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    if !blitzball::is_set_up(save) {
        ui.heading("Blitzball hasn't started in this save");
        ui.label(
            "The game puts the teams together when you first open the blitzball menu in Luca, late in the story. Do \
             that, save, and open the save here again.",
        );
        return Ok(());
    }
    let note = "Worked out from the game's scripts and not tried in the game yet, so use Save As with a free slot.";
    ui.label(RichText::new(note).color(WARN));
    ui.add_space(6.0);
    egui::ScrollArea::both()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            club(ui, save)?;
            ui.add_space(10.0);
            let count = blitzball::gullwings(save).len();
            let title = format!("{count} players, at least {} for a match", blitzball::FEWEST);
            widgets::card(ui, TEAMS[5], &title, |ui| {
                bulk(ui, save)?;
                ui.add_space(6.0);
                players(ui, save)?;
                ui.add_space(8.0);
                signing(ui, st, save)
            })
        })
        .inner
}

/// What the team as a whole has.
fn club(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    ui.columns(2, |ui| {
        let left =
            widgets::card(&mut ui[0], "Command points and wins", "", |ui| {
                egui::Grid::new("club").num_columns(3).spacing([16.0, 6.0]).show(ui, |ui| {
                let most = blitzball::most_points(save);
                ui.label("Command points");
                let mut points = blitzball::points(save);
                if ui.add(DragValue::new(&mut points).range(0..=most).update_while_editing(false)).changed() {
                    blitzball::set_points(save, points)?;
                }
                ui.label(RichText::new(format!("of {most} at this team level")).color(MUTED));
                ui.end_row();
                ui.label("Wins");
                let old = blitzball::wins(save);
                let mut wins = old;
                let field = DragValue::new(&mut wins).range(0..=blitzball::TOP_WINS).update_while_editing(false);
                let tip = "The game goes by the wins for the team level, the scout level and the most command points, \
                           so these change with them. The best scout level comes with 58 wins.";
                ui.add(field).on_hover_text(tip);
                if wins != old {
                    blitzball::set_wins(save, wins)?;
                }
                let (level, scout) = (blitzball::team_level(wins), blitzball::scout_level(save));
                ui.label(RichText::new(format!("team level {level}, scout level {scout}")).color(MUTED));
                ui.end_row();
                Ok::<(), String>(())
            })
            .inner
            });
        let right = widgets::card(&mut ui[1], "Prizes", "", |ui| {
            egui::Grid::new("prizes")
                .num_columns(2)
                .spacing([16.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Extra training commands");
                    let old = blitzball::extra_training(save);
                    let mut count = old;
                    let text = |n: usize| if n == 0 { "None".into() } else { EXTRA_TRAINING[..n].join(", ") };
                    let list = egui::ComboBox::from_id_salt("extra training").selected_text(text(old)).width(330.0);
                    list.show_ui(ui, |ui| {
                        for n in 0..=EXTRA_TRAINING.len() {
                            ui.selectable_value(&mut count, n, text(n));
                        }
                    });
                    if count != old {
                        blitzball::set_extra_training(save, count)?;
                    }
                    ui.end_row();
                    for (which, name, hidden) in [
                        (Extra::Aurochs, TEAMS[6], "First extra opponent"),
                        (Extra::Abes, TEAMS[7], "Second extra opponent"),
                    ] {
                        let old = blitzball::opponent(save, which);
                        let mut now = old;
                        ui.label(if old == Opponent::Hidden { hidden } else { name });
                        ui.horizontal(|ui| {
                            for o in Opponent::ALL {
                                ui.selectable_value(&mut now, o, o.label());
                            }
                        });
                        if now != old {
                            blitzball::set_opponent(save, which, now)?;
                        }
                        ui.end_row();
                    }
                    Ok::<(), String>(())
                })
                .inner
        });
        left.and(right)
    })
}

/// Edits of the whole team.
fn bulk(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let team = blitzball::gullwings(save).to_vec();
    ui.horizontal_wrapped(|ui| {
        let tip = "Every attribute goes to the highest that training brings it to";
        if ui.button("Train Everyone Fully").on_hover_text(tip).clicked() {
            for (&id, a) in team.iter().flat_map(|id| Attribute::ALL.map(|a| (id, a))) {
                let best = blitzball::most(save, id, a).max(blitzball::attribute(save, id, a));
                blitzball::set_attribute(save, id, a, best)?;
            }
        }
        let tip = "Doubles how high every attribute can get, as a prize of the league does for one at a time. The \
                   attributes themselves stay as they are.";
        if ui.button("Intensive Training for Everyone").on_hover_text(tip).clicked() {
            for (&id, a) in team.iter().flat_map(|id| Attribute::ALL.map(|a| (id, a))) {
                blitzball::set_raised(save, id, a, true)?;
            }
        }
        let mut everyone = |change: fn(&mut blitzball::Condition)| {
            team.iter().try_for_each(|&id| {
                let mut c = blitzball::condition(save, id);
                change(&mut c);
                blitzball::set_condition(save, id, c)
            })
        };
        if ui.button("Heal and Rest").on_hover_text("No injuries and no fatigue").clicked() {
            everyone(|c| (c.fatigue, c.matches_out) = (0, 0))?;
        }
        if ui.button("Long Contracts").on_hover_text("99 matches for everyone, as the first players have").clicked() {
            everyone(|c| c.contract = blitzball::TOP_CONTRACT)?;
        }
        if ui.button("Teach Both Shots").on_hover_text(SHOTS.join(" and ")).clicked() {
            everyone(|c| c.shots = [true; 2])?;
        }
        if ui.button("Perfect Teamwork").on_hover_text("99 between all players of the team").clicked() {
            blitzball::perfect_teamwork(save)?;
        }
        Ok(())
    })
    .inner
}

fn players(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let team = blitzball::gullwings(save).to_vec();
    let mut gone = None;
    egui::Grid::new("players")
        .striped(true)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            let head = |ui: &mut Ui, text: &str, tip: &str| {
                ui.label(RichText::new(text).small().color(MUTED)).on_hover_text(tip);
            };
            head(ui, "Player", "In the order of the game's lists");
            Attribute::SHOWN.into_iter().for_each(|a| head(ui, a.label(), a.tip()));
            head(ui, "FTG", "Fatigue: high fatigue brings injuries and mistakes");
            head(ui, "OUT", "Matches until an injury has healed");
            head(ui, "CNT", "Matches left in the contract");
            SHOTS.into_iter().for_each(|s| head(ui, s, "Learned from a prize"));
            head(ui, "", "");
            ui.end_row();
            for id in team.iter().copied() {
                ui.label(blitzball::name(id).unwrap_or("?"));
                for a in Attribute::SHOWN {
                    attribute(ui, save, id, a)?;
                }
                let old = blitzball::condition(save, id);
                let mut c = old;
                let number = |ui: &mut Ui, n: &mut u8, top: u8| {
                    ui.add(DragValue::new(n).range(0..=top).update_while_editing(false));
                };
                number(ui, &mut c.fatigue, blitzball::TOP_FATIGUE);
                number(ui, &mut c.matches_out, 10);
                number(ui, &mut c.contract, blitzball::TOP_CONTRACT);
                for shot in &mut c.shots {
                    ui.checkbox(shot, "");
                }
                if c != old {
                    blitzball::set_condition(save, id, c)?;
                }
                let enough = team.len() > blitzball::FEWEST;
                let release = ui.add_enabled(enough, egui::Button::new("Release").small());
                let release = release.on_hover_text("Ends the contract. A player from another team goes back there.");
                if release.on_disabled_hover_text("A match needs eight players. Sign another one first.").clicked() {
                    gone = Some(id);
                }
                ui.end_row();
            }
            Ok::<(), String>(())
        })
        .inner?;
    let note = "Right-click an attribute for intensive training, which doubles its limit. Limits differ by player.";
    ui.label(RichText::new(note).small().color(MUTED));
    gone.map_or(Ok(()), |id| blitzball::release(save, id))
}

fn attribute(ui: &mut Ui, save: &mut Save, id: u8, a: Attribute) -> Result<(), String> {
    let (old, most) = (blitzball::attribute(save, id, a), blitzball::most(save, id, a));
    let raised = blitzball::is_raised(save, id, a);
    let mut now = old;
    let r = ui
        .scope(|ui| {
            if raised {
                ui.visuals_mut().override_text_color = Some(OK);
            }
            ui.add(DragValue::new(&mut now).range(0..=most.max(old)).update_while_editing(false))
        })
        .inner;
    let extra = if raised { ", with intensive training" } else { "" };
    let r = r.on_hover_text(format!("{}\nat most {most}{extra}", a.tip()));
    let mut result = if now == old { Ok(()) } else { blitzball::set_attribute(save, id, a, now) };
    r.context_menu(|ui| {
        let mut on = raised;
        if ui.checkbox(&mut on, format!("Intensive training in {}", a.label())).changed() {
            result = blitzball::set_raised(save, id, a, on);
            ui.close();
        }
    });
    result
}

fn signing(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let free: Vec<u8> = blitzball::free_agents(save).collect();
    st.picked = st.picked.filter(|id| free.contains(id)).or(free.first().copied());
    let Some(id) = st.picked else { return Ok(()) };
    let name = |id| blitzball::name(id).unwrap_or("?");
    ui.horizontal_wrapped(|ui| {
        ui.label("Player without a team");
        egui::ComboBox::from_id_salt("sign").selected_text(name(id)).height(420.0).show_ui(ui, |ui| {
            for &f in &free {
                ui.selectable_value(&mut st.picked, Some(f), name(f));
            }
        });
        let room = blitzball::gullwings(save).len() < blitzball::ROOM;
        let sign = ui.add_enabled(room, egui::Button::new("Sign"));
        let sign = sign.on_hover_text("A contract for 10 matches, as from scouting, but without command points");
        if sign.on_disabled_hover_text("The team has twelve players already.").clicked() {
            blitzball::sign(save, id)?;
        }
        let of = |f: fn(&Save, u8, Attribute) -> u8| {
            Attribute::SHOWN.map(|a| format!("{} {}", a.label(), f(save, id, a))).join("  ")
        };
        ui.label(RichText::new(format!("now  {}", of(blitzball::attribute))).small());
        ui.label(RichText::new(format!("limits  {}", of(blitzball::most))).small().color(MUTED));
        Ok(())
    })
    .inner
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// What the game does on the first visit, as far as the window needs it.
    pub fn start(save: &mut Save) {
        save.set(0x1F8E, &[1]).unwrap();
        save.set(0x1E03, &[0, 0, 0, 0, 0, 8, 0, 0]).unwrap();
        save.set(0x1D3D + 5 * 12, &[94, 97, 98, 93, 92, 95, 99, 96, 100, 100, 100, 100]).unwrap();
        blitzball::set_wins(save, 0).unwrap();
    }

    pub fn draw() -> impl FnMut(&mut Ui, &mut Save) {
        let mut st = State { open: true, picked: None };
        move |ui, save| show(ui, &mut st, save).unwrap()
    }
}
