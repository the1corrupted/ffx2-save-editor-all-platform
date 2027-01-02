//! The Garment Grid window, named and divided like the game's menus: the grids with their dresspheres, and the abilities of each
//! dressphere. Flat drawings, without anything of the game's own art.

use crate::palette;
use crate::pop_out::{Look, Window};
use crate::widgets::{self, ACCENT, MUTED, OK, WARN};
use crate::App;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui};
use ffx2se_core::abilities::{self, Spot};
use ffx2se_core::about;
use ffx2se_core::fields::CHARACTERS;
use ffx2se_core::garment_grids::{self, EFFECTS};
use ffx2se_core::inventory;
use ffx2se_core::names::{self, worn_dressphere, DRESSPHERES, GARMENT_GRIDS};
use ffx2se_core::raw;
use ffx2se_core::save::Save;

const LOOK: Look =
    Look { id: "garment_grids", title: "Garment Grid - FFX-2 Save Editor", size: [1060.0, 720.0], min: [820.0, 520.0] };
/// One color for each girl, for the marks on the grids.
const GIRLS: [Color32; 3] = [palette::BLUE, palette::PEACH, palette::MAUVE];
const LIST_W: f32 = 230.0;
const LINE: Color32 = palette::OVERLAY0;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Page {
    #[default]
    Grids,
    Abilities,
}

pub struct State {
    pub open: bool,
    pub page: Page,
    pub who: usize,
    pub grid: usize,
    /// By its number from 0x5000.
    pub sphere: usize,
    only_owned: bool,
    search: String,
}

impl Default for State {
    fn default() -> State {
        State { open: false, page: Page::Grids, who: 0, grid: 0, sphere: 1, only_owned: true, search: String::new() }
    }
}

/// How many grids, points of abilities and clothes differ from the file.
pub fn waiting(saved: &Save, now: &Save) -> usize {
    if saved == now {
        return 0;
    }
    let row = |s: &Save, g| -> Vec<_> {
        garment_grids::places(g).iter().map(|&p| garment_grids::sphere_at(s, g, p)).collect()
    };
    let grids = (0..GARMENT_GRIDS.len()).filter(|&g| row(saved, g) != row(now, g)).count();
    let girls = 0..CHARACTERS.len();
    let worn = girls.filter(|&w| garment_grids::worn_grid(saved, w) != garment_grids::worn_grid(now, w)).count();
    let differs = |w, id| abilities::points(saved, w, id) != abilities::points(now, w, id);
    let learned = (0..abilities::LEARNERS)
        .map(|w| abilities::ABILITIES.iter().filter(|a| differs(w, a.id)).count())
        .sum::<usize>();
    grids + worn + learned
}

impl State {
    pub fn show_grid(&mut self, grid: usize) {
        (self.page, self.grid) = (Page::Grids, grid.min(GARMENT_GRIDS.len() - 1));
    }

    pub fn show_sphere(&mut self, who: usize, sphere: usize) {
        (self.page, self.who, self.sphere) = (Page::Abilities, who, sphere);
    }

    fn raw(&self) -> Vec<std::ops::Range<usize>> {
        match self.page {
            Page::Grids => raw::garment_grid(self.grid),
            Page::Abilities => raw::learned(self.who, self.sphere),
        }
    }
}

impl App {
    pub fn grid_window(&mut self, ctx: &egui::Context) {
        let waiting = |app: &App| app.session.as_ref().map_or(0, |s| waiting(&s.saved, &s.file.save));
        self.save_window(ctx, Window::Grids, &LOOK, waiting, |app, ui| {
            let ui = &mut app.raw_bytes(ui, &app.grids.raw());
            match app.session.as_mut() {
                Some(s) => show(ui, &mut app.grids, &mut s.file.save),
                None => Ok(()),
            }
        });
    }
}

