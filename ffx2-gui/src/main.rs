// Release builds on Windows are GUI programs: no console window opens behind the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! FFX-2 Save Editor desktop app. All save logic lives in `ffx2-core`; this crate only draws.
//!
//!     cargo run --release -p ffx2-gui -- [save-file]
//!
//! This file has the app's state and what happens in each frame (`App::frame`).

mod about;
mod chains_view;
mod characters;
mod compare_window;
mod dresspheres;
mod files;
mod history;
mod items;
mod misc_tab;
mod records_view;
mod startup;
mod status_bar;
mod story_tab;
mod top_bar;
mod warnings;
mod widgets;

use eframe::egui;
use ffx2_core::format::{Platform, SaveFile};
use ffx2_core::save::Save;
use history::History;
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
}

/// Everything the app keeps between frames.
#[derive(Default)]
struct App {
    session: Option<Session>,
    /// The game's saves folder, if it was found when the app started. The first screen has a shortcut to it.
    saves_folder: Option<PathBuf>,
    tab: Option<Tab>,
    status: String,
    ask: Option<Ask>,
    checked: warnings::Checked,
    /// The yellow warnings the user chose to save with. Only others ask again.
    accepted: Vec<String>,
    /// The user chose to close anyway, so let the next close through.
    allow_close: bool,
    show_about: bool,
    history: History,
    /// The unsaved changes in words, and the save they belong to.
    changes: Option<(Save, Vec<String>)>,
    compare: compare_window::State,
    character: usize,
    items: items::State,
    story: story_tab::State,
}

