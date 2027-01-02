//! Story paths and side content: which choices lead to which result, and until when they can be made.

use crate::widgets::{blocks, card, chips, MUTED, OK, RED, WARN};
use eframe::egui::{self, Color32, RichText, Ui};
use ffx2se_core::fields::{self, Value};
use ffx2se_core::save::Save;
use ffx2se_core::story::chains::{self, Chain, Outcome, Part, StepState, CHAINS, CULPRITS};

/// What the filters above the list let through.
pub struct Filter<'a> {
    /// 0 is all of them.
    pub chapter: u8,
    /// In lower case.
    pub search: &'a str,
    pub spoilers: bool,
}

impl Filter<'_> {
    pub fn fits(&self, chapters: &[u8], words: &[&str]) -> bool {
        (self.chapter == 0 || chapters.contains(&self.chapter))
            && words.iter().any(|w| w.to_lowercase().contains(self.search))
    }

    fn chain(&self, c: &Chain) -> bool {
        let chapters: Vec<_> = c.steps.iter().map(|s| s.until).collect();
        let mut words = vec![c.name];
        words.extend(c.steps.iter().map(|s| s.place));
        if self.spoilers {
            words.push(c.lost);
            words.extend(c.steps.iter().map(|s| s.text));
        }
        self.fits(&chapters, &words)
    }
}

/// Returns whether there was nothing to list.
pub fn show(ui: &mut Ui, save: &mut Save, part: Part, filter: &Filter) -> Result<bool, String> {
    let mut result = Ok(());
    let mut keep = |r: Result<(), String>| {
        if r.is_err() {
            result = r;
        }
    };
    let list: Vec<_> = CHAINS.iter().filter(|c| c.part == part && filter.chain(c)).collect();
    let has_faction = part == Part::Story && filter.fits(&[2], &["Faction", "Youth League", "New Yevon"]);
    let has_mystery = part == Part::Story && filter.fits(&[5], &["Mi'ihen Highroad"]);
    if list.is_empty() && !has_faction && !has_mystery {
        return Ok(true);
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        let note = match part {
            Part::Story => {
                "How the story of each place ends. A result that is recorded already follows when a choice before it \
                 changes. That comes from the game's scripts, and is untested in the game."
            }
            Part::Side => "Optional content that can be missed. It never leads to the lesser ending of a place.",
        };
        ui.label(RichText::new(note).color(MUTED));
        ui.add_space(4.0);
        // Room for the scroll bar.
        ui.set_max_width(ui.available_width() - 12.0);
        ui.columns(2, |ui| {
            let mut side = 0;
            if has_faction {
                keep(faction(&mut ui[0], save));
            }
            if has_mystery {
                keep(mystery(&mut ui[1], save, filter.spoilers));
            }
            for c in &list {
                keep(chain(&mut ui[side], save, c, filter.spoilers));
                side = 1 - side;
            }
        });
    });
    result.map(|()| false)
}

fn chain(ui: &mut Ui, save: &mut Save, c: &Chain, spoilers: bool) -> Result<(), String> {
    let chapter = chapter(save)?;
    let outcome = c.outcome(save)?;
    let r = card(ui, c.name, "", |ui| {
        let (text, color) = match outcome {
            Outcome::WillBeLesser if c.steps_are_apart() => ("Some were missed", WARN),
            _ => words(outcome, c.part),
        };
        ui.label(RichText::new(text).color(color));
        for (i, step) in c.steps.iter().enumerate() {
            let state = step.state(save)?;
            ui.horizontal_wrapped(|ui| {
                let mut on = state == StepState::Done;
                let text = if spoilers { step.text.to_string() } else { hidden(c, i) };
                let known = state != StepState::Cleared;
                if ui.add_enabled(known, egui::Checkbox::new(&mut on, text)).changed() {
                    c.set_step(save, i, on)?;
                }
                if let (Some((now, need)), true) = (step.progress(save)?, known) {
                    ui.label(RichText::new(format!("{now} of {need}")).color(MUTED));
                    blocks(ui, now, need, OK);
                }
                Ok::<(), String>(())
            })
            .inner?;
            let (when, color) = deadline(state, step.until, chapter);
            let mut line = format!("{}, {when}", step.place);
            let also: Vec<_> = c.also(i).map(|c| c.name).collect();
            if !also.is_empty() {
                line = format!("{line}. Also decides {}", also.join(" and "));
            }
            ui.indent(i, |ui| ui.label(RichText::new(line).color(color)));
        }
        let lost = match (spoilers, c.part) {
            (true, _) => format!("At stake: {}.", c.lost),
            (false, Part::Story) => "If one is missed, this ends with the lesser result.".into(),
            (false, Part::Side) if c.steps_are_apart() => "Each one is for itself.".into(),
            (false, Part::Side) => "If one is missed, something optional is lost.".into(),
        };
        ui.label(RichText::new(lost).color(MUTED));
        Ok(())
    });
    ui.add_space(8.0);
    r
}

