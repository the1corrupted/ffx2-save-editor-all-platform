// Release builds on Windows are GUI programs: no console window opens behind the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! FFX-2 Save Editor desktop app. All save logic lives in `ffx2-core`; this crate only draws.
//!
//!     cargo run --release -p ffx2-gui -- [save-file]
//!
//! This file has the app's state and what happens in each frame (`App::frame`).

mod about;
mod characters;
mod compare_window;
mod dresspheres;
mod files;
mod history;
mod items;
mod misc_tab;
mod startup;
mod status_bar;
mod story_tab;
mod top_bar;
mod warnings;
mod widgets;

use eframe::egui;
use ffx2_core::format::SaveFile;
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

/// Something that would lose unsaved edits, waiting for an answer.
#[derive(Clone, PartialEq, Debug)]
enum Ask {
    Open(PathBuf),
    Close,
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
        assert_eq!((app.ask.clone(), gil(&app)), (Some(Ask::Open(b.save())), 1));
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
        let folder = Folder::new("crc", PC);
        let mut app = App::default();
        app.open(&folder.save());
        assert!(app.warning_list().is_empty());
        set_gil(&mut app, 5);
        assert!(app.warning_list().is_empty(), "an edit is no damage");
        let mut raw = PC.to_vec();
        raw[0x500] ^= 1;
        std::fs::write(folder.save(), raw).unwrap();
        app.open(&folder.save());
        assert_eq!(app.warning_list().len(), 1);
        app.save();
        assert!(app.warning_list().is_empty());
    }
}
