//! Story tab: the scenes that count toward completion, the choices that decide a result, and the events later scenes depend on.

use crate::chains_view::{self, Filter};
use crate::records_view;
use crate::widgets::{card, cell, chips, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::save::Save;
use ffx2se_core::story::chains::{self, Part};
use ffx2se_core::story::{self, Scene, EVENTS, SCENES};

/// Stands for every chapter number above 5.
const OTHER: u8 = 6;

#[derive(Default, Clone, Copy, PartialEq)]
enum Show {
    #[default]
    All,
    Seen,
    Unseen,
    Paths,
    Side,
    Goals,
    Chests,
    Monsters,
    People,
    Tales,
    Events,
}

#[derive(Default)]
pub struct State {
    /// 0 is all of them.
    chapter: u8,
    show: Show,
    search: String,
    /// Say what the steps and results are.
    spoilers: bool,
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let seen = story::seen_count(save)?;
    ui.add_space(4.0);
    // The other pages have no chapters.
    let by_chapter = !matches!(st.show, Show::Goals | Show::Monsters | Show::People | Show::Tales);
    ui.add_enabled_ui(by_chapter, |ui| {
        ui.horizontal_wrapped(|ui| {
            let mut chapters = vec![(0, "All chapters".to_string())];
            // Scenes that need a certain choice in an earlier chapter have numbers above 5.
            chapters.extend([1, 2, 3, 4, 5, OTHER].map(|c| {
                let all = SCENES.iter().filter(|s| s.chapter.min(OTHER) == c);
                let seen = all.clone().filter(|s| s.seen(save) == Ok(true)).count();
                let name = if c == OTHER { "Other choices".into() } else { format!("Chapter {c}") };
                (c, format!("{name} ({seen}/{})", all.count()))
            }));
            chips(ui, &mut st.chapter, &chapters);
        })
    });
    ui.horizontal_wrapped(|ui| {
        let show = [
            (Show::All, "All"),
            (Show::Seen, "Seen"),
            (Show::Unseen, "Not seen"),
            (Show::Paths, "Story paths"),
            (Show::Side, "Side content"),
            (Show::Goals, "Goals"),
            (Show::Chests, "Chests"),
            (Show::Monsters, "Monsters"),
            (Show::People, "People"),
            (Show::Tales, "Fiend tales"),
            (Show::Events, "Events"),
        ];
        chips(ui, &mut st.show, &show.map(|(s, n)| (s, n.to_string())));
        ui.add(egui::TextEdit::singleline(&mut st.search).hint_text("Find place or text…").desired_width(220.0));
        if !matches!(st.show, Show::All | Show::Seen | Show::Unseen | Show::Monsters) {
            ui.checkbox(&mut st.spoilers, "Show spoilers");
        }
    });
    ui.add_space(4.0);
    let q = st.search.to_lowercase();
    let fits = |chapter: u8, place: &str, text: &str| {
        (st.chapter == 0 || st.chapter == chapter.min(OTHER))
            && (place.to_lowercase().contains(&q) || text.to_lowercase().contains(&q))
    };
    let part = match st.show {
        Show::Paths => Some(Part::Story),
        Show::Side => Some(Part::Side),
        _ => None,
    };
    if let Some(part) = part {
        return chains_view::show(ui, save, part, &Filter { chapter: st.chapter, search: &q, spoilers: st.spoilers });
    }
    match st.show {
        Show::Goals => return records_view::goals(ui, save, &q, st.spoilers),
        Show::Chests => return records_view::chests(ui, save, st.chapter, &q, st.spoilers),
        Show::Monsters => return records_view::monsters(ui, save, &q),
        Show::People => return records_view::people(ui, save, &q, st.spoilers),
        Show::Tales => return records_view::tales(ui, save, &q, st.spoilers),
        _ => {}
    }
    if st.show == Show::Events {
        return events(ui, save, st.spoilers, fits);
    }
    let shown: Vec<&Scene> = SCENES
        .iter()
        .filter(|s| fits(s.chapter, s.place, s.text))
        .filter(|s| st.show == Show::All || s.seen(save) == Ok(st.show == Show::Seen))
        .collect();
    let mut result = Ok(());
    let note = format!("{seen} of {} seen, {}% completion", SCENES.len(), story::percent(save)?);
    card(ui, "Scenes", &note, |ui| {
        ui.horizontal(|ui| {
            for (name, on) in [("Mark listed as seen", true), ("Mark listed as not seen", false)] {
                if ui.add_enabled(!shown.is_empty(), egui::Button::new(name)).clicked() {
                    result = shown.iter().try_for_each(|s| s.set_seen(save, on));
                }
            }
            let note = "This changes the completion only, not how far the story has got.";
            ui.label(RichText::new(note).small().color(MUTED));
        });
        ui.add_space(4.0);
        let scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        scroll.show_rows(ui, ui.spacing().interact_size.y, shown.len(), |ui, rows| {
            for s in &shown[rows] {
                let mut on = s.seen(save) == Ok(true);
                if line(ui, &mut on, s.chapter, s.place, s.text) {
                    result = s.set_seen(save, on);
                }
            }
        });
    });
    result
}

fn events(ui: &mut Ui, save: &mut Save, spoilers: bool, fits: impl Fn(u8, &str, &str) -> bool) -> Result<(), String> {
    let mut result = Ok(());
    card(ui, "Events", "later scenes depend on these; untested", |ui| {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for e in EVENTS {
                let text = if spoilers { e.text.into() } else { chains::without_spoilers(e) };
                if !fits(e.chapter, e.place, &text) {
                    continue;
                }
                let mut on = e.happened(save) == Ok(true);
                if line(ui, &mut on, e.chapter, e.place, &text) {
                    result = chains::set_event(save, e, on);
                }
            }
        });
    });
    result
}

/// A checkbox with the scene's chapter and place. Returns true if it was clicked.
fn line(ui: &mut Ui, on: &mut bool, chapter: u8, place: &str, text: &str) -> bool {
    ui.horizontal(|ui| {
        ui.set_min_height(ui.spacing().interact_size.y);
        let clicked = ui.checkbox(on, "").changed();
        let place = RichText::new(format!("{chapter}  {place}")).color(MUTED);
        cell(ui, 210.0, place);
        ui.add(egui::Label::new(text).truncate());
        clicked
    })
    .inner
}
