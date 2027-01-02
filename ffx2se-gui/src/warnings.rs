//! The ⚠ menu at the right end of the open save's row: the one place for everything the app finds odd in the save. Yellow
//! can break something in the game, grey is only not what the game would have there. A Fix button puts each one right.
//!
//! What is wrong inside a save is worked out by `ffx2se_core::checks`, so a new check belongs there. Here are only those that
//! need to know the file as it was opened.

use crate::palette;
use crate::pop_out::{self, Window};
use crate::widgets::{REVIEW, WARN};
use crate::{App, Session, Tab};
use eframe::egui::{self, Align, Color32, Layout, RichText, Ui};
use ffx2se_core::checks::{self, Fix, Level, Place, Problem};
use ffx2se_core::fields;
use ffx2se_core::save::{CrcStatus, Save};

/// Width of a line's text, and of the button after it.
const TEXT_W: f32 = 450.0;
const FIX_W: f32 = 56.0;
/// The list scrolls when it is higher than this.
const LIST_H: f32 = 420.0;

/// Where the party is. The numbers belong together.
const LOCATION: [&str; 4] = ["room", "spawn_point", "last_room", "last_spawn_point"];

#[derive(Debug, Clone, PartialEq)]
pub enum Repair {
    Save(Fix),
    /// Go back to where the file has the party.
    Location,
    SaveAs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Warning {
    pub level: Level,
    pub text: String,
    /// More about it, on hover.
    pub tip: String,
    /// What to show when it is clicked.
    pub place: Option<Place>,
    /// What the button does, and the words for that.
    pub fix: Option<(Repair, String)>,
}

impl From<Problem> for Warning {
    fn from(p: Problem) -> Warning {
        let fix = Some((Repair::Save(p.fix), p.fix_tip));
        Warning { level: p.level, text: p.text, tip: p.tip, place: Some(p.place), fix }
    }
}

/// About the file as it was opened: an edit leaves the checksum out of date until it is saved, which is no fault.
fn wrong_checksum(s: &Session) -> Option<Warning> {
    matches!(s.saved.crc_status(), CrcStatus::Mismatch { .. }).then(|| Warning {
        level: Level::Risk,
        text: "The checksum of this file is wrong, so it may be damaged".into(),
        tip: "Saving writes a correct checksum, but doesn't repair anything else.".into(),
        place: None,
        fix: None,
    })
}

/// The pop-up for this comes only once.
fn autosave(s: &Session) -> Option<Warning> {
    s.is_autosave.then(|| Warning {
        level: Level::Review,
        text: "This is the game's autosave, which the game can overwrite".into(),
        tip: "The game writes ffx2_000 in its saves folder by itself. A copy under another name is safe from that."
            .into(),
        place: None,
        fix: Some((Repair::SaveAs, "Save under another name, as Save As… does".into())),
    })
}

/// There is no list of the rooms, so any change of them is worth a warning.
fn moved(s: &Session) -> Result<Option<Warning>, String> {
    for name in LOCATION {
        let f = fields::find(name)?;
        if f.read(&s.file.save)? != f.read(&s.saved)? {
            return Ok(Some(Warning {
                level: Level::Risk,
                text: "The party is somewhere else than in the file".into(),
                tip: "The game loads the room and the spawn point by these numbers. That it can't handle a room that doesn't \
                      exist, or that the story isn't ready for, is a guess."
                    .into(),
                place: Some(Place::Misc),
                fix: Some((Repair::Location, "Go back to the location in the file".into())),
            }));
        }
    }
    Ok(None)
}

fn go_back(s: &mut Session) -> Result<(), String> {
    for name in LOCATION {
        let f = fields::find(name)?;
        f.write(&mut s.file.save, f.read(&s.saved)?)?;
    }
    Ok(())
}

/// The problems in the save, and the save they belong to, because finding them takes a few milliseconds.
pub type Checked = Option<(Save, Result<Vec<Problem>, String>)>;

impl App {
    /// Everything to warn about, the yellow ones first.
    pub fn warning_list(&mut self) -> Vec<Warning> {
        let Some(s) = self.session.as_ref() else { return Vec::new() };
        let save = &s.file.save;
        if self.checked.as_ref().is_none_or(|(seen, _)| seen != save) {
            self.checked = Some((save.clone(), checks::list(save)));
        }
        let mut out: Vec<_> = wrong_checksum(s).into_iter().collect();
        out.extend(autosave(s));
        let mut failed = None;
        match moved(s) {
            Ok(w) => out.extend(w),
            Err(e) => failed = Some(e),
        }
        match &self.checked {
            Some((_, Ok(list))) => out.extend(list.iter().cloned().map(Warning::from)),
            Some((_, Err(e))) => failed = Some(e.clone()),
            None => {}
        }
        if let Some(e) = failed {
            self.status = format!("Could not check the save: {e}");
        }
        out.sort_by_key(|w| w.level);
        out
    }