/// A step without what it is about.
fn hidden(c: &Chain, step: usize) -> String {
    if c.steps.len() == 1 {
        "The deciding step".into()
    } else {
        format!("Step {} of {}", step + 1, c.steps.len())
    }
}

fn deadline(state: StepState, until: u8, chapter: u8) -> (String, Color32) {
    match state {
        StepState::Done => ("done".into(), OK),
        StepState::Missed => (format!("locked since the end of Chapter {until}"), RED),
        StepState::Cleared => ("not known: the ending clears this".into(), MUTED),
        StepState::Open if until == chapter => (format!("will be locked after Chapter {until}, which is now"), WARN),
        StepState::Open => (format!("will be locked after Chapter {until}"), MUTED),
    }
}

fn words(outcome: Outcome, part: Part) -> (&'static str, Color32) {
    match (outcome, part) {
        (Outcome::Good, Part::Story) => ("Ended with the better result", OK),
        (Outcome::Good, Part::Side) => ("Complete", OK),
        (Outcome::Lesser, _) => ("Ended with the lesser result", WARN),
        (Outcome::WillBeGood, Part::Story) => ("On course for the better result", OK),
        (Outcome::WillBeGood, Part::Side) => ("All steps done", OK),
        (Outcome::WillBeLesser, Part::Story) => ("On course for the lesser result", RED),
        (Outcome::WillBeLesser, Part::Side) => ("Locked", RED),
        (Outcome::Open, _) => ("Still open", MUTED),
        (Outcome::Cleared, _) => ("Not known: the ending clears this", MUTED),
    }
}

fn chapter(save: &Save) -> Result<u8, String> {
    let n = fields::find("chapter")?.as_game_reads(save)?;
    Ok(u8::try_from(n).unwrap_or(u8::MAX))
}

fn faction(ui: &mut Ui, save: &mut Save) -> Result<(), String> {
    let f = fields::find("faction")?;
    let r = card(ui, "Faction", "chosen in Chapter 2", |ui| {
        let now = f.as_game_reads(save)?;
        let mut picked = now;
        ui.horizontal_wrapped(|ui| {
            chips(ui, &mut picked, &[(0, "None yet".into()), (1, "Youth League".into()), (2, "New Yevon".into())]);
        });
        if picked != now {
            f.write(save, Value::Int(picked as u32))?;
        }
        let note =
            "The choice locks out the missions and scenes of the other one. Those that were seen already stay seen.";
        ui.label(RichText::new(note).color(MUTED));
        Ok(())
    });
    ui.add_space(8.0);
    r
}

fn mystery(ui: &mut Ui, save: &mut Save, spoilers: bool) -> Result<(), String> {
    let outcome = chains::mystery_outcome(save)?;
    let r = card(ui, "Mi'ihen Highroad", "decided in Chapter 5", |ui| {
        let (text, color) = words(outcome, Part::Story);
        ui.label(RichText::new(text).color(color));
        if outcome == Outcome::Cleared {
            return Ok(());
        }
        if spoilers {
            let now = chains::culprit(save)?;
            let mut picked = now;
            let names: Vec<_> = CULPRITS.iter().enumerate().map(|(i, c)| (Some(i), c.name.to_string())).collect();
            ui.horizontal_wrapped(|ui| chips(ui, &mut picked, &names));
            let mut clues = Vec::new();
            for c in CULPRITS {
                let (have, all) = c.clues(save)?;
                clues.push(format!("{} {have} of {all}", c.name));
            }
            let clues =
                format!("Clues found: {}. In the game, only someone with all clues can be named.", clues.join(", "));
            ui.label(RichText::new(clues));
            if let (Some(who), true) = (picked, picked != now) {
                chains::name_culprit(save, who)?;
            }
        }
        let note = if spoilers {
            "Naming the prophet or Rin, or nobody, ends it with Episode Concluded."
        } else {
            "One choice near the end decides it. Turn on the spoilers to see or change it."
        };
        ui.label(RichText::new(note).color(MUTED));
        Ok(())
    });
    ui.add_space(8.0);
    r
}
