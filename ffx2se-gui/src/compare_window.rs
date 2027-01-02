//! The File Details window: the unsaved changes, and what differs between the open file and another save. Each line can be
//! copied from the other save, or taken back. The other one is only ever read.

use crate::misc_tab::clock;
use crate::pop_out::{self, Look, Window};
use crate::top_bar::place_name;
use crate::warnings::{self, Warning};
use crate::widgets::{card, chips, file_dialog, grouped, offset_tip, HEADING, MUTED, OK, RED, WARN};
use crate::{App, Session};
use eframe::egui::{self, Align, Layout, RichText, Ui};
use ffx2se_core::compare::{compare, Comparison, Group, Line, RawChange, Sign};
use ffx2se_core::copying::What;
use ffx2se_core::creatures;
use ffx2se_core::fields::{self, CHARACTERS};
use ffx2se_core::format::SaveFile;
use ffx2se_core::garment_grids;
use ffx2se_core::inventory;
use ffx2se_core::names::{self, DRESSPHERES, GARMENT_GRIDS};
use ffx2se_core::save::{CrcStatus, Save};
use ffx2se_core::stats;
use ffx2se_core::story;
use std::path::{Path, PathBuf};

/// A comparison with more lines than this starts out folded, so that it reads as an overview.
const MOST_UNFOLDED: usize = 60;
/// The height a list may take before it scrolls by itself. Then it only draws what is in view.
const LIST_HEIGHT: f32 = 280.0;

const LOOK: Look = Look { id: "details", title: "File Details", size: [860.0, 640.0], min: [560.0, 360.0] };

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Page {
    #[default]
    Summary,
    /// What differs from another save.
    AnotherSave,
    /// What differs from the file: the unsaved changes.
    File,
}

#[derive(Default)]
pub struct State {
    pub open: bool,
    page: Page,
    other: Option<(PathBuf, Save)>,
    /// Why the file last chosen couldn't be read.
    error: Option<String>,
    /// Compare in the direction opposite to play time.
    swapped: bool,
    made: Option<Made>,
}

/// A comparison, and the two saves it was made from.
struct Made {
    old: Save,
    new: Save,
    result: Result<Comparison, String>,
}

/// One of the two files, as the window names it.
struct Side<'a> {
    path: &'a Path,
    save: &'a Save,
    open: bool,
}

impl Side<'_> {
    fn seconds(&self) -> u32 {
        match fields::find("play_time_seconds").and_then(|f| f.read(self.save)) {
            Ok(fields::Value::Int(t)) => t,
            _ => 0,
        }
    }

    fn label(&self, ui: &mut Ui) {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        let name = if self.open { format!("{name} (open)") } else { name.into_owned() };
        ui.label(RichText::new(name).strong()).on_hover_text(self.path.display().to_string());
        ui.label(RichText::new(clock(self.seconds())).color(MUTED)).on_hover_text("Play time");
    }
}

impl App {
    pub fn compare_window(&mut self, ctx: &egui::Context) {
        if !self.compare.open || self.session.is_none() {
            // The other file is read again the next time.
            self.compare = State::default();
            return;
        }
        let warnings = self.warning_list();
        let waiting = |app: &App| {
            let s = app.session.as_ref().filter(|s| s.unsaved());
            s.map_or(0, |s| ffx2se_core::changes::between(&s.saved, &s.file.save).len())
        };
        self.save_window(ctx, Window::Details, &LOOK, waiting, |app, ui| {
            let Some(s) = app.session.as_mut() else { return Ok(()) };
            let st = &mut app.compare;
            ui.horizontal(|ui| {
                let pages = [
                    (Page::Summary, "Summary".into()),
                    (Page::AnotherSave, "Compare".into()),
                    (Page::File, "Unsaved changes".into()),
                ];
                chips(ui, &mut st.page, &pages);
            });
            ui.add_space(4.0);
            match st.page {
                Page::Summary => return summary(ui, s, &warnings),
                Page::AnotherSave => st.header(ui, s),
                Page::File => st.unsaved_header(ui, s),
            }
            let mut wanted = Vec::new();
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| st.list(ui, s, &mut wanted));
            let from = match st.page {
                Page::AnotherSave => st.other.as_ref().map(|(_, save)| save),
                _ => Some(&s.saved),
            };
            let Some(from) = from else { return Ok(()) };
            wanted.into_iter().try_for_each(|w| w.copy(from, &mut s.file.save))
        });
    }

    /// Open the window at the unsaved changes.
    pub fn show_unsaved(&mut self) {
        self.compare.open = true;
        self.compare.page = Page::File;
    }
}

