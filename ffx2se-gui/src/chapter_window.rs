//! The Chapter Skip window: pick a point of the story to move the open save to. Auto-Build brings the party up to it.

use crate::pop_out::{Look, Window};
use crate::widgets::{cell, confirm, found, grouped, hint, nothing_matches, search, HEADING, MUTED, OK, WARN};
use crate::App;
use eframe::egui::{self, Color32, RichText, Sense, Ui};
use ffx2se_core::auto_build::{self, Added, Goal};
use ffx2se_core::fields::CHARACTERS;
use ffx2se_core::names::{ACCESSORIES, DRESSPHERES, GARMENT_GRIDS, ITEMS};
use ffx2se_core::raw;
use ffx2se_core::save::Save;
use ffx2se_core::stats;
use ffx2se_core::story::points::{self, Point};

const LOOK: Look =
    Look { id: "chapter_skip", title: "Chapter Skip - FFX-2 Save Editor", size: [860.0, 760.0], min: [700.0, 560.0] };

const COLUMNS: [(&str, f32); 7] =
    [("", 34.0), ("Chapter", 74.0), ("Place", 300.0), ("Story", 56.0), ("Time", 60.0), ("Gil", 76.0), ("Levels", 90.0)];

const SETS: &str =
    "Sets the story, the place, scenes, conversations and side quests to that point of one playthrough of the \
    developers, which sides with New Yevon in chapter 2. You get what the game remembers to have given you by then.";
const KEEPS: &str =
    "Keeps levels, abilities, gil, items, accessories, scores and play time. Going forward, what you did and \
    chose apart from that playthrough stays too. Going back undoes it, as it hasn't happened yet.";
const UNTESTED: &str =
    "No save moved like this has been loaded in the game yet. Use Save As with a free slot, so that your own \
    save stays as it is.";

#[derive(Default)]
pub struct State {
    pub open: bool,
    search: String,
    spoilers: bool,
    /// An index into `points::all`.
    picked: Option<usize>,
    /// The list has been scrolled to where the save is.
    scrolled: bool,
    /// The party is behind the picked point, by this much: what to do about it?
    asking: Option<Added>,
    /// What to say at the bottom of the window.
    done: Option<String>,
    /// Asking whether to go back to the picked point.
    going_back: bool,
}

impl State {
    /// Scroll the list to where the save is.
    pub fn scroll_to_save(&mut self) {
        self.scrolled = false;
    }

    /// Another save is open now.
    pub fn new_save(&mut self) {
        *self = State {
            open: self.open,
            search: std::mem::take(&mut self.search),
            spoilers: self.spoilers,
            ..State::default()
        };
    }
}

impl App {
    pub fn chapter_window(&mut self, ctx: &egui::Context) {
        let waiting = |app: &App| app.session.as_ref().map_or(0, |s| usize::from(at(&s.saved) != at(&s.file.save)));
        self.save_window(ctx, Window::Chapters, &LOOK, waiting, |app, ui| {
            let ui = &mut app.raw_bytes(ui, &raw::progress());
            let Some(s) = app.session.as_mut() else { return Ok(()) };
            show(ui, &mut app.chapters, &mut s.file.save)?;
            if let Some(done) = app.chapters.done.take() {
                app.status = done;
            }
            Ok(())
        });
    }
}

/// Where the save is, to tell whether it moved.
fn at(save: &Save) -> (Option<usize>, bool) {
    (here(save), points::is_before_first(save))
}

fn here(save: &Save) -> Option<usize> {
    points::closest(save)
}

fn chapter(p: &Point) -> String {
    if p.chapter == 0 {
        "Prologue".into()
    } else {
        format!("Chapter {}", p.chapter)
    }
}

fn place(p: &Point, spoilers: bool) -> &'static str {
    if p.spoiler && !spoilers {
        "(a spoiler)"
    } else {
        p.place()
    }
}