pub fn show(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    ui.horizontal(|ui| {
        widgets::chips(
            ui,
            &mut st.page,
            &[(Page::Grids, "Garment Grids".into()), (Page::Abilities, "Abilities".into())],
        );
        if st.page == Page::Abilities {
            widgets::divider(ui);
            let girls: Vec<_> = CHARACTERS.iter().enumerate().map(|(i, c)| (i, c.to_string())).collect();
            widgets::chips(ui, &mut st.who, &girls);
        }
    });
    ui.separator();
    match st.page {
        Page::Grids => grids(ui, st, save),
        Page::Abilities => ability_page(ui, st, save),
    }
}

/// A row of a list: text on the left, and what `end` draws on the right. Returns whether it was clicked.
fn row(ui: &mut Ui, picked: bool, text: &str, dim: bool, end: impl FnOnce(&egui::Painter, Rect)) -> bool {
    let size = vec2(ui.available_width(), ui.spacing().interact_size.y);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, picked, text));
    let paint = ui.painter_at(rect);
    if picked {
        paint.rect_filled(rect, 5.0, ui.visuals().selection.bg_fill);
    } else if r.hovered() {
        paint.rect_filled(rect, 5.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let color = match (picked, dim) {
        (true, _) => palette::TEXT,
        (_, true) => palette::SUBTEXT0,
        _ => ui.visuals().text_color(),
    };
    paint.text(
        rect.left_center() + vec2(8.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(widgets::NORMAL),
        color,
    );
    end(&paint, rect);
    r.clicked()
}

/// A small circle with the first letter of a girl's name.
fn badge(paint: &egui::Painter, at: Pos2, who: usize) {
    paint.circle_filled(at, 8.0, GIRLS[who]);
    paint.text(at, Align2::CENTER_CENTER, &CHARACTERS[who][..1], FontId::proportional(widgets::SMALL), palette::CRUST);
}

/// Three points and a band: everything is learned.
fn crown(paint: &egui::Painter, at: Pos2) {
    let p = |x: f32, y: f32| at + vec2(x, y);
    let gold = palette::YELLOW;
    for x in [-5.0, 0.0, 5.0] {
        paint.add(egui::Shape::convex_polygon(vec![p(x - 3.0, 3.0), p(x, -5.0), p(x + 3.0, 3.0)], gold, Stroke::NONE));
    }
    paint.rect_filled(Rect::from_min_max(p(-8.0, 2.0), p(8.0, 5.0)), 1.0, gold);
}

fn grids(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let owned = |save: &Save, g| inventory::garment_grid(save, g) == Ok(true);
    egui::Panel::left("grid_list").resizable(false).exact_size(LIST_W).show(ui, |ui| {
        widgets::search(ui, &mut st.search, "grids");
        let n = (0..GARMENT_GRIDS.len()).filter(|&g| owned(save, g)).count();
        ui.label(RichText::new(format!("{n} of {}", GARMENT_GRIDS.len())).small().color(MUTED));
        ui.checkbox(&mut st.only_owned, "Hide those the party lacks");
        ui.separator();
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let mut none = true;
            for (g, name) in GARMENT_GRIDS.iter().enumerate() {
                let has = owned(save, g);
                if !widgets::found(&st.search, &[name]) || (st.only_owned && !has && st.grid != g) {
                    continue;
                }
                none = false;
                let clicked = row(ui, st.grid == g, name, !has, |paint, rect| {
                    let wearing = (0..CHARACTERS.len()).filter(|&w| garment_grids::worn_grid(save, w) == Some(g));
                    for (i, w) in wearing.enumerate() {
                        badge(paint, rect.right_center() - vec2(12.0 + 18.0 * i as f32, 0.0), w);
                    }
                });
                if clicked {
                    st.grid = g;
                }
            }
            if none {
                widgets::nothing_matches(ui, &mut st.search);
            }
        });
    });
    let g = st.grid;
    let inner = egui::CentralPanel::default().show(ui, |ui| -> Result<(), String> {
        ui.horizontal(|ui| {
            ui.label(crate::widgets::heading(GARMENT_GRIDS[g]));
            let about = "Click a place to choose a dressphere that the party has. One that is on this grid already trades places.\n\n\
                         The letters show who wears what. The shape isn't the one in the game.";
            widgets::hint(ui, about);
            if !owned(save, g) {
                lacking(ui);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Worn By");
            for (w, name) in CHARACTERS.iter().enumerate() {
                let on = garment_grids::worn_grid(save, w) == Some(g);
                // The dot has her color, as on the grids. The name is white, as on every button that does something.
                let mut text = LayoutJob::default();
                for (part, color) in [("●  ", GIRLS[w]), (*name, palette::TEXT)] {
                    text.append(part, 0.0, TextFormat::simple(FontId::proportional(widgets::NORMAL), color));
                }
                let fill = if on { palette::picked() } else { palette::SURFACE0 };
                let b = egui::Button::new(text).fill(fill);
                let tip =
                    "She keeps her dressphere if it is on this grid, or takes the first one there that she can wear. \
                           Several girls can wear the same grid.";
                let r = ui.add_enabled(owned(save, g) || on, b).on_hover_text(tip);
                if r.on_disabled_hover_text("The party doesn't have this grid.").clicked() && !on {
                    garment_grids::wear_grid(save, w, g)?;
                }
            }
            widgets::divider(ui);
            if ui
                .button("Fill Empty Places")
                .on_hover_text("With dresspheres the party has, in the order of their numbers.")
                .clicked()
            {
                garment_grids::fill(save, g)?;
            }
            Ok::<(), String>(())
        })
        .inner?;
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let result = plate(ui, save, g);
                effects(ui, g);
                result
            })
            .inner
    });
    inner.inner
}

