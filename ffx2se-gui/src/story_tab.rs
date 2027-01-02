//! Story tab: the scenes that count toward completion, the choices that decide a result, and the events later scenes depend on.

use crate::chains_view::{self, Filter};
use crate::records_view;
use crate::widgets::{self, card_with_hint, cell, chips, MUTED};
use eframe::egui::{self, RichText, Ui};
use ffx2se_core::raw;
use ffx2se_core::save::Save;
use ffx2se_core::story::chains::{self, Part};
use ffx2se_core::story::{self, Event, Scene, EVENTS, SCENES};
use std::ops::Range;

/// Stands for every chapter number above 5.
const OTHER: u8 = 6;

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Scenes,
    Paths,
    Side,
    Goals,
    Chests,
    Monsters,
    People,
    Tales,
    Events,
}

impl Page {
    const ALL: [(Page, &'static str); 9] = [
        (Page::Scenes, "Scenes"),
        (Page::Paths, "Story Paths"),
        (Page::Side, "Side Content"),
        (Page::Goals, "Goals"),
        (Page::Chests, "Chests"),
        (Page::Monsters, "Monsters"),
        (Page::People, "People"),
        (Page::Tales, "Fiend Tales"),
        (Page::Events, "Events"),
    ];

    /// What its search box searches.
    fn searches(self) -> &'static str {
        match self {
            Page::Scenes | Page::Events => "places and scenes",
            Page::Paths | Page::Side => "places",
            Page::Goals => "goals",
            Page::Chests => "chests",
            Page::Monsters => "monsters",
            Page::People => "people",
            Page::Tales => "tales",
        }
    }

    fn has_chapters(self) -> bool {
        matches!(self, Page::Scenes | Page::Paths | Page::Side | Page::Chests | Page::Events)
    }
}

/// Which scenes to list.
#[derive(Default, Clone, Copy, PartialEq)]
enum Show {
    #[default]
    All,
    Seen,
    Unseen,
}

#[derive(Default)]
pub struct State {
    page: Page,
    /// 0 is all of them.
    chapter: u8,
    show: Show,
    search: String,
}

impl State {
    pub fn raw(&self) -> Vec<Range<usize>> {
        match self.page {
            Page::Scenes => raw::scenes(),
            Page::Paths | Page::Side | Page::Goals | Page::Chests | Page::Events => raw::story_flags(),
            Page::Monsters => raw::monsters(),
            Page::People => raw::people(),
            Page::Tales => raw::tales(),
        }
    }
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    egui::Panel::left("story pages").resizable(false).exact_size(130.0).show(ui, |ui| {
        ui.add_space(4.0);
        for (page, name) in Page::ALL {
            if widgets::list_row(ui, st.page == page, name).clicked() && st.page != page {
                st.page = page;
                st.search.clear();
            }
        }
    });
    egui::CentralPanel::default().show(ui, |ui| page(ui, st, save)).inner
}

fn page(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    widgets::search(ui, &mut st.search, st.page.searches());
    if st.page.has_chapters() {
        ui.horizontal_wrapped(|ui| {
            let mut chapters = vec![(0, "All Chapters".to_string())];
            // Scenes that need a certain choice in an earlier chapter have numbers above 5.
            chapters.extend([1, 2, 3, 4, 5, OTHER].map(|c| {
                let name = if c == OTHER { "Other Choices".into() } else { format!("Chapter {c}") };
                if st.page != Page::Scenes {
                    return (c, name);
                }
                let all = SCENES.iter().filter(|s| s.chapter.min(OTHER) == c);
                let seen = all.clone().filter(|s| s.seen(save) == Ok(true)).count();
                (c, format!("{name} ({seen} of {})", all.count()))
            }));
            chips(ui, &mut st.chapter, &chapters);
        });
    }
    ui.horizontal_wrapped(|ui| {
        if st.page == Page::Scenes {
            let show = [(Show::All, "All"), (Show::Seen, "Seen"), (Show::Unseen, "Not Seen")];
            chips(ui, &mut st.show, &show.map(|(s, n)| (s, n.to_string())));
        }
        widgets::spoilers_box(ui);
    });
    ui.add_space(4.0);
    let chapter = if st.page.has_chapters() { st.chapter } else { 0 };
    let filter = Filter { chapter, search: &st.search.trim().to_lowercase(), spoilers: widgets::spoilers(ui.ctx()) };
    let none = match st.page {
        Page::Paths => chains_view::show(ui, save, Part::Story, &filter)?,
        Page::Side => chains_view::show(ui, save, Part::Side, &filter)?,
        Page::Goals => records_view::goals(ui, save, &filter)?,
        Page::Chests => records_view::chests(ui, save, &filter)?,
        Page::Monsters => records_view::monsters(ui, save, &filter)?,
        Page::People => records_view::people(ui, save, &filter)?,
        Page::Tales => records_view::tales(ui, save, &filter)?,
        Page::Events => events(ui, save, &filter)?,
        Page::Scenes => scenes(ui, save, &filter, st.show)?,
    };
    if none {
        widgets::nothing_matches(ui, &mut st.search);
    }
    Ok(())
}

