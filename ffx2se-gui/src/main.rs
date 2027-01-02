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
    use ffx2se_core::save::CrcStatus;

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
        // Neither is anything else that has taken its place.
        app.ask = None;
        std::fs::write(folder.save(), "MZ").unwrap();
        app.save();
        assert_eq!(app.ask, Some(Ask::Changed(Write::Save)));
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

    #[test]
    fn unsaved_changes_can_be_taken_back_one_by_one() {
        let folder = Folder::new("back", SWITCH);
        let mut app = App::default();
        app.open(&folder.save());
        set_gil(&mut app, 77);
        app.show_unsaved();
        let ctx = egui::Context::default();
        startup::style(&ctx);
        click_text(&mut app, &ctx, "Take Back");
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

    /// Random numbers that are new in each run. A failure prints the seed. `FFX2SE_SEED=… cargo test` repeats it.
    struct Random(u64);

    impl Random {
        fn new() -> Random {
            let now = || std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos() as u64;
            let seed = std::env::var("FFX2SE_SEED").map_or_else(|_| now(), |s| s.parse().unwrap());
            println!("FFX2SE_SEED={seed}");
            Random(seed)
        }

        /// The next one of SplitMix64.
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }

        fn bytes(&mut self, len: usize) -> Vec<u8> {
            (0..len).map(|_| self.next() as u8).collect()
        }
    }

    #[test]
    fn what_is_no_save_is_refused_and_left_alone() {
        let mut random = Random::new();
        // This test is a real program, an exe on Windows.
        let program = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let mut files = vec![program.clone(), vec![], vec![0; PC.len()], vec![0xFF; SWITCH.len()]];
        for len in [PC.len(), SWITCH.len(), PC.len() - 1, SWITCH.len() + 1, 26880, random.below(300_000)] {
            files.push(program[..len].to_vec());
            files.push(random.bytes(len));
            files.push([b"MZ", &random.bytes(len)[..]].concat()[..len].to_vec());
        }
        let (good, bad) = (Folder::new("good", PC), Folder::new("bad", b""));
        let mut app = App::default();
        app.open(&good.save());
        set_gil(&mut app, 5);
        for raw in files {
            std::fs::write(bad.save(), &raw).unwrap();
            app.open(&bad.save());
            let what = format!("{} bytes, {:02X?}: {}", raw.len(), &raw[..raw.len().min(8)], app.status);
            assert!(app.status.starts_with("Could not open"), "{what}");
            assert!(
                !raw.starts_with(b"MZ") && !raw.starts_with(b"\x7FELF") || app.status.contains("program"),
                "{what}"
            );
            assert!(app.session.as_ref().unwrap().path == good.save() && gil(&app) == 5, "{what}");
            compare_window::tests::choose(&mut app.compare, &bad.save());
            assert!(compare_window::tests::error(&app.compare).is_some(), "{what}");
            assert!(std::fs::read(bad.save()).unwrap() == raw, "{what}");
        }
        app.open(&bad.0);
        assert!(app.status.starts_with("Could not open"), "a folder: {}", app.status);
    }

    /// Looking never changes the save, whatever is in it.
    fn look(app: &mut App, ctx: &egui::Context) {
        texts(app, ctx);
        let s = app.session.as_ref().unwrap();
        assert!(!app.unsaved(), "{}", ffx2se_core::changes::between(&s.saved, &s.file.save).join("\n"));
    }

    /// Look at every page of every tab and window.
    fn look_at_everything(app: &mut App, ctx: &egui::Context) {
        let pages: [(Tab, &[&str]); 5] = [
            (Tab::Characters, &[]),
            (Tab::Items, &["Sphere Break Coins", "Trap Pods"]),
            (Tab::Dresspheres, &[]),
            (
                Tab::Story,
                &["Story Paths", "Side Content", "Goals", "Chests", "Monsters", "People", "Fiend Tales", "Events"],
            ),
            (Tab::Misc, &["Minigames", "Settings", "Advanced"]),
        ];
        for (tab, pages) in pages {
            println!("{tab:?}");
            app.tab = Some(tab);
            look(app, ctx);
            for page in pages {
                println!("  {page}");
                click_text(app, ctx, page);
                look(app, ctx);
            }
        }
        app.tab = Some(Tab::Characters);
        for who in 0..3 {
            app.character = who;
            look(app, ctx);
        }
        for window in
            [Window::Grids, Window::Blitzball, Window::Creatures, Window::Chapters, Window::Unmapped, Window::Details]
        {
            println!("{window:?}");
            pop_out::open(ctx, pop_out::Open::Window(window));
            look(app, ctx);
            if window == Window::Grids {
                for grid in 0..64 {
                    pop_out::open(ctx, pop_out::Open::Grid(grid));
                    draw(app, ctx, vec![]);
                }
                for (who, sphere) in (0..3).flat_map(|w| ffx2se_core::abilities::spheres(w).map(move |s| (w, s))) {
                    pop_out::open(ctx, pop_out::Open::Sphere(who, sphere));
                    draw(app, ctx, vec![]);
                }
            }
            if window == Window::Creatures {
                for slot in 0..ffx2se_core::creatures::SLOTS {
                    creatures_window::tests::pick(&mut app.creatures, slot);
                    look(app, ctx);
                }
            }
            if window == Window::Unmapped {
                for group in 0..ffx2se_core::unmapped::GROUPS.len() {
                    for named in [false, true] {
                        unmapped_window::tests::pick(&mut app.unmapped, group, named);
                        look(app, ctx);
                    }
                }
            }
            if window == Window::Details {
                // The page of the changes, and the one of the differences from another save.
                app.show_unsaved();
                look(app, ctx);
                let other = app.session.as_ref().unwrap().path.with_file_name("other");
                compare_window::tests::choose(&mut app.compare, &other);
                look(app, ctx);
                assert!(compare_window::tests::result(&app.compare).is_some());
            }
            pop_out::open(ctx, pop_out::Open::Window(window));
            look(app, ctx);
        }
        assert_eq!(app.status, "");
    }

    #[test]
    fn damaged_saves_can_be_looked_at_and_saved() {
        let mut random = Random::new();
        for (raw, other) in [(PC, SWITCH), (SWITCH, PC)] {
            for damage in ["a few bytes", "one block", "everything"] {
                println!("{} bytes, {damage}", raw.len());
                let mut bad = raw.to_vec();
                match damage {
                    "a few bytes" => (0..500).for_each(|_| bad[random.below(raw.len())] = random.next() as u8),
                    "one block" => {
                        let (at, len) = (random.below(raw.len() / 2), raw.len() / 4);
                        bad[at..at + len].copy_from_slice(&random.bytes(len));
                    }
                    _ => {
                        // Only the number of scenes is left, or it would be refused.
                        let scenes = raw.len() - PC.len() + 0x178;
                        bad = random.bytes(raw.len());
                        bad[scenes..scenes + 4].copy_from_slice(&raw[scenes..scenes + 4]);
                        // Chance rarely makes one that is not a number.
                        let floats = ffx2se_core::unmapped::values().iter().filter(|v| v.float).map(|v| v.offset);
                        for at in floats.chain([find("oaka_debt").unwrap().offset]) {
                            let at = raw.len() - PC.len() + at;
                            bad[at..at + 4].copy_from_slice(&0x7F80_0001u32.to_le_bytes());
                        }
                    }
                }
                let folder = Folder::new("damaged", &bad);
                std::fs::write(folder.0.join("other"), other).unwrap();
                let mut app = App::default();
                app.open(&folder.save());
                assert_eq!(app.status, "");
                // The game's checksum is weak, see `crc`: about one large damage in 100 doesn't change it.
                let wrong = matches!(app.session.as_ref().unwrap().saved.crc_status(), CrcStatus::Mismatch { .. });
                assert_eq!(app.warning_list().iter().any(|w| w.text.contains("checksum")), wrong);
                let ctx = egui::Context::default();
                startup::style(&ctx);
                look_at_everything(&mut app, &ctx);
                assert!(std::fs::read(folder.save()).unwrap() == bad);
                app.accept_risks();
                app.save();
                assert!(app.ask.is_none() && app.status.starts_with("Saved"), "{}", app.status);
                let saved = SaveFile::open(&folder.save()).unwrap();
                assert!(matches!(saved.save.crc_status(), CrcStatus::Valid(_)));
                assert!(std::fs::read(folder.0.join("save.bak")).unwrap() == bad);
                app.open(&folder.save());
                assert!(!app.warning_list().iter().any(|w| w.text.contains("checksum")));
            }
        }
    }
}