impl State {
    fn choose(&mut self, path: &Path) {
        match SaveFile::open(path) {
            Ok(f) => {
                let other = Some((path.to_path_buf(), f.save));
                *self = State { open: true, page: Page::AnotherSave, other, ..Default::default() }
            }
            Err(e) => self.error = Some(format!("Could not open {}: {e}", path.display())),
        }
    }

    fn compare(&mut self, old: &Save, new: &Save) {
        if self.made.as_ref().is_none_or(|m| m.old != *old || m.new != *new) {
            self.made = Some(Made { old: old.clone(), new: new.clone(), result: compare(old, new) });
        }
    }

    fn unsaved_header(&mut self, ui: &mut Ui, s: &Session) {
        self.compare(&s.saved, &s.file.save);
        let text = if s.unsaved() {
            "What Save would write to the file. Point at a line to take it back."
        } else {
            "Everything is saved."
        };
        ui.label(RichText::new(text).color(MUTED));
        ui.separator();
    }

    /// Which files are compared, and the buttons.
    fn header(&mut self, ui: &mut Ui, s: &Session) {
        if let Some((path, save)) = &self.other {
            let (a, b) = (Side { path, save, open: false }, Side { path: &s.path, save: &s.saved, open: true });
            // From the earlier one to the later one, so that "+" is what was gained in between. If the times are the
            // same, the open one comes last.
            let (from, to) = if (a.seconds() <= b.seconds()) != self.swapped { (a, b) } else { (b, a) };
            if self.made.as_ref().is_none_or(|m| m.old != *from.save || m.new != *to.save) {
                let (old, new) = (from.save.clone(), to.save.clone());
                self.made = Some(Made { result: compare(&old, &new), old, new });
            }
            ui.horizontal_wrapped(|ui| {
                from.label(ui);
                ui.label(RichText::new("➡").color(MUTED));
                to.label(ui);
            });
            if matches!(save.crc_status(), CrcStatus::Mismatch { .. }) {
                ui.colored_label(WARN, "The checksum of the other file is wrong, so it may be damaged.");
            }
            if s.unsaved() {
                ui.label(RichText::new("This compares the files, so your unsaved changes aren't in it.").color(MUTED));
            }
            ui.horizontal_wrapped(|ui| {
                let how = "Point at a line to copy it into the open save. The story can't be copied: use";
                ui.label(RichText::new(how).color(MUTED));
                pop_out::link(ui, Window::Chapters);
            });
        } else {
            self.made = None;
            ui.label("See what differs between the open file and another save.");
            let how = "To find out what a value does: save in the game, do one thing, save in another slot, and \
                       compare the two.";
            ui.label(RichText::new(how).color(MUTED));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Choose a save…").on_hover_text("It is only read, never changed.").clicked() {
                let beside = self.other.as_ref().map_or(&s.path, |(p, _)| p);
                if let Some(p) = file_dialog("Compare with", beside.parent()).pick_file() {
                    self.choose(&p);
                }
            }
            if let Some(Made { result: Ok(c), .. }) = &self.made {
                self.swapped ^= ui.button("Swap").on_hover_text("Compare in the other direction").clicked();
                let copy = ui.add_enabled(!c.is_empty(), egui::Button::new("Copy list"));
                if copy.on_hover_text("Copy every difference as text").clicked() {
                    ui.ctx().copy_text(c.text());
                }
            }
        });
        if let Some(e) = &self.error {
            ui.colored_label(WARN, e);
        }
        ui.separator();
    }

    /// `wanted` gets what the user wants to copy, or to take back.
    fn list(&self, ui: &mut Ui, s: &Session, wanted: &mut Vec<What>) {
        let c = match self.made.as_ref().map(|m| &m.result) {
            None => return,
            Some(Err(e)) => {
                ui.colored_label(WARN, e);
                return;
            }
            Some(Ok(c)) => c,
        };
        if c.is_empty() {
            if self.page == Page::AnotherSave {
                ui.label("These two saves are the same.");
            }
            return;
        }
        let from = match self.page {
            Page::AnotherSave => self.other.as_ref().map_or(&s.saved, |(_, save)| save),
            _ => &s.saved,
        };
        let lines: usize = c.known.iter().map(|g| g.lines.len()).sum();
        let unfolded = lines + c.unmapped.len() <= MOST_UNFOLDED;
        for g in &c.known {
            folding_list(ui, g.title, g.lines.len(), unfolded, |ui, i| {
                wanted.extend(line(ui, &g.lines[i], self.page, |w| w.same(from, &s.file.save)));
            });
            self.copy_all(ui, g, unfolded, wanted);
        }
        if c.unmapped.is_empty() {
            return;
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Unmapped values").color(HEADING));
            ui.label(RichText::new("what the editor has no field for").color(MUTED));
        });
        let (named, unknown): (Vec<_>, Vec<_>) = c.unmapped.iter().partition(|r| !r.name.is_empty());
        for (title, rows) in [("Someone has an idea", named), ("Nobody knows", unknown)] {
            if !rows.is_empty() {
                folding_list(ui, title, rows.len(), unfolded, |ui, i| self.raw_line(ui, rows[i]));
            }
        }
    }

    /// Under the lines of a group: a button for all of them.
    fn copy_all(&self, ui: &mut Ui, g: &Group, unfolded: bool, wanted: &mut Vec<What>) {
        let mut all: Vec<_> = g.lines.iter().filter_map(|l| l.what).collect();
        all.dedup();
        let one_line = matches!(all.as_slice(), [w] if !matches!(w, What::Girl(_)));
        if all.is_empty() || one_line || !is_unfolded(ui, g.title, unfolded) {
            return;
        }
        let text = match (self.page, all.as_slice()) {
            (Page::AnotherSave, [What::Girl(_)]) => format!("Copy all of {}", g.title),
            (Page::AnotherSave, _) => format!("Copy these {}", all.len()),
            _ => "Take these back".into(),
        };
        ui.horizontal(|ui| {
            ui.add_space(18.0);
            if ui.small_button(text).clicked() {
                wanted.extend(all);
            }
        });
    }

    fn raw_line(&self, ui: &mut Ui, r: &RawChange) {
        ui.label(RichText::new(r.address()).monospace());
        ui.label(RichText::new(format!("{} ➡ {}", r.old, r.new)).monospace());
        // One bit alone is most likely a switch.
        let about = match (r.name.is_empty(), r.bits.count_ones() == 1) {
            (true, false) => String::new(),
            (true, true) => r.switches(),
            (false, false) => r.name.clone(),
            (false, true) => format!("{} · {}", r.name, r.switches()),
        };
        let about = ui.add(egui::Label::new(RichText::new(about).color(MUTED)).truncate());
        // The label ends with its text, but the whole line has the hover text.
        let row = ui.interact(ui.max_rect().union(about.rect), ui.scope_id().with("row"), egui::Sense::hover());
        row.on_hover_ui(|ui| self.raw_tip(ui, r));
    }

    fn raw_tip(&self, ui: &mut Ui, r: &RawChange) {
        ui.label(RichText::new(if r.name.is_empty() { "Unknown value" } else { &r.name }).strong());
        ui.label(offset_tip(r.offset, r.size));
        ui.label(format!("{} ➡ {}", r.number(r.old), r.number(r.new)));
        ui.label(r.switches());
        // A larger number shows as several bytes, so read it in the other ways too.
        let Some(m) = self.made.as_ref().filter(|_| r.name.is_empty()) else { return };
        for size in [2, 4] {
            let at = r.offset - r.offset % size;
            if let (Ok(a), Ok(b)) = (m.old.uint(at, size), m.new.uint(at, size)) {
                ui.label(RichText::new(format!("as {size} bytes at 0x{at:05X}: {a} ➡ {b}")).color(MUTED));
                if size == 4 {
                    let (a, b) = (f32::from_bits(a), f32::from_bits(b));
                    ui.label(RichText::new(format!("as a decimal number there: {a:?} ➡ {b:?}")).color(MUTED));
                }
            }
        }
    }
}