/// Move the save to a point. With `build`, the party gets what it lacks there.
fn skip(save: &mut Save, point: &Point, build: bool) -> Result<Added, String> {
    let mut new = save.clone();
    point.apply(&mut new)?;
    let added = if build { auto_build::apply(&mut new, point)? } else { Added::default() };
    *save = new;
    Ok(added)
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let (here, early) = at(save);
    ui.horizontal(|ui| match here.map(|i| &points::all()[i]) {
        Some(_) if early => {
            ui.label("This save is from before the first save sphere.");
        }
        Some(p) => {
            ui.label("This save is at:");
            ui.colored_label(OK, format!("{}, {}, {}", p.number, chapter(p), place(p, st.spoilers))).on_hover_text(
                "A guess from the save's story progress, room and flags: the closest point it has reached.",
            );
        }
        None => {
            ui.label("This save has finished the story.");
        }
    });
    ui.add_space(4.0);
    if let (Some(added), Some(i)) = (&st.asking, st.picked) {
        let point = &points::all()[i];
        let Some(answer) = ask(ui, point, added, st.spoilers) else { return Ok(()) };
        st.asking = None;
        let Some(build) = answer else { return Ok(()) };
        // Worked out again, as the save may have been edited since.
        let added = skip(save, point, build)?;
        st.moved(point, &added);
        return Ok(());
    }

    let mut result = Ok(());
    if st.going_back {
        let text = "Going back undoes what happened after that point of the story, and closes the chests of later \
                    chapters. The party, its items and its gil stay. Undo takes the whole skip back.";
        if let Some(yes) = confirm(ui.ctx(), text, "Go back") {
            st.going_back = false;
            if yes {
                result = st.skip_now(save);
            }
        }
    }
    egui::Panel::bottom("chapter_actions").show(ui, |ui| {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Moves the story and the place. The party, its items and its gil stay.");
            hint(ui, &format!("{SETS}\n\n{KEEPS}"));
        });
        ui.label(RichText::new(UNTESTED).color(MUTED));
        ui.add_space(4.0);
        let picked = st.picked.map(|i| &points::all()[i]);
        if let Some(p) = picked.or(here.map(|i| &points::all()[i])) {
            compare(ui, p, save);
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let text = picked
                .map_or("Pick a point above".into(), |p| format!("Skip to {}: {}", p.number, place(p, st.spoilers)));
            if ui.add_enabled(picked.is_some(), egui::Button::new(text)).clicked() {
                result = st.start(save, here);
            }
            let build = ui.add_enabled(here.is_some(), egui::Button::new("Auto-Build here"));
            let tip =
                "Doesn't move the save. Brings the party up to what the developers had at the point where the save is \
                now, and never takes anything away.";
            if let (true, Some(i)) = (build.on_hover_text(tip).clicked(), here) {
                match auto_build::apply(save, &points::all()[i]) {
                    Ok(added) if added.is_empty() => st.done = Some("Your party is already up to this point.".into()),
                    Ok(added) => st.done = Some(format!("Auto-Build added {}.", summary(&added))),
                    Err(e) => result = Err(e),
                }
            }
        });
    });
    egui::CentralPanel::default().show(ui, |ui| list(ui, st, here.filter(|_| !early)));
    result
}

impl State {
    /// Move, or ask first if the party would be behind.
    fn start(&mut self, save: &mut Save, here: Option<usize>) -> Result<(), String> {
        let Some(i) = self.picked else { return Ok(()) };
        let point = &points::all()[i];
        // Only a skip ahead leaves a gap in what the party could have earned.
        if here.is_some_and(|h| i > h) {
            let added = skip(&mut save.clone(), point, true)?;
            if !added.is_empty() {
                self.asking = Some(added);
                return Ok(());
            }
        }
        if here.is_none_or(|h| i < h) {
            self.going_back = true;
            return Ok(());
        }
        self.skip_now(save)
    }

    fn skip_now(&mut self, save: &mut Save) -> Result<(), String> {
        let Some(i) = self.picked else { return Ok(()) };
        let point = &points::all()[i];
        let added = skip(save, point, false)?;
        self.moved(point, &added);
        Ok(())
    }

    fn moved(&mut self, point: &Point, added: &Added) {
        self.picked = None;
        self.scrolled = false;
        let built = if added.is_empty() { String::new() } else { format!(" Auto-Build added {}.", summary(added)) };
        self.done = Some(format!("Moved to {}: {}.{built}", point.number, place(point, self.spoilers)));
    }
}

