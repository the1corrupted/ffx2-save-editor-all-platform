// Release builds on Windows are GUI programs: no console window opens behind the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! FFX-2 Save Editor desktop app. All save logic lives in `ffx2se-core`; this crate only draws.
//!
//!     cargo run --release -p ffx2se-gui -- [save-file]
//!
//! This file has the app's state and what happens in each frame (`App::frame`).

mod about;
mod blitzball_window;
mod chains_view;
mod chapter_window;
mod characters;
mod compare_window;
mod creatures_window;
mod dresspheres;
mod files;
mod grid_window;
mod help;
mod history;
mod items;
mod misc_tab;
mod palette;
mod pop_out;
mod raw_bytes;
mod records_view;
mod side_views;
mod startup;
mod status_bar;
mod story_tab;
mod top_bar;
mod unmapped_window;
mod warnings;
mod widgets;

use eframe::egui;
use ffx2se_core::format::{Platform, SaveFile};
use ffx2se_core::raw;
use ffx2se_core::save::Save;
use history::History;
use pop_out::Window;
use std::path::{Path, PathBuf};

#[derive(PartialEq, Clone, Copy, Debug)]
enum Tab {
    Characters,
    Items,
    Dresspheres,
    Story,
    Misc,
}

impl Tab {
    const ALL: [Tab; 5] = [Tab::Characters, Tab::Items, Tab::Dresspheres, Tab::Story, Tab::Misc];

    fn name(self) -> &'static str {
        match self {
            Tab::Characters => "Characters",
            Tab::Items => "Items",
            Tab::Dresspheres => "Dresspheres",
            Tab::Story => "Story",
            Tab::Misc => "Misc",
        }
    }
}

/// The open save file.
struct Session {
    path: PathBuf,
    /// The path is the game's own autosave.
    is_autosave: bool,
    file: SaveFile,
    /// The save as it is on disk.
    saved: Save,
}

impl Session {
    fn unsaved(&self) -> bool {
        self.file.save != self.saved
    }
}

/// Something that would lose unsaved edits.
#[derive(Clone, PartialEq, Debug)]
enum Leave {
    Open(PathBuf),
    /// A new game.
    New,
    /// A New Game+ from this save, as it is in the file.
    Plus(PathBuf),
    Close,
}

/// Something that writes the open save.
#[derive(Clone, PartialEq, Debug)]
enum Write {
    Save,
    SaveAs,
    Export(Platform),
    /// Save, then go on with this.
    Then(Leave),
}

/// What waits for an answer.
#[derive(Clone, PartialEq, Debug)]
enum Ask {
    /// This would lose unsaved edits.
    Leave(Leave),
    /// This would write a save with yellow warnings.
    Write(Write),
    /// This would replace a file that another program has changed since.
    Changed(Write),
    /// The open file is the game's autosave.
    Autosave,
    /// This would write into the game's autosave, to save there or to export.
    OntoAutosave(PathBuf, Option<Platform>),
    /// Make a New Game+ from this save? It says what goes.
    Plus(PathBuf),
    /// There is no number left for a new save.
    Full,
}

/// Everything the app keeps between frames.
#[derive(Default)]
struct App {
    session: Option<Session>,
    /// The game's saves folders that were found when the app started, the one with the latest save first. The first screen has a
    /// shortcut to that one.
    saves_folders: Vec<PathBuf>,
    tab: Option<Tab>,
    status: String,
    ask: Option<Ask>,
    checked: warnings::Checked,
    /// The yellow warnings the user chose to save with. Only others ask again.
    accepted: Vec<String>,
    /// The user chose to close anyway, so let the next close through.
    allow_close: bool,
    show_about: bool,
    help: help::State,
    history: History,
    /// The unsaved changes in words, and the save they belong to.
    changes: Option<(Save, Vec<String>)>,
    compare: compare_window::State,
    unmapped: unmapped_window::State,
    blitzball: blitzball_window::State,
    creatures: creatures_window::State,
    grids: grid_window::State,
    chapters: chapter_window::State,
    /// The window where the last change was made that isn't a step to undo yet.
    edited_in: Window,
    /// A mouse button is down in one of the other windows.
    busy: bool,
    character: usize,
    dresspheres: dresspheres::State,
    items: items::State,
    misc: misc_tab::State,
    story: story_tab::State,
}

impl App {
    fn new(cc: &eframe::CreationContext, arg: Option<String>) -> Self {
        startup::style(&cc.egui_ctx);
        let mut a = App { saves_folders: ffx2se_core::saves_folder::all(), ..Default::default() };
        if let Some(p) = arg {
            a.open(Path::new(&p));
        }
        a
    }

    fn tab(&self) -> Tab {
        self.tab.unwrap_or(Tab::Characters)
    }

    fn unsaved(&self) -> bool {
        self.session.as_ref().is_some_and(Session::unsaved)
    }

    /// One frame of the whole app. Apart from `eframe::App::ui` so that the tests can run it without a window.
    fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf())) {
            self.request_open(p);
        }
        self.shortcuts(ctx);
        self.hold_close(ctx);

        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status").exact_size(26.0).show(ui, |ui| self.status_bar(ui));
        egui::CentralPanel::default().show(ui, |ui| self.tab_contents(ui));

        self.busy = false;
        self.grid_window(ctx);
        self.chapter_window(ctx);
        self.compare_window(ctx);
        self.unmapped_window(ctx);
        self.blitzball_window(ctx);
        self.creatures_window(ctx);
        self.about_window(ctx);
        self.help_window(ctx);
        self.open_windows(ctx);
        self.questions(ctx);
        self.record(ctx);
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let pressed = |m, k| ctx.input_mut(|i| i.consume_key(m, k));
        if pressed(Modifiers::COMMAND, Key::S) {
            self.save();
        }
        // While text is typed, these belong to the text field.
        if !ctx.egui_wants_keyboard_input() {
            if pressed(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || pressed(Modifiers::COMMAND, Key::Y) {
                self.redo();
            } else if pressed(Modifiers::COMMAND, Key::Z) {
                self.undo();
            }
        }
    }

    /// What is under the top bar: the open tab, or the first screen while no save is open.
    fn tab_contents(&mut self, ui: &mut egui::Ui) {
        let tab = self.tab();
        let ui = &mut self.raw_bytes(ui, &self.raw_parts());
        let Some(s) = self.session.as_mut() else {
            self.first_screen(ui);
            return;
        };
        let save = &mut s.file.save;
        let result = match tab {
            Tab::Characters => characters::show(ui, &mut self.character, save),
            Tab::Items => items::show(ui, &mut self.items, save),
            Tab::Dresspheres => dresspheres::show(ui, &mut self.dresspheres, save),
            Tab::Story => story_tab::show(ui, &mut self.story, save),
            Tab::Misc => misc_tab::show(ui, &mut self.misc, save),
        };
        if let Err(e) = result {
            self.status = format!("That didn't work: {e}");
        }
    }
}