/// The places of a grid in a ring. The save has no picture of the grid, so the shape and the lines aren't the game's.
fn plate(ui: &mut Ui, save: &mut Save, grid: usize) -> Result<(), String> {
    const NODE: egui::Vec2 = vec2(118.0, 44.0);
    let size = vec2(ui.available_width().clamp(420.0, 620.0), 330.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let paint = ui.painter_at(rect);
    paint.rect_filled(rect, 10.0, palette::CRUST);
    let places = garment_grids::places(grid);
    let reach = (rect.size() - NODE) / 2.0 - vec2(18.0, 18.0);
    let at = |i: usize| {
        let turn = std::f32::consts::TAU * i as f32 / places.len() as f32 - std::f32::consts::FRAC_PI_2;
        rect.center() + vec2(turn.cos() * reach.x, turn.sin() * reach.y)
    };
    for i in 0..places.len() {
        paint.line_segment([at(i), at((i + 1) % places.len())], Stroke::new(2.0_f32, palette::SURFACE1));
    }
    let mut set = None;
    for (i, &place) in places.iter().enumerate() {
        let node = Rect::from_center_size(at(i), NODE);
        let now = garment_grids::sphere_at(save, grid, place);
        let name = now.map_or("empty", |s| DRESSPHERES.get(s).copied().unwrap_or("unknown"));
        let r = ui.interact(node, ui.scope_id().with(("place", grid, place)), Sense::click());
        let lack = now.is_some_and(|s| inventory::dressphere(save, s) == Ok(0));
        let edge = if r.hovered() {
            palette::TEXT
        } else if lack {
            WARN
        } else if now.is_some() {
            ACCENT
        } else {
            LINE
        };
        paint.rect(node, 20.0, palette::SURFACE0, Stroke::new(1.5_f32, edge), egui::StrokeKind::Inside);
        let color = if now.is_some() { palette::TEXT } else { MUTED };
        paint.text(node.center(), Align2::CENTER_CENTER, name, FontId::proportional(widgets::NORMAL), color);
        let hers = |w: &usize| {
            let worn = garment_grids::worn(save, *w).unwrap_or(0);
            garment_grids::worn_grid(save, *w) == Some(grid) && now == Some(names::party_number(worn))
        };
        for (n, w) in (0..CHARACTERS.len()).filter(hers).enumerate() {
            badge(&paint, node.left_top() + vec2(14.0 + 18.0 * n as f32, 0.0), w);
        }
        egui::Popup::menu(&r).show(|ui| {
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                ui.set_min_width(150.0);
                if ui.selectable_label(now.is_none(), "Empty").clicked() {
                    set = Some((place, None));
                    ui.close();
                }
                for s in garment_grids::placeable(save) {
                    if ui.selectable_label(now == Some(s), DRESSPHERES[s]).clicked() {
                        set = Some((place, Some(s)));
                        ui.close();
                    }
                }
            });
        });
    }
    match set {
        Some((place, sphere)) => garment_grids::set_sphere(save, grid, place, sphere),
        None => Ok(()),
    }
}