/// Draw a line. Returns what to copy if its button is clicked. The parts of one girl only go together, so those have no
/// button of their own.
fn line(ui: &mut Ui, l: &Line, page: Page, same: impl FnOnce(What) -> bool) -> Option<What> {
    let color = match l.sign {
        Sign::Up => OK,
        Sign::Down => RED,
        Sign::Other => MUTED,
    };
    let row = ui.max_rect();
    let text = RichText::new(format!("{} {}", l.sign.mark(), l.text)).color(color);
    let what = l.what.filter(|w| !matches!(w, What::Girl(_)));
    let mut clicked = false;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if let Some(what) = what {
            if page == Page::AnotherSave && same(what) {
                ui.label(RichText::new("✔").color(OK)).on_hover_text("The open save has this already.");
            } else if ui.rect_contains_pointer(row) {
                clicked = ui.small_button(if page == Page::File { "Take back" } else { "Copy" }).clicked();
            }
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(text).truncate()));
    });
    what.filter(|_| clicked)
}

/// Whether the user sees the lines of a group. This goes by the name that `folding_list` gives it.
fn is_unfolded(ui: &Ui, title: &str, unfolded: bool) -> bool {
    let id = ui.make_persistent_id((title, unfolded));
    egui::collapsing_header::CollapsingState::load(ui.ctx(), id).map_or(unfolded, |s| s.is_open())
}