fn list(ui: &mut Ui, st: &mut State, here: Option<usize>) {
    search(ui, &mut st.search, "places and chapters");
    ui.horizontal(|ui| {
        ui.checkbox(&mut st.spoilers, "Show spoilers")
            .on_hover_text("Shows the names of places that give something away.");
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        for (title, width) in COLUMNS {
            cell(ui, width, RichText::new(title).small().color(MUTED));
        }
    });
    let q = st.search.clone();
    if !points::all().iter().any(|p| found(&q, &[place(p, st.spoilers), &chapter(p)])) {
        nothing_matches(ui, &mut st.search);
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        for (i, p) in points::all().iter().enumerate() {
            let name = place(p, st.spoilers);
            if !found(&q, &[name, &chapter(p)]) {
                continue;
            }
            let (picked, is_here) = (st.picked == Some(i), here == Some(i));
            let fill = match (picked, is_here) {
                (true, _) => ui.visuals().selection.bg_fill,
                (_, true) => OK.gamma_multiply(0.3),
                _ if i % 2 == 0 => ui.visuals().faint_bg_color,
                _ => Color32::TRANSPARENT,
            };
            let goal = auto_build::goal(p);
            let row = egui::Frame::new().fill(fill).inner_margin(egui::Margin::symmetric(0, 3)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let texts = [
                        p.number.to_string(),
                        chapter(p),
                        if is_here { format!("{name}  (you are here)") } else { name.into() },
                        p.progress.to_string(),
                        format!("{}:{:02}", goal.play_time / 60, goal.play_time % 60),
                        grouped(goal.gil),
                        levels(&goal),
                    ];
                    for ((_, width), text) in COLUMNS.into_iter().zip(texts) {
                        let text = RichText::new(text);
                        cell(ui, width, if picked || is_here { text.color(Color32::WHITE) } else { text });
                    }
                });
            });
            let r = ui.interact(row.response.rect, ui.scope_id().with(("point", i)), Sense::click());
            r.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, true, picked, format!("{} {name}", p.number))
            });
            if is_here && !st.scrolled {
                st.scrolled = true;
                r.scroll_to_me(Some(egui::Align::Center));
            }
            if r.clicked() {
                st.picked = Some(i);
                st.done = None;
            }
        }
    });
}

fn levels(goal: &Goal) -> String {
    goal.levels.map(|l| l.to_string()).join(" / ")
}

/// The developers' party next to the user's, so that a gap shows before skipping.
fn compare(ui: &mut Ui, p: &Point, save: &Save) {
    let goal = auto_build::goal(p);
    let mine: Vec<u32> = (0..3).map(|who| stats::level(save, who)).collect();
    ui.horizontal(|ui| {
        ui.label(format!("Levels at point {}:", p.number))
            .on_hover_text("What the developers had there. Yellow is more than you have.");
        for ((name, expected), mine) in CHARACTERS.iter().zip(goal.levels).zip(mine) {
            let text = RichText::new(format!("{name} {expected} (yours {mine})"));
            ui.label(if mine < expected.into() { text.color(WARN) } else { text });
        }
    });
}

/// The question in place of the list, for a party that is behind. None until it is answered, then whether to build, and None
/// for not skipping at all.
fn ask(ui: &mut Ui, point: &Point, added: &Added, spoilers: bool) -> Option<Option<bool>> {
    let title = format!("Skip to {}: {}", point.number, place(point, spoilers));
    ui.label(RichText::new(title).heading().color(HEADING));
    ui.add_space(4.0);
    ui.label("Your party has less than the developers had at this point. Auto-Build would add:");
    ui.add_space(6.0);
    let mut answer = None;
    egui::Panel::bottom("chapter_answers").show(ui, |ui| {
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Auto-Build only adds, up to what the developers had. What you have more of stays. Ability points go where \
                 guides advise: healing for Yuna, stealing and magic for Rikku, breaks and Dark Knight for Paine.",
            ),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (text, a, tip) in [
                ("Skip with Auto-Build", Some(true), "Moves the save and adds everything listed."),
                ("Skip and add nothing", Some(false), "Moves the save. The party stays as it is, to build yourself."),
                ("Cancel", None, "Changes nothing."),
            ] {
                if ui.button(text).on_hover_text(tip).clicked() {
                    answer = Some(a);
                }
            }
        });
    });
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        egui::Grid::new("added").num_columns(2).striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
            for (title, text) in lines(added) {
                ui.strong(title);
                ui.add(egui::Label::new(text).wrap());
                ui.end_row();
            }
        });
    });
    answer
}