fn gate_color(name: &str) -> Option<Color32> {
    Some(match name {
        "red" => palette::RED,
        "blue" => palette::BLUE,
        "yellow" => palette::YELLOW,
        "green" => palette::GREEN,
        _ => return None,
    })
}

fn effects(ui: &mut Ui, grid: usize) {
    ui.add_space(8.0);
    widgets::card_with_hint(ui, "What It Does", "", "**Gates** are passed by changing dresspheres in battle.", |ui| {
        if EFFECTS[grid].is_empty() {
            ui.label(RichText::new("Nothing beyond the dresspheres on it.").color(MUTED));
        }
        egui::Grid::new("effects").num_columns(2).spacing([16.0, 5.0]).show(ui, |ui| {
            for (gate, effect) in EFFECTS[grid] {
                ui.horizontal(|ui| {
                    for color in gate.split(" and ").filter_map(gate_color) {
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 5.0, color);
                    }
                    ui.label(about::gates(gate));
                });
                ui.label(*effect);
                ui.end_row();
            }
        });
    });
}

fn has_sphere(save: &Save, sphere: usize) -> bool {
    inventory::dressphere(save, names::party_number(sphere)).is_ok_and(|n| n > 0)
}

fn name_of(sphere: usize) -> &'static str {
    worn_dressphere(0x5000 + sphere as u32).unwrap_or("?")
}

fn ability_page(ui: &mut Ui, st: &mut State, save: &mut Save) -> Result<(), String> {
    let who = st.who;
    // Another girl has her own version of some dresspheres.
    if !abilities::spheres(who).any(|s| s == st.sphere) {
        let same = |s: &usize| names::party_number(*s) == names::party_number(st.sphere);
        st.sphere = abilities::spheres(who).find(same).unwrap_or(1);
    }
    egui::Panel::left("sphere_list").resizable(false).exact_size(LIST_W).show(ui, |ui| {
        ui.label(RichText::new("DRESSPHERES").small().color(MUTED));
        ui.separator();
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for s in abilities::spheres(who) {
                let (known, all) = abilities::progress(save, who, s);
                let clicked = row(ui, st.sphere == s, name_of(s), !has_sphere(save, s), |paint, rect| {
                    let at = rect.right_center() - vec2(20.0, 0.0);
                    if known == all {
                        crown(paint, at);
                    } else {
                        let text = format!("{}%", 100 * known / all.max(1));
                        paint.text(
                            at + vec2(12.0, 0.0),
                            Align2::RIGHT_CENTER,
                            text,
                            FontId::proportional(widgets::SMALL),
                            MUTED,
                        );
                    }
                });
                if clicked {
                    st.sphere = s;
                }
            }
        });
    });
    let sphere = st.sphere;
    let inner = egui::CentralPanel::default().show(ui, |ui| -> Result<(), String> {
        ui.horizontal(|ui| {
            ui.label(crate::widgets::heading(name_of(sphere)));
            let (known, all) = abilities::progress(save, who, sphere);
            ui.label(RichText::new(format!("{known} of {all} learned")).color(MUTED));
            widgets::divider(ui);
            if ui.add_enabled(known < all, egui::Button::new("Learn All")).clicked() {
                abilities::master(save, who, sphere)?;
            }
            let about = "Click an ability to learn or forget it. What it needs is learned with it, and what needs it is forgotten with \
                         it.\n\nThe three dots of an ability, or a right-click, set its points and what she learns next.";
            widgets::hint(ui, about);
            if !has_sphere(save, sphere) {
                lacking(ui);
            }
            Ok::<(), String>(())
        })
        .inner?;
        ui.add_space(6.0);
        egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| tree(ui, save, who, sphere)).inner
    });
    inner.inner
}