/// A scene without what it is about.
fn hidden(scene: &Scene) -> String {
    let here = || SCENES.iter().filter(|s| (s.chapter, s.place) == (scene.chapter, scene.place));
    let number = here().take_while(|s| s.line != scene.line).count() + 1;
    format!("Scene {number} of {} here", here().count())
}

/// Returns whether there was nothing to list, like the other pages.
fn scenes(ui: &mut Ui, save: &mut Save, filter: &Filter, which: Show) -> Result<bool, String> {
    let seen = story::seen_count(save)?;
    let text = |s: &Scene| if filter.spoilers { s.text.to_string() } else { hidden(s) };
    let shown: Vec<&Scene> = SCENES
        .iter()
        .filter(|s| filter.fits(&[s.chapter.min(OTHER)], &[s.place, &text(s)]))
        .filter(|s| which == Show::All || s.seen(save) == Ok(which == Show::Seen))
        .collect();
    if shown.is_empty() {
        return Ok(true);
    }
    let mut result = Ok(());
    let note = format!("{seen} of {} seen, {}% completion", SCENES.len(), story::percent(save)?);
    let about = "These count toward completion. Marking them changes only that, not how far the story has got.";
    card_with_hint(ui, "Scenes", &note, about, |ui| {
        ui.horizontal(|ui| {
            let choices = [("Seen", true), ("Not Seen", false)];
            if let Some(on) = widgets::mark_all(ui, shown.len(), SCENES.len(), &choices) {
                result = shown.iter().try_for_each(|s| s.set_seen(save, on));
            }
        });
        ui.add_space(4.0);
        let scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]);
        scroll.show_rows(ui, ui.spacing().interact_size.y, shown.len(), |ui, rows| {
            for s in &shown[rows] {
                let mut on = s.seen(save) == Ok(true);
                if line(ui, &mut on, s.chapter, s.place, &text(s)) {
                    result = s.set_seen(save, on);
                }
            }
        });
    });
    result.map(|()| false)
}

fn events(ui: &mut Ui, save: &mut Save, filter: &Filter) -> Result<bool, String> {
    let mut result = Ok(());
    let text = |e: &Event| if filter.spoilers { e.text.to_string() } else { chains::without_spoilers(e) };
    let shown: Vec<_> = EVENTS.iter().filter(|e| filter.fits(&[e.chapter.min(OTHER)], &[e.place, &text(e)])).collect();
    if shown.is_empty() {
        return Ok(true);
    }
    let happened = EVENTS.iter().filter(|e| e.happened(save) == Ok(true)).count();
    let about = "What happened in the story. Later scenes depend on these.";
    card_with_hint(ui, "Events", &format!("{happened} of {} happened", EVENTS.len()), about, |ui| {
        ui.label(RichText::new(widgets::UNTRIED).color(MUTED));
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for e in shown {
                let mut on = e.happened(save) == Ok(true);
                if line(ui, &mut on, e.chapter, e.place, &text(e)) {
                    result = chains::set_event(save, e, on);
                }
            }
        });
    });
    result.map(|()| false)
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