/// Everything that was added, as titles with texts.
fn lines(added: &Added) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (who, name) in CHARACTERS.iter().enumerate() {
        let mut text = Vec::new();
        if let Some((from, to)) = added.levels[who] {
            text.push(format!("level {from} to {to}"));
        }
        if added.points[who] > 0 {
            let learned = &added.learned[who];
            let what = if learned.is_empty() { String::new() } else { format!(": {}", learned.join(", ")) };
            text.push(format!("{} AP{what}", added.points[who]));
        }
        let worn = added.accessories.iter().filter(|a| a.0 == who).map(|a| ACCESSORIES[a.1]).collect::<Vec<_>>();
        if !worn.is_empty() {
            text.push(format!("puts on {}", worn.join(" and ")));
        }
        if !text.is_empty() {
            out.push((name.to_string(), text.join("\n")));
        }
    }
    let mut add = |title: &str, texts: Vec<String>| {
        if !texts.is_empty() {
            out.push((title.into(), texts.join(", ")));
        }
    };
    add("Dresspheres", added.spheres.iter().map(|&s| DRESSPHERES[s].into()).collect());
    add("Garment grids", added.grids.iter().map(|&g| GARMENT_GRIDS[g].into()).collect());
    add("Gil", (added.gil > 0).then(|| grouped(added.gil)).into_iter().collect());
    add("Items", added.items.iter().map(|&(i, n)| format!("{n} {}", ITEMS[i])).collect());
    out
}

/// One line for what was added.
fn summary(added: &Added) -> String {
    let count = |n: usize, one: &str, many: &str| (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }));
    let levels = added.levels.iter().flatten().map(|l| usize::from(l.1 - l.0)).sum();
    let learned = added.learned.iter().map(Vec::len).sum();
    let parts = [
        count(levels, "level", "levels"),
        count(added.points.iter().sum::<u32>() as usize, "AP", "AP"),
        count(learned, "ability", "abilities"),
        count(added.accessories.len(), "accessory", "accessories"),
        count(added.spheres.len(), "dressphere", "dresspheres"),
        count(added.grids.len(), "garment grid", "garment grids"),
        (added.gil > 0).then(|| format!("{} gil", grouped(added.gil))),
        count(added.items.iter().map(|i| usize::from(i.1)).sum(), "item", "items"),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ffx2se_core::format::SaveFile;

    fn save() -> Save {
        SaveFile::parse(include_bytes!("../../ffx2se-core/tests/fixtures/pc_ffx2_001")).unwrap().save
    }

    #[test]
    fn a_skip_ahead_asks_first_and_auto_build_brings_the_party_up() {
        let mut save = save();
        points::all()[4].apply(&mut save).unwrap();
        for who in 0..3 {
            stats::set_level(&mut save, who, 5).unwrap();
        }
        let before = save.clone();
        let mut st = State { picked: Some(60), ..State::default() };
        st.start(&mut save, here(&before)).unwrap();
        assert!(save == before && st.asking.as_ref().is_some_and(|a| !a.is_empty()));
        assert!(!lines(st.asking.as_ref().unwrap()).is_empty());

        let point = &points::all()[60];
        let added = skip(&mut save, point, true).unwrap();
        assert_eq!(added.levels[0], Some((5, auto_build::goal(point).levels[0])));
        assert_eq!(here(&save), Some(60));

        // Back again only asks whether to, and keeps the levels.
        let mut st = State { picked: Some(4), ..State::default() };
        let now = here(&save);
        st.start(&mut save, now).unwrap();
        assert!(st.asking.is_none() && st.going_back && st.done.is_none());
        st.skip_now(&mut save).unwrap();
        assert!(st.done.is_some());
        assert_eq!((here(&save), stats::level(&save, 0)), (Some(4), u32::from(added.levels[0].unwrap().1)));
    }
}