impl App {
    /// The parts of the save that the open tab shows.
    fn raw_parts(&self) -> Vec<std::ops::Range<usize>> {
        match self.tab() {
            Tab::Characters => raw::character(self.character),
            Tab::Items => self.items.raw(),
            Tab::Dresspheres => raw::dresspheres(),
            Tab::Story => self.story.raw(),
            Tab::Misc => self.misc.raw(),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }
}

fn main() {
    startup::run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use ffx2se_core::fields::{find, Value};

    const PC: &[u8] = include_bytes!("../../ffx2se-core/tests/fixtures/pc_ffx2_001");
    const SWITCH: &[u8] = include_bytes!("../../ffx2se-core/tests/fixtures/switch_ffx2_main_001");

    /// A folder with one save in it, deleted when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, raw: &[u8]) -> Folder {
            let dir = std::env::temp_dir().join(format!("ffx2se-gui-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("save"), raw).unwrap();
            Folder(dir)
        }

        fn save(&self) -> PathBuf {
            self.0.join("save")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Run one frame and return what it drew.
    fn frame(app: &mut App, ctx: &egui::Context, input: egui::RawInput) -> Vec<egui::epaint::ClippedShape> {
        let mut output = ctx.run_ui(input, |ui| app.frame(ui));
        // Nothing here uploads textures, and egui insists that someone deals with them.
        output.textures_delta.clear();
        std::mem::take(&mut output.shapes)
    }

    fn draw(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let size = egui::vec2(1280.0, 800.0);
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
        frame(app, ctx, egui::RawInput { screen_rect, events, ..Default::default() });
    }

    fn set_gil(app: &mut App, gil: u32) {
        let save = &mut app.session.as_mut().unwrap().file.save;
        find("gil").unwrap().write(save, Value::Int(gil)).unwrap();
    }

    fn gil(app: &App) -> u32 {
        app.session.as_ref().unwrap().file.save.uint(0x7818, 4).unwrap()
    }

    #[test]
    fn drawing_and_pointing_never_change_the_save() {
        for raw in [PC, SWITCH] {
            let folder = Folder::new(&format!("draw-{}", raw.len()), raw);
            let mut app = App::default();
            app.open(&folder.save());
            let ctx = egui::Context::default();
            startup::style(&ctx);
            for tab in Tab::ALL {
                app.tab = Some(tab);
                for character in 0..3 {
                    app.character = character;
                    for y in (0..800).step_by(40) {
                        draw(&mut app, &ctx, vec![egui::Event::PointerMoved(egui::pos2(300.0, y as f32))]);
                    }
                }
                assert!(!app.unsaved(), "{tab:?}");
                assert_eq!(app.status, "", "{tab:?}");
            }
            assert!(std::fs::read(folder.save()).unwrap() == raw);
        }
    }

    /// Click and drag everywhere on every tab. Whatever that edits, only Save may write to the disk.
    #[test]
    fn clicking_everywhere_never_writes_a_file() {
        let folder = Folder::new("click", PC);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        for tab in Tab::ALL {
            app.tab = Some(tab);
            // Below the top bar, whose buttons open system dialogs and save.
            for y in (125..770).step_by(23) {
                for x in (15..1270).step_by(61) {
                    let pos = egui::pos2(x as f32, y as f32);
                    let click = |pressed| egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    };
                    draw(&mut app, &ctx, vec![egui::Event::PointerMoved(pos), click(true)]);
                    // Moving while the button is down changes a number.
                    draw(&mut app, &ctx, vec![egui::Event::PointerMoved(pos + egui::vec2(9.0, 0.0))]);
                    draw(&mut app, &ctx, vec![click(false)]);
                }
            }
            assert!(app.unsaved(), "{tab:?} has something to click");
        }
        assert_eq!(app.status, "");
        assert!(std::fs::read(folder.save()).unwrap() == PC);
        assert_eq!(std::fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    /// Click all over what a window shows, without the window around it.
    fn click_all_over(save: &mut Save, mut show: impl FnMut(&mut egui::Ui, &mut Save)) {
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let mut run = |events| {
            let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 740.0)));
            let input = egui::RawInput { screen_rect, events, ..Default::default() };
            let frame = |ui: &mut egui::Ui| egui::CentralPanel::default().show(ui, |ui| show(ui, save)).inner;
            ctx.run_ui(input, frame).textures_delta.clear();
        };
        // Twice, as what is picked at the bottom changes what there is at the top.
        for y in (5..735).step_by(17).chain((5..735).step_by(17)) {
            for x in (12..1095).step_by(67) {
                let pos = egui::pos2(x as f32, y as f32);
                run(vec![egui::Event::PointerMoved(pos)]);
                for pressed in [true, false] {
                    let (button, modifiers) = (egui::PointerButton::Primary, Default::default());
                    run(vec![egui::Event::PointerButton { pos, button, pressed, modifiers }]);
                }
            }
        }
    }

    #[test]
    fn the_garment_grid_window_only_makes_saves_the_game_could_have() {
        use grid_window::Page;
        for page in [Page::Grids, Page::Abilities] {
            let mut old = SaveFile::parse(SWITCH).unwrap().save;
            for i in 0..64 {
                ffx2se_core::inventory::set_garment_grid(&mut old, i, true).unwrap();
            }
            let mut save = old.clone();
            let mut st = grid_window::State::default();
            st.page = page;
            click_all_over(&mut save, |ui, save| {
                // The clicks also hit the choice of the page.
                st.page = page;
                grid_window::show(ui, &mut st, save).unwrap_or_default();
            });
            assert!(
                grid_window::waiting(&old, &save) > 0,
                "{page:?} {}",
                ffx2se_core::changes::between(&old, &save).join("; ")
            );
            let risks = ffx2se_core::checks::list(&save).unwrap();
            let risks: Vec<_> = risks.iter().filter(|p| p.level == ffx2se_core::checks::Level::Risk).collect();
            assert!(risks.is_empty(), "{page:?}: {risks:?}");
        }
    }

    #[test]
    fn the_garment_grid_window_opens_beside_the_main_one() {
        let folder = Folder::new("grids", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Dresspheres);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Garment Grid…");
        assert!(app.grids.open);
        assert!(texts(&mut app, &ctx).contains("Nothing changed here"));
        assert!(!app.unsaved());
        app.session = None;
        draw(&mut app, &ctx, vec![]);
        assert!(!app.grids.open);
    }

    #[test]
    fn edits_can_be_undone_redone_and_saved() {
        let folder = Folder::new("undo", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        draw(&mut app, &ctx, vec![]);
        for g in [100, 200] {
            set_gil(&mut app, g);
            draw(&mut app, &ctx, vec![]);
        }
        app.undo();
        assert_eq!((gil(&app), app.status.as_str()), (100, "Undone: Gil: 100 to 200"));
        app.undo();
        assert!(gil(&app) == 1140 && !app.unsaved());
        app.redo();
        assert_eq!(gil(&app), 100);
        app.save();
        assert!(!app.unsaved());
        assert!(std::fs::read(folder.0.join("save.bak")).unwrap() == SWITCH);
        assert_eq!(SaveFile::open(&folder.save()).unwrap().save.uint(0x7818, 4), Ok(100));
        // Saving is no step, and undo still works after it.
        draw(&mut app, &ctx, vec![]);
        app.undo();
        assert!(gil(&app) == 1140 && app.unsaved());
        // Discard All is a step like any other.
        app.discard_all();
        draw(&mut app, &ctx, vec![]);
        assert_eq!(gil(&app), 100);
        app.undo();
        assert_eq!(gil(&app), 1140);
    }

    #[test]
    fn a_new_save_goes_beside_the_others_and_opens() {
        let folder = Folder::new("new", SWITCH);
        std::fs::write(folder.0.join("ffx2_001"), PC).unwrap();
        let mut app = App { saves_folders: vec![folder.0.clone()], ..App::default() };
        app.request_new(Leave::New);
        assert_eq!(app.session.as_ref().unwrap().path, folder.0.join("ffx2_002"), "{}", app.status);
        assert!(!app.unsaved() && app.risks().is_empty());
        // With edits, it asks first.
        app.session.as_mut().unwrap().file.save.set(0x7818, &[77]).unwrap();
        app.request_new(Leave::Plus(folder.0.join("ffx2_002")));
        assert_eq!(app.ask, Some(Ask::Leave(Leave::Plus(folder.0.join("ffx2_002")))));
        app.leave(&egui::Context::default(), &Leave::Plus(folder.0.join("ffx2_002")));
        assert_eq!(app.session.as_ref().unwrap().path, folder.0.join("ffx2_003"), "{}", app.status);
        assert_eq!(std::fs::read(folder.0.join("ffx2_001")).unwrap(), PC);
    }

    #[test]
    fn a_file_the_game_wrote_since_is_not_replaced_unasked() {
        let folder = Folder::new("changed", PC);
        let mut app = App::default();
        app.open(&folder.save());
        set_gil(&mut app, 5);
        std::fs::write(folder.save(), SWITCH).unwrap();
        app.save();
        assert_eq!(app.ask, Some(Ask::Changed(Write::Save)));
        assert!(std::fs::read(folder.save()).unwrap() == SWITCH && app.unsaved());
        // Its own last save is no such change, and neither is a file that is gone.
        app.ask = None;
        std::fs::write(folder.save(), PC).unwrap();
        app.save();
        set_gil(&mut app, 6);
        app.save();
        assert_eq!((app.ask.clone(), app.unsaved()), (None, false));
        std::fs::remove_file(folder.save()).unwrap();
        set_gil(&mut app, 7);
        app.save();
        assert!(app.ask.is_none() && folder.save().exists());
    }

    #[test]
    fn opening_another_save_asks_first() {
        let (a, b) = (Folder::new("ask-a", PC), Folder::new("ask-b", SWITCH));
        let mut app = App::default();
        app.request_open(a.save());
        set_gil(&mut app, 1);
        app.request_open(b.save());
        assert_eq!((app.ask.clone(), gil(&app)), (Some(Ask::Leave(Leave::Open(b.save()))), 1));
        app.open(&b.save());
        assert_eq!(gil(&app), 1140);
    }

    #[test]
    fn comparing_goes_from_the_earlier_save_to_the_later_one() {
        use compare_window::tests::{choose, error, result, swap};
        let (a, b) = (Folder::new("compare-a", PC), Folder::new("compare-b", SWITCH));
        let mut app = App::default();
        app.open(&a.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        choose(&mut app.compare, &b.save());
        let first = |app: &App| result(&app.compare).unwrap().known[0].lines[0].text.clone();
        for _ in 0..3 {
            draw(&mut app, &ctx, vec![egui::Event::PointerMoved(egui::pos2(400.0, 400.0))]);
        }
        assert_eq!(first(&app), "Gil: 1140 to 999999999", "the Switch save has less play time");
        swap(&mut app.compare);
        // What isn't saved doesn't count, and comparing changes nothing.
        set_gil(&mut app, 7);
        draw(&mut app, &ctx, vec![]);
        assert_eq!(first(&app), "Gil: 999999999 to 1140");
        assert_eq!(gil(&app), 7);
        std::fs::write(b.save(), b"no save").unwrap();
        choose(&mut app.compare, &b.save());
        assert!(error(&app.compare).is_some() && result(&app.compare).is_some());
        // A save compared with itself, then closing the window forgets it.
        choose(&mut app.compare, &a.save());
        draw(&mut app, &ctx, vec![]);
        assert!(result(&app.compare).unwrap().is_empty());
        app.compare.open = false;
        draw(&mut app, &ctx, vec![]);
        assert!(result(&app.compare).is_none());
        assert!(std::fs::read(a.save()).unwrap() == PC);
    }

    /// Click where the buttons of the first lines in the File Details window are.
    fn click_lines(app: &mut App, ctx: &egui::Context) {
        for y in (0..500).step_by(12) {
            for x in (700..1100).step_by(24) {
                let pos = egui::pos2(x as f32, y as f32);
                draw(app, ctx, vec![egui::Event::PointerMoved(pos)]);
                for pressed in [true, false] {
                    let (button, modifiers) = (egui::PointerButton::Primary, Default::default());
                    draw(app, ctx, vec![egui::Event::PointerButton { pos, button, pressed, modifiers }]);
                }
            }
        }
    }

    #[test]
    fn unsaved_changes_can_be_taken_back_one_by_one() {
        let folder = Folder::new("back", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        set_gil(&mut app, 77);
        app.show_unsaved();
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_lines(&mut app, &ctx);
        assert_eq!((gil(&app), app.unsaved()), (1140, false));
    }

    #[test]
    fn single_things_can_be_copied_from_another_save() {
        let (a, b) = (Folder::new("copy-a", SWITCH), Folder::new("copy-b", SWITCH));
        let mut app = App::default();
        app.open(&b.save());
        set_gil(&mut app, 77);
        app.save();
        app.open(&a.save());
        compare_window::tests::choose(&mut app.compare, &b.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let line = place_of(&mut app, &ctx, |t| t.contains("Gil: ")).unwrap();
        draw(&mut app, &ctx, vec![egui::Event::PointerMoved(line)]);
        click_text(&mut app, &ctx, "Copy");
        assert_eq!((gil(&app), app.unsaved()), (77, true));
        assert!(std::fs::read(a.save()).unwrap() == SWITCH);
    }

    #[test]
    fn the_party_only_gets_dresspheres_that_the_game_gives() {
        let mut save = SaveFile::parse(PC).unwrap().save;
        click_all_over(&mut save, dresspheres::tests::draw);
        assert!(ffx2se_core::inventory::dressphere(&save, 29).unwrap() > 0, "the button gives Festivalist");
        assert_eq!(ffx2se_core::inventory::wrong_dresspheres(&save), []);
    }

    #[test]
    fn clicking_around_in_blitzball_keeps_the_team_whole() {
        use ffx2se_core::blitzball;
        let mut save = SaveFile::parse(PC).unwrap().save;
        let old = save.clone();
        click_all_over(&mut save, blitzball_window::tests::draw());
        assert!(save == old, "nothing to edit before the game has set it up");
        blitzball_window::tests::start(&mut save);
        let old = save.clone();
        click_all_over(&mut save, blitzball_window::tests::draw());
        let team = blitzball::gullwings(&save);
        assert!((8..=12).contains(&team.len()) && blitzball::free_agents(&save).count() + team.len() == 99);
        let c = ffx2se_core::compare::compare(&old, &save).unwrap();
        assert!(c.known.iter().all(|g| g.title == "Blitzball") && !c.known.is_empty(), "{}", c.text());
    }

    #[test]
    fn the_whole_team_can_be_trained_at_once() {
        use ffx2se_core::blitzball::{attribute, gullwings, most, Attribute};
        let folder = Folder::new("train", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        blitzball_window::tests::start(&mut app.session.as_mut().unwrap().file.save);
        app.blitzball.open = true;
        // The Characters tab has a menu with the same name.
        app.tab = Some(Tab::Dresspheres);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Actions ⏷");
        click_text(&mut app, &ctx, "Max All");
        let save = &app.session.as_ref().unwrap().file.save;
        let team = gullwings(save).to_vec();
        for (id, a) in team.iter().flat_map(|&id| Attribute::ALL.map(|a| (id, a))) {
            assert!(attribute(save, id, a) >= most(save, id, a));
        }
    }

    #[test]
    fn clicking_around_in_creatures_only_changes_creatures() {
        use ffx2se_core::creatures;
        let mut save = SaveFile::parse(PC).unwrap().save;
        let slot = (0..creatures::SLOTS).find(|&i| !creatures::taken(&save, i)).unwrap();
        creatures::add(&mut save, 9, 10).unwrap();
        let old = save.clone();
        let mut states = vec![old.clone()];
        let mut draw = creatures_window::tests::draw(slot);
        click_all_over(&mut save, |ui, save| {
            draw(ui, save);
            if states.last() != Some(save) {
                states.push(save.clone());
            }
        });
        assert!(states.len() > 2, "{}", states.len());
        for save in states {
            assert!((0..creatures::SLOTS).filter(|&i| creatures::taken(&save, i)).all(|i| creatures::agrees(&save, i)));
            let c = ffx2se_core::compare::compare(&old, &save).unwrap();
            assert!(c.known.iter().all(|g| ["Names", "Creatures"].contains(&g.title)), "{}", c.text());
            assert!(c.unmapped.is_empty(), "{}", c.text());
        }
    }

    #[test]
    fn a_hidden_creature_joins_and_goes_again() {
        use ffx2se_core::creatures;
        let folder = Folder::new("kimahri", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.creatures.open = true;
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let old = app.session.as_ref().unwrap().file.save.clone();
        let save = |app: &App| app.session.as_ref().unwrap().file.save.clone();
        click_text(&mut app, &ctx, "Add a Creature…");
        assert!(!texts(&mut app, &ctx).contains("Kimahri"), "that he can join is a spoiler");
        click_text(&mut app, &ctx, "Show spoilers");
        creatures_window::tests::look_for(&mut app.creatures, "kimahri");
        click_text(&mut app, &ctx, "Kimahri  (S, from the story)");
        click_text(&mut app, &ctx, "Add");
        assert_eq!(creatures::name(&save(&app), 0), "Kimahri");
        assert!(creatures::knows(&save(&app), 0, creatures::abilities(&save(&app), 0)[0]));
        click_text(&mut app, &ctx, "Release…");
        assert!(texts(&mut app, &ctx).contains("can't be recruited again"));
        assert!(creatures::taken(&save(&app), 0), "it asks first");
        click_text(&mut app, &ctx, "Release");
        assert!(!creatures::taken(&save(&app), 0));
        app.undo();
        assert!(creatures::taken(&save(&app), 0), "one step to undo");
        app.discard(Window::Creatures);
        assert!(save(&app) == old, "{}", app.status);
    }

    #[test]
    fn unmapped_values_can_be_changed() {
        let mut save = SaveFile::parse(PC).unwrap().save;
        let old = save.clone();
        // Every click is repeated, so most of it is as before in the end.
        let mut states = vec![old.clone()];
        click_all_over(&mut save, |ui, save| {
            unmapped_window::tests::draw_group(ui, save);
            if states.last() != Some(save) {
                states.push(save.clone());
            }
        });
        assert!(states.len() > 20);
        for save in states {
            let changed = ffx2se_core::compare::compare(&old, &save).unwrap();
            assert!(changed.known.is_empty(), "{}", changed.text());
        }
    }

    #[test]
    fn a_wrong_checksum_is_the_only_warning() {
        let folder = Folder::new("crc", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        assert!(app.warning_list().is_empty());
        set_gil(&mut app, 5);
        assert!(app.warning_list().is_empty(), "an edit is no damage");
        let mut raw = SWITCH.to_vec();
        raw[0x500] ^= 1;
        std::fs::write(folder.save(), raw).unwrap();
        app.open(&folder.save());
        assert_eq!(app.warning_list().len(), 1);
        // Saving puts it right, so there is nothing to ask.
        app.save();
        assert!(app.ask.is_none() && app.warning_list().is_empty());
    }

    fn set(app: &mut App, name: &str, value: u32) {
        find(name).unwrap().write(&mut app.session.as_mut().unwrap().file.save, Value::Int(value)).unwrap();
    }

    #[test]
    fn every_warning_can_be_fixed_and_the_fix_undone() {
        let folder = Folder::new("fix", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        draw(&mut app, &ctx, vec![]);
        for (name, value) in [("room", 9999), ("yuna_hp", 9999), ("yuna_strength", 200), ("chapter", 5)] {
            set(&mut app, name, value);
        }
        draw(&mut app, &ctx, vec![]);
        let list = app.warning_list();
        assert_eq!(list.len(), 4, "{list:#?}");
        assert!(list.is_sorted_by_key(|w| w.level), "yellow first");
        let edited = app.session.as_ref().unwrap().file.save.clone();
        for w in &list {
            let (repair, does) = w.fix.as_ref().unwrap();
            app.fix(repair, does);
            assert!(app.status.starts_with("Fixed: "), "{}", app.status);
            draw(&mut app, &ctx, vec![]);
        }
        assert!(app.warning_list().is_empty());
        for _ in &list {
            app.undo();
        }
        assert!(app.session.as_ref().unwrap().file.save == edited);
        assert_eq!(app.warning_list(), list);
    }

    #[test]
    fn a_risky_save_asks_once_before_it_is_written() {
        let folder = Folder::new("risk", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        // Grey warnings don't ask.
        set(&mut app, "yuna_strength", 200);
        app.save();
        assert!(app.ask.is_none() && !app.unsaved());
        let written = std::fs::read(folder.save()).unwrap();
        set(&mut app, "chapter", 5);
        app.save();
        assert_eq!(app.ask, Some(Ask::Write(Write::Save)));
        assert!(app.unsaved() && std::fs::read(folder.save()).unwrap() == written);
        app.accept_risks();
        app.ask = None;
        app.save();
        assert!(app.ask.is_none() && !app.unsaved());
        // The same risk doesn't ask again, but another one does, and also before the save is exported.
        set_gil(&mut app, 5);
        app.save();
        assert!(app.ask.is_none() && !app.unsaved());
        set(&mut app, "faction", 9);
        app.export(Platform::Pc);
        assert_eq!(app.ask, Some(Ask::Write(Write::Export(Platform::Pc))));
        app.open(&folder.save());
        assert!(app.accepted.is_empty());
    }

    /// Click a button by the place of its text. The texts have to be drawn first.
    fn click_text(app: &mut App, ctx: &egui::Context, text: &str) {
        let pos = place_of(app, ctx, |t| t == text).unwrap_or_else(|| panic!("no {text}"));
        click_at(app, ctx, pos);
    }

    fn click_at(app: &mut App, ctx: &egui::Context, pos: egui::Pos2) {
        for pressed in [true, false] {
            let modifiers = Default::default();
            let click = egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers };
            draw(app, ctx, vec![egui::Event::PointerMoved(pos), click]);
        }
    }

    /// Where a text is on the screen.
    fn place_of(app: &mut App, ctx: &egui::Context, is: impl Fn(&str) -> bool) -> Option<egui::Pos2> {
        places_of(app, ctx, is).first().copied()
    }

    fn places_of(app: &mut App, ctx: &egui::Context, is: impl Fn(&str) -> bool) -> Vec<egui::Pos2> {
        let size = egui::vec2(1280.0, 800.0);
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame(app, ctx, egui::RawInput { screen_rect, ..Default::default() });
        }
        fn find_text(shape: &egui::Shape, is: &dyn Fn(&str) -> bool, found: &mut Vec<egui::Pos2>) {
            match shape {
                egui::Shape::Text(t) if is(t.galley.text()) => found.push(t.visual_bounding_rect().center()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| find_text(s, is, found)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        shapes.iter().for_each(|s| find_text(&s.shape, &is, &mut found));
        found
    }

    /// Every text on the screen.
    fn texts(app: &mut App, ctx: &egui::Context) -> String {
        fn add(shape: &egui::Shape, out: &mut String) {
            match shape {
                egui::Shape::Text(t) => *out += &format!("{}\n", t.galley.text()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| add(s, out)),
                _ => {}
            }
        }
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 3000.0)));
        let mut out = String::new();
        for _ in 0..2 {
            out.clear();
            let input = egui::RawInput { screen_rect, ..Default::default() };
            frame(app, ctx, input).iter().for_each(|s| add(&s.shape, &mut out));
        }
        out
    }

    #[test]
    fn story_paths_hide_spoilers_until_asked() {
        let folder = Folder::new("paths", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Story);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Story Paths");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("The deciding step") && shown.contains("Also decides Guadosalam"), "{shown}");
        assert!(!shown.contains("Garik") && !shown.contains("Chocobo Ranch"), "{shown}");
        click_text(&mut app, &ctx, "Side Content");
        let shown = texts(&mut app, &ctx);
        assert!(
            shown.contains("Chocobo Ranch") && !shown.contains("Clasko") && !shown.contains("Gagazet\n"),
            "{shown}"
        );
        click_text(&mut app, &ctx, "Show spoilers");
        assert!(texts(&mut app, &ctx).contains("Clasko"));
        click_text(&mut app, &ctx, "Story Paths");
        assert!(texts(&mut app, &ctx).contains("Garik"));
        assert!(!app.unsaved());
        click_text(&mut app, &ctx, "Save all of Tobli's cargo");
        draw(&mut app, &ctx, vec![]);
        assert!(app.unsaved());
        assert_eq!(app.status, "");
        app.undo();
        assert!(!app.unsaved());
    }

    #[test]
    fn goals_monsters_and_people_can_be_seen_and_changed() {
        let folder = Folder::new("goals", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Story);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Goals");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("Monkeys Caught") && !shown.contains("Chaos Maelstrom"), "{shown}");
        click_text(&mut app, &ctx, "Chests");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("Besaid, Chest 1") && !shown.contains("Hi-Potion"), "{shown}");
        assert!(!shown.contains("missed"), "{shown}");
        click_text(&mut app, &ctx, "People");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("Person 1") && shown.contains("Brother") && !shown.contains("Trema"), "{shown}");
        assert!(!app.unsaved());
        click_text(&mut app, &ctx, "Person 1");
        assert!(app.unsaved() && texts(&mut app, &ctx).contains("Auron"));
        click_text(&mut app, &ctx, "Monsters");
        assert!(texts(&mut app, &ctx).contains("Monster 50"));
        click_text(&mut app, &ctx, "Actions ⏷");
        click_text(&mut app, &ctx, "Mark All as Defeated in Oversoul");
        assert!(texts(&mut app, &ctx).contains("131 met, 131 defeated, 131 in Oversoul, of 131"));
        click_text(&mut app, &ctx, "Goals");
        click_text(&mut app, &ctx, "Show spoilers");
        assert!(texts(&mut app, &ctx).contains("131: The End garment grid, reached"));
        click_text(&mut app, &ctx, "Fiend Tales");
        assert!(texts(&mut app, &ctx).contains("0 of 184 complete"));
        click_text(&mut app, &ctx, "Mark All as Complete");
        assert!(texts(&mut app, &ctx).contains("184 of 184 complete"));
        assert_eq!(app.status, "");
        app.undo();
        app.undo();
        app.undo();
        assert!(!app.unsaved());
    }

    /// Each value can be edited in one place only.
    #[test]
    fn nothing_is_edited_in_two_places() {
        let folder = Folder::new("once", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let mut pages: Vec<(Tab, Option<&str>)> = vec![(Tab::Misc, None)];
        pages.extend(["Minigames", "Settings", "Advanced"].map(|p| (Tab::Misc, Some(p))));
        pages.extend(["Story Paths", "Side Content", "Goals"].map(|p| (Tab::Story, Some(p))));
        let mut all = String::new();
        for (tab, page) in pages {
            app.tab = Some(tab);
            if let Some(page) = page {
                click_text(&mut app, &ctx, page);
            }
            all += &format!("\n{}", texts(&mut app, &ctx));
        }
        let goals = ffx2se_core::story::goals::GOALS.iter().map(|g| g.name);
        for name in goals.chain(["Faction", "ATB Mode", "ATB Speed", "Gunner Points", "Failed Digs", "Digger Rank"]) {
            assert_eq!(all.matches(&format!("\n{name}\n")).count(), 1, "{name}");
        }
        assert!(!app.unsaved());
    }

    #[test]
    fn coins_can_be_given() {
        let folder = Folder::new("coins", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Items);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Sphere Break Coins");
        assert!(texts(&mut app, &ctx).contains("0 of 64") && !app.unsaved());
        click_text(&mut app, &ctx, "Max All");
        assert!(texts(&mut app, &ctx).contains("64 of 64"));
        click_text(&mut app, &ctx, "Trap Pods");
        click_text(&mut app, &ctx, "Add a Pod");
        assert!(texts(&mut app, &ctx).contains("1 of 8"));
        app.undo();
        app.undo();
        assert!(!app.unsaved());
    }

    #[test]
    fn chocobos_and_machina_can_be_changed() {
        let folder = Folder::new("ranch", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Misc);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Minigames");
        let before = texts(&mut app, &ctx);
        assert!(!app.unsaved());
        click_text(&mut app, &ctx, "Add a Chocobo");
        assert_ne!(texts(&mut app, &ctx), before);
        click_text(&mut app, &ctx, "Max All");
        assert!(texts(&mut app, &ctx).contains("Assembly Z"));
        while app.unsaved() {
            app.undo();
        }
    }

    #[test]
    fn the_menu_and_the_question_work_by_mouse() {
        let folder = Folder::new("mouse", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        set(&mut app, "faction", 9);
        set(&mut app, "rikku_strength", 200);
        app.request_open(folder.save());
        click_text(&mut app, &ctx, "Save First");
        assert_eq!(app.ask, Some(Ask::Write(Write::Then(Leave::Open(folder.save())))));
        click_text(&mut app, &ctx, "Cancel");
        assert!(app.ask.is_none() && app.unsaved());
        click_text(&mut app, &ctx, "⚠ 2 ⏷");
        click_text(&mut app, &ctx, "Fix");
        // The yellow one was first, and the list is still open.
        assert_eq!(app.warning_list().len(), 1);
        click_text(&mut app, &ctx, "Rikku's stats aren't what the game works out");
        assert_eq!((app.tab, app.character), (Some(Tab::Characters), 1));
        set(&mut app, "faction", 9);
        app.save();
        click_text(&mut app, &ctx, "Save Anyway");
        assert!(app.ask.is_none() && !app.unsaved(), "{}", app.status);
    }

    /// What is drawn on a screen of the smallest size the main window can have, or that `size` says.
    fn shapes(app: &mut App, ctx: &egui::Context, size: [f32; 2]) -> Vec<egui::epaint::ClippedShape> {
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size.into()));
        let mut shapes = Vec::new();
        for _ in 0..3 {
            shapes = frame(app, ctx, egui::RawInput { screen_rect, ..Default::default() });
        }
        shapes
    }

    /// Texts that are drawn over each other, or cut off by the edge of the screen.
    fn overlaps(shapes: &[egui::epaint::ClippedShape], size: [f32; 2]) -> Vec<String> {
        fn add(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(egui::Rect, String)>) {
            match shape {
                egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => {
                    let rect = t.visual_bounding_rect().intersect(clip);
                    if rect.width() > 1.0 && rect.height() > 1.0 {
                        out.push((rect.shrink(1.0), t.galley.text().to_string()));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| add(s, clip, out)),
                _ => {}
            }
        }
        let mut all = Vec::new();
        shapes.iter().for_each(|s| add(&s.shape, s.clip_rect, &mut all));
        let mut bad = Vec::new();
        for (i, (rect, text)) in all.iter().enumerate() {
            if rect.right() > size[0] {
                bad.push(format!("{text:?} is cut off"));
            }
            let over = all[i + 1..].iter().filter(|(other, _)| rect.intersects(*other));
            bad.extend(over.map(|(_, other)| format!("{text:?} and {other:?}")));
        }
        bad
    }

    #[test]
    fn nothing_overlaps_in_the_smallest_window() {
        for (name, raw) in [("small-pc", PC), ("small-switch", SWITCH)] {
            let folder = Folder::new(name, raw);
            let mut app = App::default();
            app.open(&folder.save());
            let ctx = egui::Context::default();
            startup::style(&ctx);
            set_gil(&mut app, 999_999_999);
            set(&mut app, "faction", 9);
            let size = startup::SMALLEST;
            for tab in Tab::ALL {
                app.tab = Some(tab);
                let bad = overlaps(&shapes(&mut app, &ctx, size), size);
                assert!(bad.is_empty(), "{tab:?}: {bad:#?}");
            }
            app.tab = Some(Tab::Story);
            for page in
                ["Story Paths", "Side Content", "Goals", "Chests", "Monsters", "People", "Fiend Tales", "Events"]
            {
                click_text(&mut app, &ctx, page);
                let bad = overlaps(&shapes(&mut app, &ctx, size), size);
                assert!(bad.is_empty(), "{page}: {bad:#?}");
            }
            app.tab = Some(Tab::Misc);
            for page in ["Minigames", "Settings", "Advanced"] {
                click_text(&mut app, &ctx, page);
                let bad = overlaps(&shapes(&mut app, &ctx, size), size);
                assert!(bad.is_empty(), "{page}: {bad:#?}");
            }
        }
    }

    /// The texts of the whole app, in every size that isn't one of the three.
    #[test]
    fn there_are_three_text_sizes_and_the_big_one_is_neutral() {
        fn sizes(shape: &egui::Shape, out: &mut Vec<(f32, egui::Color32, String)>) {
            match shape {
                egui::Shape::Text(t) => out.extend(
                    (t.galley.job.sections.iter())
                        .map(|s| (s.format.font_id.size, s.format.color, t.galley.text().to_string())),
                ),
                egui::Shape::Vec(v) => v.iter().for_each(|s| sizes(s, out)),
                _ => {}
            }
        }
        let folder = Folder::new("sizes", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        for window in WINDOWS {
            pop_out::open(&ctx, pop_out::Open::Window(window));
            draw(&mut app, &ctx, vec![]);
        }
        app.help.open = true;
        for tab in Tab::ALL {
            app.tab = Some(tab);
            let mut all = Vec::new();
            shapes(&mut app, &ctx, [1600.0, 1000.0]).iter().for_each(|s| sizes(&s.shape, &mut all));
            assert!(all.len() > 100);
            for (size, color, text) in all {
                assert!([widgets::SMALL, widgets::NORMAL, widgets::BIG].contains(&size), "{size}: {text}");
                // Headings stand out by their size alone. Titles that egui draws only get their color later.
                let neutral = [palette::TEXT, palette::SUBTEXT1, palette::SUBTEXT0, egui::Color32::PLACEHOLDER];
                assert!(size < widgets::BIG || neutral.contains(&color), "{color:?}: {text}");
            }
        }
    }

    const WINDOWS: [Window; 6] =
        [Window::Grids, Window::Blitzball, Window::Creatures, Window::Chapters, Window::Unmapped, Window::Details];

    #[test]
    fn every_window_has_its_row_of_buttons_and_a_help_topic() {
        let folder = Folder::new("rows", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        for window in WINDOWS {
            pop_out::open(&ctx, pop_out::Open::Window(window));
            draw(&mut app, &ctx, vec![]);
            let shown = texts(&mut app, &ctx);
            let (one, all) = (shown.contains("\nDiscard\n"), window == Window::Details);
            assert!(one != all && shown.contains("\nDiscard All\n"), "{window:?}: {shown}");
            assert!(shown.contains("Nothing changed here"), "{window:?}");
            assert!(help::has_topic(window.name()), "{window:?}");
            pop_out::open(&ctx, pop_out::Open::Window(window));
            draw(&mut app, &ctx, vec![]);
            assert!(!texts(&mut app, &ctx).contains("Nothing changed here"), "{window:?} closes again");
        }
        assert!(!app.unsaved());
    }

    #[test]
    fn the_buttons_at_the_top_right_keep_their_order() {
        let folder = Folder::new("order", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let row = ["Discard All", "Save", "Help", "About"];
        let at = row.map(|name| place_of(&mut app, &ctx, |t| t == name).unwrap());
        assert!(at.windows(2).all(|w| w[0].x < w[1].x && (w[0].y - w[1].y).abs() < 2.0), "{at:?}");
    }

    #[test]
    fn spoilers_are_shown_or_hidden_everywhere_at_once() {
        let folder = Folder::new("spoilers", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Story);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Monsters");
        assert!(texts(&mut app, &ctx).contains("Monster 50"));
        click_text(&mut app, &ctx, "Scenes");
        click_text(&mut app, &ctx, "Show spoilers");
        click_text(&mut app, &ctx, "Monsters");
        assert!(!texts(&mut app, &ctx).contains("Monster 50"));
        click_text(&mut app, &ctx, "Show spoilers");
        assert!(texts(&mut app, &ctx).contains("Monster 50"));
        assert!(!app.unsaved());
    }

    #[test]
    fn intensive_training_needs_no_right_click() {
        use ffx2se_core::blitzball::{self, Attribute};
        let folder = Folder::new("training", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        blitzball_window::tests::start(&mut app.session.as_mut().unwrap().file.save);
        app.blitzball.open = true;
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let trained = |app: &App| {
            let save = &app.session.as_ref().unwrap().file.save;
            let team = blitzball::gullwings(save).iter();
            team.flat_map(|&p| Attribute::ALL.map(|a| blitzball::is_raised(save, p, a))).filter(|&on| on).count()
        };
        assert_eq!(trained(&app), 0);
        click_text(&mut app, &ctx, "0 of 8 ⏷");
        // The column has the same name, and the menu is drawn after it.
        let pos = *places_of(&mut app, &ctx, |t| t == Attribute::Range.label()).last().unwrap();
        click_at(&mut app, &ctx, pos);
        assert_eq!(trained(&app), 1);
    }

    /// Edit the save as if it was done in a window.
    fn edit(app: &mut App, window: Window, change: impl FnOnce(&mut Save)) {
        change(&mut app.session.as_mut().unwrap().file.save);
        app.edited_in = window;
        app.record_now();
    }

    #[test]
    fn discard_in_a_window_leaves_the_others_alone() {
        use ffx2se_core::{abilities, garment_grids, inventory};
        let folder = Folder::new("discard", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        for window in [Window::Grids, Window::Blitzball, Window::Creatures, Window::Unmapped] {
            edit(&mut app, Window::Main, |s| find("gil").unwrap().write(s, Value::Int(5)).unwrap());
            let before = app.session.as_ref().unwrap().file.save.clone();
            edit(&mut app, window, |s| {
                inventory::set_garment_grid(s, 20, true).unwrap();
                garment_grids::wear_grid(s, 1, 20).unwrap();
            });
            // An ability comes with all that it needs, and goes with it.
            edit(&mut app, window, |s| abilities::master(s, 0, 1).unwrap());
            assert!(app.can_discard(window).is_ok());
            app.discard(window);
            assert!(app.session.as_ref().unwrap().file.save == before, "{window:?}");
            assert!(app.can_discard(window).is_err() && app.status.contains(window.name()));
            app.undo();
            assert!(app.session.as_ref().unwrap().file.save != before);
            app.discard_all();
        }
        // Wearing another grid changes her stats too. If her level is changed on the tab since, all of it stays.
        edit(&mut app, Window::Grids, |s| ffx2se_core::stats::set_dressphere(s, 0, 0x5002).unwrap());
        edit(&mut app, Window::Main, |s| ffx2se_core::stats::set_level(s, 0, 50).unwrap());
        assert!(app.can_discard(Window::Grids).is_err());
    }

    #[test]
    fn discard_in_chapter_skip_only_takes_back_the_latest_change() {
        use ffx2se_core::story::points;
        let folder = Folder::new("discard-skip", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let old = app.session.as_ref().unwrap().file.save.clone();
        edit(&mut app, Window::Chapters, |s| points::all()[30].apply(s).unwrap());
        assert!(app.can_discard(Window::Chapters).is_ok());
        edit(&mut app, Window::Main, |s| find("gil").unwrap().write(s, Value::Int(5)).unwrap());
        assert!(app.can_discard(Window::Chapters).is_err());
        app.undo();
        app.discard(Window::Chapters);
        assert!(app.session.as_ref().unwrap().file.save == old);
    }

    #[test]
    fn clearing_the_bag_asks_first() {
        let folder = Folder::new("clear", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        app.tab = Some(Tab::Items);
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Actions ⏷");
        click_text(&mut app, &ctx, "Clear…");
        assert!(!app.unsaved() && texts(&mut app, &ctx).contains("takes everything out of Items"));
        click_text(&mut app, &ctx, "Cancel");
        assert!(!app.unsaved() && !texts(&mut app, &ctx).contains("Are you sure?"));
    }

    /// The autosave: one pop-up for each time it is opened, and a grey warning while it is open.
    #[test]
    fn the_autosave_asks_to_be_saved_elsewhere() {
        let folder = Folder::new("autosave", SWITCH);
        let other = Folder::new("autosave-copy", SWITCH);
        let auto = folder.save().with_file_name("ffx2_000");
        let copy = other.save().with_file_name("ffx2_000");
        for path in [&auto, &copy] {
            std::fs::write(path, PC).unwrap();
        }
        let saves = auto.parent().unwrap().to_path_buf();
        let mut app = App { saves_folders: vec![other.save().join("gone"), saves.clone()], ..Default::default() };
        let ctx = egui::Context::default();
        startup::style(&ctx);
        let warned = |app: &mut App| app.warning_list().iter().any(|w| w.text.contains("autosave"));

        app.open(&copy);
        assert!(app.ask.is_none() && !warned(&mut app), "a copy elsewhere is a save like any other");
        app.open(&folder.save());
        assert!(app.ask.is_none() && !warned(&mut app));

        app.open(&auto);
        assert_eq!(app.ask, Some(Ask::Autosave));
        assert!(warned(&mut app) && app.risks().is_empty(), "it never stops a save");
        click_text(&mut app, &ctx, "Keep Editing Anyway");
        assert!(app.ask.is_none() && warned(&mut app));
        set_gil(&mut app, 5);
        app.save();
        assert!(app.ask.is_none() && !app.unsaved(), "{:?}", app.ask);
        app.discard_all();
        assert!(app.ask.is_none(), "only when it is opened");

        // Under another name the warning is gone, and back onto the autosave asks first.
        files::tests::save_as_to(&mut app, &saves.join("ffx2_005"));
        assert!(!warned(&mut app) && app.status.starts_with("Saved"));
        set_gil(&mut app, 6);
        files::tests::save_as_to(&mut app, &auto);
        assert!(matches!(app.ask, Some(Ask::OntoAutosave(..))) && app.unsaved());
        click_text(&mut app, &ctx, "Cancel");
        assert!(app.ask.is_none() && app.unsaved() && !warned(&mut app));
        files::tests::save_as_to(&mut app, &auto);
        click_text(&mut app, &ctx, "Replace the Autosave");
        assert!(app.ask.is_none() && !app.unsaved() && warned(&mut app));
    }

    #[test]
    fn a_warning_shows_the_place_it_is_about() {
        let folder = Folder::new("warn-open", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        let ctx = egui::Context::default();
        startup::style(&ctx);
        // A coin without its number and price.
        app.session.as_mut().unwrap().file.save.set(0x1080, &[3]).unwrap();
        click_text(&mut app, &ctx, "⚠ 1 ⏷");
        click_text(&mut app, &ctx, "1 coin of Sphere Break can't be as the save has them");
        assert!(app.tab() == Tab::Items && texts(&mut app, &ctx).contains("Coin 64"));

        app.session.as_mut().unwrap().file.save.set(0x1080, &[0]).unwrap();
        blitzball_window::tests::start(&mut app.session.as_mut().unwrap().file.save);
        app.session.as_mut().unwrap().file.save.set(0x1F8C, &[5]).unwrap();
        click_text(&mut app, &ctx, "⚠ 1 ⏷");
        click_text(&mut app, &ctx, "Blitzball: the scout level or the command points don't go with the wins");
        draw(&mut app, &ctx, vec![]);
        assert!(app.blitzball.open);
    }

    #[test]
    fn chapter_skip_knows_a_save_from_before_the_first_point() {
        let folder = Folder::new("early", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        set(&mut app, "story_progress", 554);
        app.chapters.open = true;
        let ctx = egui::Context::default();
        startup::style(&ctx);
        draw(&mut app, &ctx, vec![]);
        assert!(texts(&mut app, &ctx).contains("from before the first save sphere"));
    }
}