/// What the party has is edited in one place, on the Dresspheres tab.
fn lacking(ui: &mut Ui) {
    ui.label(RichText::new("The party doesn't have it yet. Add it on the").color(WARN));
    if ui.link("Dresspheres").on_hover_text("Opens that tab of the main window").clicked() {
        crate::pop_out::open(ui.ctx(), crate::pop_out::Open::Dresspheres);
    }
    ui.label(RichText::new("tab.").color(WARN));
}

/// The abilities in tiers from left to right, with lines from what each needs.
fn tree(ui: &mut Ui, save: &mut Save, who: usize, sphere: usize) -> Result<(), String> {
    const GAP: egui::Vec2 = vec2(34.0, 8.0);
    const BOX_H: f32 = 36.0;
    let tree = abilities::tree(sphere);
    let tiers = tree.iter().map(|s| s.tier + 1).max().unwrap_or(1);
    let rows = tree.iter().map(|s| s.row + 1).max().unwrap_or(1);
    let width = ((ui.available_width() + GAP.x) / tiers as f32 - GAP.x).clamp(118.0, 190.0);
    let step = vec2(width, BOX_H) + GAP;
    let size = vec2(tiers as f32 * step.x - GAP.x, rows as f32 * step.y - GAP.y);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let at = |s: &Spot| {
        Rect::from_min_size(area.min + vec2(s.tier as f32 * step.x, s.row as f32 * step.y), vec2(width, BOX_H))
    };
    for s in &tree {
        for from in tree.iter().filter(|o| s.lesson.needs.contains(&o.lesson.ability)) {
            let (a, b) = (at(from).right_center(), at(s).left_center());
            let done =
                abilities::learned(save, abilities::record(who, sphere), from.lesson.ability) || from.lesson.start;
            let stroke = Stroke::new(1.5_f32, if done { OK.gamma_multiply(0.7) } else { LINE });
            let bend = b.x - GAP.x / 2.0;
            ui.painter().add(egui::Shape::line(vec![a, pos2(bend, a.y), pos2(bend, b.y), b], stroke));
        }
    }
    let next = abilities::learning(save, who, sphere);
    for s in &tree {
        ability_box(ui, save, who, sphere, s, at(s), next)?;
    }
    Ok(())
}

/// How wide the button with the three dots is.
const DOTS: f32 = 18.0;

/// The button at the top right of an ability, for what a right-click opens too.
fn dots(ui: &Ui, ability: Rect, id: impl std::hash::Hash + std::fmt::Debug) -> egui::Response {
    let rect = Rect::from_min_size(ability.right_top() + vec2(-DOTS - 2.0, 2.0), vec2(DOTS, DOTS));
    let r = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Points"));
    if r.hovered() {
        ui.painter().rect_filled(rect, 4.0, palette::SURFACE2);
    }
    for y in [-4.5, 0.0, 4.5] {
        ui.painter().circle_filled(rect.center() + vec2(0.0, y), 1.4, palette::SUBTEXT1);
    }
    r.on_hover_text("Points, and what she learns next")
}