impl App {
    fn new(cc: &eframe::CreationContext, arg: Option<String>) -> Self {
        startup::style(&cc.egui_ctx);
        let mut a = App { saves_folder: ffx2_core::saves_folder::find(), ..Default::default() };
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

    /// One frame of the whole app. Apart from `update` so that the tests can run it without a window.
    fn frame(&mut self, ctx: &egui::Context) {
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.request_open(p);
        }
        self.shortcuts(ctx);
        self.hold_close(ctx);

        egui::TopBottomPanel::top("top").show(ctx, |ui| self.top_bar(ui));
        egui::TopBottomPanel::bottom("status").exact_height(26.0).show(ctx, |ui| self.status_bar(ui));
        egui::CentralPanel::default().show(ctx, |ui| self.tab_contents(ui));

        self.compare_window(ctx);
        self.about_window(ctx);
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
        if !ctx.wants_keyboard_input() {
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
        let Some(s) = self.session.as_mut() else {
            self.first_screen(ui);
            return;
        };
        let save = &mut s.file.save;
        let result = match tab {
            Tab::Characters => characters::show(ui, &mut self.character, save),
            Tab::Items => items::show(ui, &mut self.items, save),
            Tab::Dresspheres => dresspheres::show(ui, save),
            Tab::Story => story_tab::show(ui, &mut self.story, save),
            Tab::Misc => misc_tab::show(ui, save),
        };
        if let Err(e) = result {
            self.status = format!("That didn't work: {e}");
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

fn main() {
    startup::run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use ffx2_core::fields::{find, Value};

    const PC: &[u8] = include_bytes!("../../ffx2-core/tests/fixtures/pc_ffx2_001");
    const SWITCH: &[u8] = include_bytes!("../../ffx2-core/tests/fixtures/switch_ffx2_main_001");

    /// A folder with one save in it, deleted when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, raw: &[u8]) -> Folder {
            let dir = std::env::temp_dir().join(format!("ffx2-gui-{}-{name}", std::process::id()));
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

    fn draw(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let size = egui::vec2(1280.0, 800.0);
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
        let _ = ctx.run(egui::RawInput { screen_rect, events, ..Default::default() }, |ctx| app.frame(ctx));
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
        // Revert is a step like any other.
        app.revert();
        draw(&mut app, &ctx, vec![]);
        assert_eq!(gil(&app), 100);
        app.undo();
        assert_eq!(gil(&app), 1140);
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
        let size = egui::vec2(1280.0, 800.0);
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
        let mut output = None;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect, ..Default::default() };
            output = Some(ctx.run(input, |ctx| app.frame(ctx)));
        }
        fn find_text(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find_text(s, text)),
                _ => None,
            }
        }
        let shapes = output.unwrap().shapes;
        let pos = shapes.iter().find_map(|s| find_text(&s.shape, text)).unwrap_or_else(|| panic!("no {text}"));
        for pressed in [true, false] {
            let modifiers = Default::default();
            let click = egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers };
            draw(app, ctx, vec![egui::Event::PointerMoved(pos), click]);
        }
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
            ctx.run(input, |ctx| app.frame(ctx)).shapes.iter().for_each(|s| add(&s.shape, &mut out));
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
        click_text(&mut app, &ctx, "Story paths");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("The deciding step") && shown.contains("Also decides Guadosalam"), "{shown}");
        assert!(!shown.contains("Garik") && !shown.contains("Chocobo Ranch"), "{shown}");
        click_text(&mut app, &ctx, "Side content");
        let shown = texts(&mut app, &ctx);
        assert!(
            shown.contains("Chocobo Ranch") && !shown.contains("Clasko") && !shown.contains("Gagazet\n"),
            "{shown}"
        );
        click_text(&mut app, &ctx, "Show spoilers");
        assert!(texts(&mut app, &ctx).contains("Clasko"));
        click_text(&mut app, &ctx, "Story paths");
        assert!(texts(&mut app, &ctx).contains("Garik"));
        assert!(!app.unsaved());
        click_text(&mut app, &ctx, "Save all of Tobli's cargo");
        click_text(&mut app, &ctx, "New Yevon");
        draw(&mut app, &ctx, vec![]);
        assert!(app.unsaved());
        assert_eq!(app.status, "");
        app.undo();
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
        assert!(shown.contains("Gunner's Gauntlet") && !shown.contains("Enigma Plate"), "{shown}");
        click_text(&mut app, &ctx, "Chests");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("Besaid, chest 1") && !shown.contains("Hi-Potion"), "{shown}");
        assert!(!shown.contains("missed"), "{shown}");
        click_text(&mut app, &ctx, "People");
        let shown = texts(&mut app, &ctx);
        assert!(shown.contains("Person 1") && shown.contains("Brother") && !shown.contains("Trema"), "{shown}");
        assert!(!app.unsaved());
        click_text(&mut app, &ctx, "Person 1");
        assert!(app.unsaved() && texts(&mut app, &ctx).contains("Auron"));
        click_text(&mut app, &ctx, "Monsters");
        click_text(&mut app, &ctx, "Mark listed as defeated in Oversoul");
        assert!(texts(&mut app, &ctx).contains("131 met, 131 defeated, 131 in Oversoul, of 131"));
        click_text(&mut app, &ctx, "Goals");
        click_text(&mut app, &ctx, "Show spoilers");
        assert!(texts(&mut app, &ctx).contains("131: The End garment grid, reached"));
        assert_eq!(app.status, "");
        app.undo();
        app.undo();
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
        click_text(&mut app, &ctx, "Sphere Break coins");
        assert!(texts(&mut app, &ctx).contains("0 of 64 kinds") && !app.unsaved());
        click_text(&mut app, &ctx, "Get 99 of all");
        assert!(texts(&mut app, &ctx).contains("64 of 64 kinds"));
        click_text(&mut app, &ctx, "Trap pods");
        click_text(&mut app, &ctx, "Add a pod");
        assert!(texts(&mut app, &ctx).contains("1 of 8, for the Fiend Arena"));
        app.undo();
        app.undo();
        assert!(!app.unsaved());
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
        click_text(&mut app, &ctx, "Save first");
        assert_eq!(app.ask, Some(Ask::Write(Write::Then(Leave::Open(folder.save())))));
        click_text(&mut app, &ctx, "Cancel");
        assert!(app.ask.is_none() && app.unsaved());
        click_text(&mut app, &ctx, "⚠ ⏷");
        click_text(&mut app, &ctx, "Fix");
        // The yellow one was first, and the list is still open.
        assert_eq!(app.warning_list().len(), 1);
        click_text(&mut app, &ctx, "Rikku's stats aren't what the game works out");
        assert_eq!((app.tab, app.character), (Some(Tab::Characters), 1));
        set(&mut app, "faction", 9);
        app.save();
        click_text(&mut app, &ctx, "Save anyway");
        assert!(app.ask.is_none() && !app.unsaved(), "{}", app.status);
    }
}