fn folding_list(ui: &mut Ui, title: &str, count: usize, unfolded: bool, mut row: impl FnMut(&mut Ui, usize)) {
    let heading = RichText::new(format!("{title} ({count})")).strong();
    egui::CollapsingHeader::new(heading).id_salt((title, unfolded)).default_open(unfolded).show(ui, |ui| {
        let height =
            ui.text_style_height(&egui::TextStyle::Body).max(ui.text_style_height(&egui::TextStyle::Monospace));
        let scroll =
            egui::ScrollArea::vertical().id_salt(title).max_height(LIST_HEIGHT).min_scrolled_height(LIST_HEIGHT);
        scroll.auto_shrink([false, true]).show_rows(ui, height, count, |ui, rows| {
            for i in rows {
                let size = egui::vec2(ui.available_width(), height);
                ui.push_id(i, |ui| {
                    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_size(size);
                        row(ui, i);
                    })
                });
            }
        });
    });
}

/// What is in the save, at a glance.
fn summary(ui: &mut Ui, s: &Session, warnings: &[Warning]) -> Result<(), String> {
    let save = &s.file.save;
    let int = |name: &str| -> Result<u32, String> {
        match fields::find(name)?.read(save)? {
            fields::Value::Int(v) => Ok(v),
            fields::Value::Float(_) => Err(format!("{name} is no whole number")),
        }
    };
    let party: Vec<_> = CHARACTERS
        .iter()
        .enumerate()
        .map(|(who, name)| {
            let wears = garment_grids::worn(save, who).and_then(|s| names::worn_dressphere(0x5000 + s as u32));
            format!("{name}, level {}, {}", stats::level(save, who), wears.unwrap_or("unknown dressphere"))
        })
        .collect();
    let spheres: Vec<usize> = (1..DRESSPHERES.len()).filter(|&i| names::party_number(i) == i).collect();
    let has_sphere = spheres.iter().filter(|&&i| inventory::dressphere(save, i).is_ok_and(|n| n > 0)).count();
    let has_grid = (0..GARMENT_GRIDS.len()).filter(|&i| inventory::garment_grid(save, i) == Ok(true)).count();
    let chapter = match int("chapter")? {
        0 => "Prologue".to_string(),
        n => format!("Chapter {n}"),
    };
    let creatures = (0..creatures::SLOTS).filter(|&i| creatures::taken(save, i)).count();
    let rows = [
        ("Story", format!("{chapter}, {}% completion", story::percent(save)?)),
        ("Saved at", place_name(int("save_place")?).to_string()),
        ("Play time", clock(int("play_time_seconds")?)),
        ("Gil", grouped(int("gil")?)),
        ("Party", party.join("\n")),
        ("Dresspheres", format!("{has_sphere} of {}", spheres.len())),
        ("Garment grids", format!("{has_grid} of {}", GARMENT_GRIDS.len())),
        ("Creatures", format!("{creatures} of {}", creatures::SLOTS)),
        ("Platform", s.file.platform().name().to_string()),
    ];
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card(ui, "This save", "", |ui| {
            egui::Grid::new("summary").num_columns(2).spacing([24.0, 8.0]).show(ui, |ui| {
                for (name, text) in rows {
                    ui.label(RichText::new(name).color(MUTED));
                    ui.label(text);
                    ui.end_row();
                }
            });
        });
        ui.add_space(10.0);
        card(ui, "Warnings", &format!("{}", warnings.len()), |ui| {
            if warnings.is_empty() {
                ui.label("Nothing looks odd in this save.");
                return;
            }
            for w in warnings {
                ui.label(RichText::new(&w.text).color(warnings::color(w.level))).on_hover_text(&w.tip);
            }
            ui.label(RichText::new("The ⚠ button in the main window has a Fix for each.").color(MUTED));
        });
    });
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn choose(st: &mut State, path: &Path) {
        st.open = true;
        st.choose(path);
    }

    pub fn result(st: &State) -> Option<&Comparison> {
        st.made.as_ref()?.result.as_ref().ok()
    }

    pub fn swap(st: &mut State) {
        st.swapped ^= true;
    }

    pub fn error(st: &State) -> Option<&str> {
        st.error.as_deref()
    }
}