fn ability_box(
    ui: &mut Ui,
    save: &mut Save,
    who: usize,
    sphere: usize,
    s: &Spot,
    rect: Rect,
    next: Option<u16>,
) -> Result<(), String> {
    let l = s.lesson;
    let id = l.ability;
    let Some(a) = abilities::ability(id) else { return Ok(()) };
    let points = abilities::points(save, abilities::record(who, sphere), id);
    let done = l.start || points >= a.cost;
    let needs = abilities::unmet(save, who, sphere, id);
    let r = ui.interact(rect, ui.scope_id().with(("ability", who, sphere, id)), Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, done, a.name));
    let paint = ui.painter();
    let fill = if done { OK.gamma_multiply(0.15) } else { palette::SURFACE0 };
    let edge = match () {
        _ if r.hovered() => palette::TEXT,
        _ if next == Some(id) && !done => ACCENT,
        _ if done => OK.gamma_multiply(0.7),
        _ => LINE,
    };
    paint.rect(rect, CornerRadius::same(6), fill, Stroke::new(1.5_f32, edge), egui::StrokeKind::Inside);
    if !done && a.cost > 0 {
        let part = rect.width() * f32::from(points) / f32::from(a.cost);
        let bar = Rect::from_min_size(rect.left_bottom() - vec2(-3.0, 5.0), vec2((part - 6.0).max(0.0), 2.0));
        paint.rect_filled(bar, 1.0, ACCENT);
    }
    let dim = !done && !needs.is_empty();
    let color = if dim { palette::SUBTEXT0 } else { palette::TEXT };
    let clipped = paint.with_clip_rect(rect.shrink(4.0));
    let mut name_room = rect.shrink(4.0);
    name_room.max.x -= if l.start { 0.0 } else { DOTS };
    paint.with_clip_rect(name_room).text(
        rect.left_top() + vec2(8.0, 4.0),
        Align2::LEFT_TOP,
        a.name,
        FontId::proportional(widgets::NORMAL),
        color,
    );
    let (text, color) = match () {
        _ if l.start => ("From the start".to_string(), MUTED),
        _ if done => ("★ Master".into(), OK),
        _ => (format!("{points} / {} AP", a.cost), MUTED),
    };
    clipped.text(
        rect.right_bottom() - vec2(8.0, 5.0),
        Align2::RIGHT_BOTTOM,
        text,
        FontId::proportional(widgets::SMALL),
        color,
    );
    let mut tip = vec![a.name.to_string()];
    tip.extend(about::ability(id).map(str::to_string));
    if next == Some(id) {
        tip.push("She learns this next.".into());
    }
    if !needs.is_empty() {
        let names: Vec<_> = needs.iter().map(|&n| abilities::need_name(n)).collect();
        tip.push(format!("Needs first: {}", names.join(", ")));
    }
    let clicked = r.clicked() && !l.start;
    let mut result = Ok(());
    let mut menu = |ui: &mut Ui| {
        ui.label(widgets::bold(a.name));
        ui.horizontal(|ui| {
            ui.label("AP");
            if let Some(n) = widgets::number(ui, points.into(), a.cost.into(), "Points towards the ability") {
                result = abilities::put_points(save, who, sphere, id, n as u16);
            }
        });
        let can = !done && needs.is_empty() && next != Some(id);
        if ui.add_enabled(can, egui::Button::new("Learn This Next")).clicked() {
            result = abilities::set_learning(save, who, sphere, id);
            ui.close();
        }
    };
    if !l.start {
        egui::Popup::context_menu(&r).show(&mut menu);
        egui::Popup::menu(&dots(ui, rect, ("dots", who, sphere, id))).show(&mut menu);
    }
    r.on_hover_text(tip.join("\n"));
    result?;
    match (clicked, done) {
        (true, true) => abilities::forget(save, who, sphere, id),
        (true, false) => abilities::learn(save, who, sphere, id),
        _ => Ok(()),
    }
}