    pub fn warnings(&mut self, ui: &mut Ui) {
        let list = self.warning_list();
        let Some(worst) = list.first() else { return };
        let button = egui::Button::new(RichText::new(format!("⚠ {} ⏷", list.len())).color(palette::CRUST))
            .fill(color(worst.level));
        let (mut go, mut fix) = (None, None);
        let stay_open =
            egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        egui::containers::menu::MenuButton::from_button(button).config(stay_open).ui(ui, |ui| {
            ui.set_width(TEXT_W + FIX_W + 2.0 * ui.spacing().item_spacing.x);
            // Menus take the padding away.
            ui.spacing_mut().button_padding = egui::vec2(8.0, 5.0);
            // As high as the list up to the limit. Without the minimum it stays at the height it first opened with.
            egui::ScrollArea::vertical().max_height(LIST_H).min_scrolled_height(LIST_H).show(ui, |ui| {
                for w in &list {
                    ui.horizontal_top(|ui| {
                        let left = Layout::top_down_justified(Align::Min);
                        ui.allocate_ui_with_layout(egui::vec2(TEXT_W, 0.0), left, |ui| {
                            let text = egui::Button::new(RichText::new(&w.text).color(color(w.level))).wrap();
                            if ui.add(text).on_hover_text(&w.tip).clicked() {
                                go = w.place;
                            }
                        });
                        let Some((repair, does)) = &w.fix else { return };
                        // Menus draw buttons without a background; these should stand out from the text.
                        let text = RichText::new("Fix").color(palette::CRUST);
                        let b = egui::Button::new(text).fill(color(w.level)).min_size(egui::vec2(FIX_W, 0.0));
                        if ui.add(b).on_hover_text(does).clicked() {
                            fix = Some((repair.clone(), does.clone()));
                        }
                    });
                }
            });
            // After a fix the list stays open for the next one.
            if go.is_some() || (fix.is_some() && list.len() == 1) {
                ui.close();
            }
        });
        if let Some(place) = go {
            self.go_to(place, ui.ctx());
        }
        if let Some((repair, does)) = fix {
            self.fix(&repair, &does);
        }
    }

    /// Run the button of one warning. `does` is what it says it does.
    pub fn fix(&mut self, repair: &Repair, does: &str) {
        if *repair == Repair::SaveAs {
            self.save_as();
            return;
        }
        let Some(s) = self.session.as_mut() else { return };
        let result = match repair {
            Repair::SaveAs => Ok(()),
            Repair::Save(fix) => fix.apply(&mut s.file.save),
            Repair::Location => go_back(s),
        };
        self.status = match result {
            Ok(()) => format!("Fixed: {does}"),
            Err(e) => format!("Could not fix this: {e}"),
        };
    }

    fn go_to(&mut self, place: Place, ctx: &egui::Context) {
        match place {
            Place::Coins => self.items.show_coins(),
            Place::Pods => self.items.show_pods(),
            Place::Items => self.items.show_bag(),
            Place::Minigames => self.misc.show_minigames(),
            Place::Misc => self.misc.show_general(),
            _ => {}
        }
        self.tab = Some(match place {
            Place::Character(who) => {
                self.character = who;
                Tab::Characters
            }
            Place::Creature(slot) => {
                self.creatures.show_slot(slot);
                pop_out::show(ctx, Window::Creatures);
                return;
            }
            Place::Blitzball => {
                pop_out::show(ctx, Window::Blitzball);
                return;
            }
            Place::Items | Place::Coins | Place::Pods => Tab::Items,
            Place::Dresspheres => Tab::Dresspheres,
            Place::Story => Tab::Story,
            Place::Misc | Place::Minigames => Tab::Misc,
        });
    }

    /// The yellow warnings about values that the user hasn't agreed to yet, which saving asks about. Saving puts the checksum
    /// right by itself, so that one, without a fix, doesn't count.
    pub fn risks(&mut self) -> Vec<String> {
        let list = self.warning_list().into_iter();
        let risks = list.filter(|w| w.level == Level::Risk && w.fix.is_some()).map(|w| w.text);
        risks.filter(|text| !self.accepted.contains(text)).collect()
    }
}

pub fn color(level: Level) -> Color32 {
    match level {
        Level::Risk => WARN,
        Level::Review => REVIEW,
    }
}
