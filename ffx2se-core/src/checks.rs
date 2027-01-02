//! Everything in a save that the game wouldn't have there itself, and how to put it right.
//!
//! `Level::Risk` is for what contradicts something the game relies on: no save of the 183 looked at has it, or a script or
//! table of the game can't handle it. `Level::Review` is for what works, but doesn't come up in normal play. What is only
//! inferred, and not read from the game's data, says so.
//!
//! To add a check, write a function that adds its problems to the list, and call it in `list`. Limits of single numbers
//! belong in the layout instead, as `valid` and `usual`: `numbers` checks them all.

mod side_games;

use crate::abilities::{self, Oddity};
use crate::blitzball;
use crate::chocobos::{self, Nature};
use crate::coins;
use crate::creatures;
use crate::experiment;
use crate::fields::{self, Field, CHARACTERS};
use crate::garment_grids;
use crate::inventory::{self, Bag, BagFault, ACCESSORIES, ITEMS};
use crate::names::{self, DRESSPHERES, GARMENT_GRIDS, KEY_ITEMS};
use crate::pods;
use crate::received;
use crate::save::Save;
use crate::stats;
use crate::story::{self, chains::Chain};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// It can break or freeze the game, or have unexpected effects.
    Risk,
    /// It is fine, but not something the game gives.
    Review,
}

/// The part of the editor where the value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Character(usize),
    Items,
    Coins,
    Pods,
    Dresspheres,
    Story,
    Misc,
    /// The ranch and the Experiment, on a page of Misc.
    Minigames,
    /// A window of its own.
    Creature(usize),
    Blitzball,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub level: Level,
    pub text: String,
    /// Why it is one, and how that is known.
    pub tip: String,
    pub place: Place,
    pub fix: Fix,
    /// What the fix does.
    pub fix_tip: String,
}

/// What puts a problem right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fix {
    /// Give a field this number, as the game reads it.
    Set(&'static Field, i64),
    CurrentHpMp(usize),
    Totals(usize),
    Bonuses(usize),
    LevelAndExperience(usize),
    /// Wear a dressphere from the worn grid.
    WearFromGrid(usize),
    /// Wear a grid that the party has.
    WearOwnedGrid(usize),
    PlaceWorn(usize),
    Stand(usize),
    PreviousDressphere(usize),
    TakeOffUnknown(usize),
    PartyOrder,
    Bag(&'static Bag, BagFault),
    WrongDresspheres,
    DressphereCounts,
    GiveDresspheres,
    GiveGrids,
    EmptyWrongPlaces,
    Abilities(usize, Oddity),
    Learning(usize),
    PrimerRecords,
    PrimerOrder,
    HoverPasses,
    GiveReceived,
    /// Take the chapter that the story progress belongs to.
    Chapter,
    /// Record the result that the steps of this chain give.
    Result(&'static Chain),
    LoadScreen,
    CreatureLevel(usize),
    CreatureStats(usize),
    CreatureHeal(usize),
    CreatureChoices(usize),
    CreatureGear(usize),
    BlitzballWins,
    BlitzballLimits,
    Coins,
    Pods,
    Ranch,
    Experiment,
}

/// The first few names, and how many more there are.
fn some(names: &[&str]) -> String {
    match names {
        [a, b, c, rest @ ..] if !rest.is_empty() => format!("{a}, {b}, {c} and {} more", rest.len()),
        [rest @ .., b, c] if !rest.is_empty() => format!("{}, {b} and {c}", rest.join(", ")),
        [a, b] => format!("{a} and {b}"),
        _ => names.concat(),
    }
}

/// "1 dressphere", "2 dresspheres".
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

fn problem(
    level: Level,
    place: Place,
    text: String,
    tip: impl Into<String>,
    fix: Fix,
    does: impl Into<String>,
) -> Problem {
    Problem { level, text, tip: tip.into(), place, fix, fix_tip: does.into() }
}

/// Everything to look at, the risks first.
pub fn list(save: &Save) -> Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    numbers(save, &mut out)?;
    for who in 0..CHARACTERS.len() {
        numbers_of(save, who, &mut out);
        clothes(save, who, &mut out);
        learned(save, who, &mut out);
    }
    grids(save, &mut out);
    party(save, &mut out);
    bags(save, &mut out)?;
    dresspheres(save, &mut out);
    key_items(save, &mut out);
    story_state(save, &mut out)?;
    load_screen(save, &mut out)?;
    side_games::check(save, &mut out);
    out.sort_by_key(|p| p.level);
    Ok(out)
}

/// What the load screen shows is before the room.
fn offset_of_room() -> usize {
    std::mem::offset_of!(crate::layout::SaveData, room_again)
}

/// The limits in the layout.
fn numbers(save: &Save, out: &mut Vec<Problem>) -> Result<(), String> {
    for f in fields::all() {
        let now = f.as_game_reads(save)?;
        let (level, (low, high)) = match () {
            _ if now < f.valid.0 || now > f.valid.1 => (Level::Risk, f.valid),
            _ if now < f.usual.0 || now > f.usual.1 => (Level::Review, f.usual),
            _ => continue,
        };
        let place = match CHARACTERS.iter().position(|c| f.name.starts_with(&format!("{}_", c.to_lowercase()))) {
            Some(who) => Place::Character(who),
            None if f.name.starts_with("trap_pod") => Place::Pods,
            None if ["chocobo", "ranch", "experiment", "machina_parts"].iter().any(|n| f.name.starts_with(n)) => {
                Place::Minigames
            }
            None => Place::Misc,
        };
        let text =
            format!("{} is {}", f.label(), if now == i64::MAX { "not a number".into() } else { now.to_string() });
        let tip = format!("It is {low} to {high} in the game. {}", f.why);
        let right = f.right_value(now, (low, high));
        out.push(problem(level, place, text, tip, Fix::Set(f, right), format!("Set {} to {right}", f.label())));
    }
    Ok(())
}

fn numbers_of(save: &Save, who: usize, out: &mut Vec<Problem>) {
    let (name, place, c) = (CHARACTERS[who], Place::Character(who), &save.party[who]);
    let over = [("HP", c.hp.get() > c.max_hp.get()), ("MP", c.mp.get() > c.max_mp.get())];
    let over: Vec<_> = over.iter().filter(|o| o.1).map(|o| o.0).collect();
    if !over.is_empty() {
        let text = format!("{name} has more {} than the maximum", over.join(" and "));
        let tip = "No save looked at has this. That the game can't handle it is a guess.";
        out.push(problem(Level::Risk, place, text, tip, Fix::CurrentHpMp(who), "Lower it to the maximum"));
    }
    if c.hp.get() == 0 {
        let tip = "The game brings fallen characters back to 1 HP after a battle, so no save looked at has 0.";
        let text = format!("{name} has 0 HP");
        out.push(problem(Level::Risk, place, text, tip, Fix::CurrentHpMp(who), "Set HP to the maximum"));
    }
    if stats::parts(save, who).is_some() && !stats::agree(save, who) {
        let text = format!("{name}'s stats aren't what the game works out");
        let tip = "They come from level, dressphere, accessories, garment grid and bonuses. The game replaces them with its own \
                   numbers when it next works them out. To keep a higher stat, raise its bonus instead.";
        out.push(problem(Level::Review, place, text, tip, Fix::Totals(who), "Store the game's own numbers"));
    }
    let bonuses = stats::parts(save, who).map_or(0, |p| p.iter().filter(|p| p.bonus > 0).count());
    if bonuses > 0 {
        let text = format!("{name} has a permanent bonus on {}", count(bonuses, "stat"));
        let tip = "The game counts these bonuses, but gives none in normal play: they are 0 in all but one save looked at, a \
                   developer's with everything at the maximum.";
        out.push(problem(Level::Review, place, text, tip, Fix::Bonuses(who), "Set all bonuses to 0"));
    }
    if (1..=stats::MAX_LEVEL).contains(&c.level.into()) && !stats::level_agrees(save, who) {
        let text = format!("{name}'s experience doesn't belong to level {}", c.level);
        let tip = "Some of the developers' own saves have this too, so the game loads it. The next level may come at the wrong time.";
        let does = "Keep the level and correct the experience";
        out.push(problem(Level::Review, place, text, tip, Fix::LevelAndExperience(who), does));
    }
}

fn clothes(save: &Save, who: usize, out: &mut Vec<Problem>) {
    let (name, place, c) = (CHARACTERS[who], Place::Character(who), &save.party[who]);
    let grid_known = garment_grids::worn_grid(save, who).is_some();
    if !grid_known {
        let text = format!("{name} wears a garment grid that doesn't exist");
        let tip = "The game has 64 garment grids, numbered from 0.";
        out.push(problem(
            Level::Risk,
            place,
            text,
            tip,
            Fix::WearOwnedGrid(who),
            "Wear the first one that the party has",
        ));
    }
    if !garment_grids::can_wear(save, who) {
        let text = format!("{name} wears a dressphere she can't have on");
        let tip = "It is unknown, belongs to one of the others, or is a special one, which is only worn in battle. The game's \
                   table of dresspheres says who can wear each.";
        out.push(problem(Level::Risk, place, text, tip, Fix::WearFromGrid(who), "Wear one from her garment grid"));
    } else if grid_known && !garment_grids::worn_is_placed(save, who) {
        let text = format!("{name}'s dressphere isn't on her garment grid");
        let tip = "In battle she changes from place to place on the grid, so the game needs to find her on it. In all 183 saves \
                   looked at, it is there. What happens without is a guess.";
        let does = "Put it on a free place, or wear one from the grid if it is full";
        out.push(problem(Level::Risk, place, text, tip, Fix::PlaceWorn(who), does));
    }
    if !garment_grids::stands_right(save, who) {
        let text = format!("{name} stands on the wrong place of her garment grid");
        let tip = "The save remembers where on the grid she is. In all 183 saves looked at, that place has the dressphere she \
                   wears. What happens otherwise is a guess.";
        out.push(problem(Level::Risk, place, text, tip, Fix::Stand(who), "Put her where her dressphere is"));
    }
    if garment_grids::can_wear(save, who) && c.previous_dressphere != c.dressphere {
        let text = format!("{name}'s two records of what she wears differ");
        let tip = "The save has the dressphere twice, and both are the same in all 183 saves looked at.";
        out.push(problem(
            Level::Risk,
            place,
            text,
            tip,
            Fix::PreviousDressphere(who),
            "Make the second follow the first",
        ));
    }
    if stats::unknown_accessories(save, who).next().is_some() {
        let text = format!("{name} wears an accessory that doesn't exist");
        let tip = "The game has 128 accessories, numbered from 0x9000.";
        out.push(problem(Level::Risk, place, text, tip, Fix::TakeOffUnknown(who), "Take it off"));
    }
}

fn learned(save: &Save, who: usize, out: &mut Vec<Problem>) {
    let (name, place) = (CHARACTERS[who], Place::Character(who));
    let mut add = |level, oddity, what: &dyn Fn(&str) -> String, tip: &str, does: String| {
        let odd = abilities::odd(save, who, oddity);
        if !odd.is_empty() {
            let list: Vec<_> = odd.iter().map(|a| a.name).collect();
            let tip = format!("{}\n\n{tip}", some(&list));
            let n = if list.len() == 1 { "1 ability".into() } else { format!("{} abilities", list.len()) };
            out.push(problem(level, place, what(&n), tip, Fix::Abilities(who, oddity), does));
        }
    };
    add(
        Level::Risk,
        Oddity::StartMissing,
        &|n| format!("{name} is missing {n} known from the start"),
        "The game gives these with the dressphere, and all 183 saves looked at have them.",
        "Learn them".into(),
    );
    let spheres: Vec<_> = abilities::missing_spheres(save, who).iter().map(|&s| DRESSPHERES[s]).collect();
    add(
        Level::Review,
        Oddity::SphereMissing,
        &|n| format!("{name} has points for {n} of dresspheres the party lacks"),
        "They stay unused until the party has the dressphere.",
        format!("Give the party {}", some(&spheres)),
    );
    let needs: Vec<_> = abilities::missing_needs(save, who).iter().map(|&n| abilities::need_name(n)).collect();
    add(
        Level::Review,
        Oddity::NeedsMissing,
        &|n| format!("{name} has points for {n} that something else unlocks"),
        "The game only lets her learn these after another ability, or with a key item. Some of the developers' own saves skip this.",
        format!("Add what is missing: {}", some(&needs)),
    );
    add(
        Level::Review,
        Oddity::NotHers,
        &|n| format!("{name} has points for {n} that only the others can learn"),
        "None of her dresspheres has them, so she can't use them.",
        "Remove the points".into(),
    );
    add(
        Level::Review,
        Oddity::TooManyPoints,
        &|n| format!("{name} has more points than needed for {n}"),
        "The game stops at the cost of an ability.",
        "Lower them to the cost".into(),
    );
    let wrong = abilities::wrong_learning(save, who);
    if !wrong.is_empty() {
        let list: Vec<_> = wrong.iter().map(|&s| DRESSPHERES[s]).collect();
        let text = format!("{name} is learning something that isn't on the dressphere");
        let tip =
            format!("{}\n\nIn all 183 saves looked at, it is one of the dressphere's own 16 abilities.", some(&list));
        out.push(problem(Level::Risk, place, text, tip, Fix::Learning(who), "Learn the first one that is still open"));
    }
}

fn grids(save: &Save, out: &mut Vec<Problem>) {
    let worn: Vec<_> = garment_grids::worn_unowned(save).iter().map(|&g| GARMENT_GRIDS[g]).collect();
    if !worn.is_empty() {
        let text = format!(
            "The party wears {}, but doesn't have {}",
            some(&worn),
            if worn.len() == 1 { "it" } else { "them" }
        );
        let tip = "In all 183 saves looked at, the party has each garment grid that is worn.";
        out.push(problem(
            Level::Risk,
            Place::Dresspheres,
            text,
            tip,
            Fix::GiveGrids,
            format!("Give the party {}", some(&worn)),
        ));
    }
    let lacks: Vec<_> = garment_grids::unowned(save).iter().map(|&s| DRESSPHERES[s]).collect();
    if !lacks.is_empty() {
        let text = format!("{} in use, but the party has none", some(&lacks));
        let tip = "Someone wears it or it is on a garment grid. In all 183 saves looked at, the party has each dressphere in use.";
        out.push(problem(
            Level::Risk,
            Place::Dresspheres,
            text,
            tip,
            Fix::GiveDresspheres,
            "Give the party one of each",
        ));
    }
    let wrong: Vec<_> = garment_grids::wrong(save).iter().map(|&g| GARMENT_GRIDS[g]).collect();
    if !wrong.is_empty() {
        let text = format!("{} can't hold what is on {}", some(&wrong), if wrong.len() == 1 { "it" } else { "them" });
        let tip =
            "A garment grid holds a dressphere only once, and no special ones. All 183 saves looked at keep to that.";
        out.push(problem(Level::Risk, Place::Dresspheres, text, tip, Fix::EmptyWrongPlaces, "Empty those places"));
    }
}

fn party(save: &Save, out: &mut Vec<Problem>) {
    let mut order = [save.party_1, save.party_2, save.party_3];
    order.sort_unstable();
    if order != [0, 1, 2] {
        let text = "The party order has someone twice, or someone unknown".into();
        let tip = "The party is always Yuna, Rikku and Paine, in any order: 0, 1 and 2.";
        out.push(problem(Level::Risk, Place::Misc, text, tip, Fix::PartyOrder, "Set it to Yuna, Rikku, Paine"));
    }
}

fn bags(save: &Save, out: &mut Vec<Problem>) -> Result<(), String> {
    const ODD_LINES: &str =
        "The game keeps one line for each thing, with 1 to 99 of it. All 183 saves looked at keep to that.";
    for (bag, what) in [(&ITEMS, "item"), (&ACCESSORIES, "accessory")] {
        for (fault, says, does) in [
            (BagFault::Repeated, "is on more than one line", "Join the lines"),
            (BagFault::Unknown, "doesn't exist", "Empty the lines"),
            (BagFault::Count, "has a count that isn't 1 to 99", "Lower it to 99, or empty the line if it is 0"),
        ] {
            let slots = bag.faulty(save, fault)?;
            let Some(&first) = slots.first() else { continue };
            let text = match slots.len() {
                1 => format!("The {what} {} {says}", bag.slot_name(save, first)),
                n => format!("The {what} {} {says}, and {} more", bag.slot_name(save, first), n - 1),
            };
            out.push(problem(Level::Risk, Place::Items, text, ODD_LINES, Fix::Bag(bag, fault), does));
        }
    }
    Ok(())
}

fn dresspheres(save: &Save, out: &mut Vec<Problem>) {
    let wrong = inventory::wrong_dresspheres(save);
    if !wrong.is_empty() {
        let list: Vec<_> = wrong.iter().map(|&i| DRESSPHERES[i]).collect();
        let text = format!("The party has {} that the game never gives", count(wrong.len(), "dressphere"));
        let tip = format!(
            "{}\n\nThese are parts of a special dressphere, or Rikku's and Paine's versions of one. The game gives the main one \
             for them all, and does not look at these.",
            some(&list)
        );
        let does = "Give the party the main ones instead";
        out.push(problem(Level::Review, Place::Dresspheres, text, tip, Fix::WrongDresspheres, does));
    }
    let many: Vec<_> = too_many(save).map(|i| DRESSPHERES[i]).collect();
    if !many.is_empty() {
        let text = format!("The party has more than {} of {}", inventory::MAX_DRESSPHERES, some(&many));
        let tip = "The game counts these in a signed byte, so a higher number is negative there.";
        let does = format!("Lower it to {}", inventory::MAX_DRESSPHERES);
        out.push(problem(Level::Risk, Place::Dresspheres, text, tip, Fix::DressphereCounts, does));
    }
}

fn too_many(save: &Save) -> impl Iterator<Item = usize> + '_ {
    (0..DRESSPHERES.len()).filter(|&i| save.dresspheres[i] > inventory::MAX_DRESSPHERES)
}

fn key_items(save: &Save, out: &mut Vec<Problem>) {
    if !inventory::primers_agree(save) {
        let text = "The records of the Al Bhed primers differ".into();
        let tip = "The save has the primers as key items and for the translation, how many there are, and whether all are found. \
                   All 183 saves looked at have the same in each.";
        out.push(problem(
            Level::Risk,
            Place::Items,
            text,
            tip,
            Fix::PrimerRecords,
            "Make the others follow the key items",
        ));
    } else if !inventory::primers_are_in_order(save) {
        let text = "The Al Bhed primers aren't the ones the game gives first".into();
        let tip = "The game's scripts give the primers in a fixed order, and go by how many the party has. With others missing, \
                   some would come twice and some never.";
        let does = "Exchange them for as many of the first ones";
        out.push(problem(Level::Review, Place::Items, text, tip, Fix::PrimerOrder, does));
    }
    let passes: Vec<_> = inventory::wrong_passes(save).iter().map(|&i| KEY_ITEMS[i]).collect();
    if !passes.is_empty() {
        let text = format!("{} and the hover rides don't agree", some(&passes));
        let tip = "The price of a ride goes by a flag, which the game sets along with the key item. The key item alone does nothing.";
        out.push(problem(
            Level::Review,
            Place::Items,
            text,
            tip,
            Fix::HoverPasses,
            "Make the flag follow the key item",
        ));
    }
}

/// The chapter that the story progress belongs to. After the ending it is 0 in chapter 5.
fn chapter(progress: u16) -> u8 {
    // The scripts of the chapters set 600 to 1500, 2000 to 2900, and so on.
    match progress {
        0..600 => 0,
        600..2000 => 1,
        2000..5000 => (progress / 1000) as u8,
        5000.. => 5,
    }
}

fn story_state(save: &Save, out: &mut Vec<Problem>) -> Result<(), String> {
    let (progress, now) = (save.story_progress.get(), save.chapter);
    let right = chapter(progress);
    if progress != 0 && right != now {
        let text = format!("Chapter {now} doesn't go with story progress {progress}");
        let tip = "The game's scripts go by both, and set the story progress in steps that each belong to one chapter. When they \
                   disagree, scenes can be missing or come at the wrong time, and the story may not go on.";
        out.push(problem(Level::Risk, Place::Misc, text, tip, Fix::Chapter, format!("Set the chapter to {right}")));
    }
    for c in story::chains::CHAINS {
        if c.contradicts(save)? {
            let text = format!("How {} ended doesn't go with the choices before it", c.name);
            let tip = "Story paths on the Story tab shows them. The game's scripts work the result out from the choices, and in every \
                       save looked at the two agree.";
            out.push(problem(
                Level::Review,
                Place::Story,
                text,
                tip,
                Fix::Result(c),
                "Make the result follow the choices",
            ));
        }
    }
    let missing = received::missing(save)?;
    if !missing.is_empty() {
        let names: Vec<_> = missing.iter().map(|t| t.name()).collect();
        let list = some(&names.iter().map(String::as_str).collect::<Vec<_>>());
        let text = format!(
            "The game has given {}, but the party lacks {}",
            list,
            if names.len() == 1 { "it" } else { "them" }
        );
        let tip = "A flag says that this was collected, so the game won't give it again.";
        out.push(problem(Level::Review, Place::Dresspheres, text, tip, Fix::GiveReceived, "Give it to the party"));
    }
    Ok(())
}

fn load_screen(save: &Save, out: &mut Vec<Problem>) -> Result<(), String> {
    let mut wrong = Vec::new();
    for f in fields::all() {
        // The room and the spawn points have a copy too, but not for the load screen.
        if f.header_copy.is_some_and(|at| at < offset_of_room()) && !f.header_copy_agrees(save)? {
            wrong.push(f.label());
        }
    }
    if save.shown_completion != story::percent(save)? {
        wrong.push("Story Completion".into());
    }
    if !wrong.is_empty() {
        let text = "The load screen shows something else than the save has".into();
        let list: Vec<_> = wrong.iter().map(String::as_str).collect();
        let tip = format!("{}\n\nThe load screen has its own copy of these, and nothing else uses it.", some(&list));
        out.push(problem(Level::Review, Place::Misc, text, tip, Fix::LoadScreen, "Copy the values of the save"));
    }
    Ok(())
}

impl Fix {
    /// Put the problem right. The save stays as it is if that fails.
    pub fn apply(self, save: &mut Save) -> Result<(), String> {
        let mut new = save.clone();
        self.change(&mut new)?;
        *save = new;
        Ok(())
    }

    fn change(self, save: &mut Save) -> Result<(), String> {
        match self {
            Fix::Set(field, value) => field.write_as_game_reads(save, value)?,
            Fix::CurrentHpMp(who) => {
                if save.party[who].max_hp.get() == 0 {
                    stats::recalculate(save, who)?;
                }
                let c = &mut save.party[who];
                if c.hp.get() == 0 || c.hp.get() > c.max_hp.get() {
                    c.hp = c.max_hp;
                }
                c.mp.set(c.mp.get().min(c.max_mp.get()));
            }
            Fix::Totals(who) => stats::recalculate(save, who)?,
            Fix::Bonuses(who) => {
                for stat in 0..stats::BONUSES.len() {
                    stats::set_bonus(save, who, stat, 0)?;
                }
            }
            Fix::LevelAndExperience(who) => stats::set_level(save, who, save.party[who].level.into())?,
            Fix::WearFromGrid(who) => {
                // Yuna, Rikku and Paine all can wear a Gunner, if the grid has nothing for her.
                if garment_grids::wear_from_grid(save, who).is_err() {
                    let first = names::wearable_dresspheres(who).next().ok_or("she can't wear anything")?;
                    stats::set_dressphere(save, who, first)?;
                }
            }
            Fix::WearOwnedGrid(who) => {
                let owned = |&g: &usize| inventory::garment_grid(save, g) == Ok(true);
                let grid = (0..GARMENT_GRIDS.len()).find(owned).unwrap_or(0);
                stats::set_garment_grid(save, who, grid)?;
            }
            Fix::PlaceWorn(who) => garment_grids::place_worn(save, who)?,
            Fix::Stand(who) => garment_grids::stand_right(save, who),
            Fix::PreviousDressphere(who) => save.party[who].previous_dressphere = save.party[who].dressphere,
            Fix::TakeOffUnknown(who) => stats::take_off_unknown(save, who),
            Fix::PartyOrder => (save.party_1, save.party_2, save.party_3) = (0, 1, 2),
            Fix::Bag(bag, fault) => bag.fix(save, fault)?,
            Fix::WrongDresspheres => inventory::fix_wrong_dresspheres(save),
            Fix::DressphereCounts => {
                for i in too_many(save).collect::<Vec<_>>() {
                    save.dresspheres[i] = inventory::MAX_DRESSPHERES;
                }
            }
            Fix::GiveDresspheres => {
                for i in garment_grids::unowned(save) {
                    inventory::set_dressphere(save, i, 1)?;
                }
            }
            Fix::GiveGrids => {
                for g in garment_grids::worn_unowned(save) {
                    inventory::set_garment_grid(save, g, true)?;
                }
            }
            Fix::EmptyWrongPlaces => garment_grids::empty_wrong(save),
            Fix::Abilities(who, oddity) => abilities::fix(save, who, oddity)?,
            Fix::Learning(who) => abilities::fix_learning(save, who)?,
            Fix::PrimerRecords => inventory::sync_primers(save),
            Fix::PrimerOrder => inventory::put_primers_in_order(save),
            Fix::HoverPasses => {
                for i in inventory::wrong_passes(save) {
                    inventory::set_key_item(save, i, inventory::key_item(save, i)?)?;
                }
            }
            Fix::GiveReceived => {
                for thing in received::missing(save)? {
                    thing.give(save)?;
                }
            }
            Fix::Result(chain) => chain.follow_steps(save)?,
            Fix::Chapter => save.chapter = chapter(save.story_progress.get()),
            Fix::LoadScreen => {
                for f in fields::all() {
                    f.update_header_copy(save)?;
                }
                save.shown_completion = story::percent(save)?;
            }
            Fix::CreatureLevel(slot) => {
                let level = creatures::level(save, slot).clamp(1, stats::MAX_LEVEL);
                creatures::set_level(save, slot, level)?;
                creatures::recalculate(save, slot)?;
            }
            Fix::CreatureStats(slot) => creatures::recalculate(save, slot)?,
            Fix::CreatureHeal(slot) => creatures::heal(save, slot),
            Fix::CreatureChoices(slot) => {
                for (automatic, place) in creatures::unknown_choices(save, slot).collect::<Vec<_>>() {
                    creatures::clear_chosen(save, slot, automatic, place);
                }
            }
            Fix::CreatureGear(slot) => creatures::take_off_odd(save, slot)?,
            Fix::BlitzballWins => blitzball::set_wins(save, blitzball::wins(save))?,
            Fix::BlitzballLimits => {
                for (id, a) in side_games::above_limit(save).collect::<Vec<_>>() {
                    blitzball::set_attribute(save, id, a, blitzball::most(save, id, a))?;
                }
            }
            Fix::Coins => {
                for i in side_games::wrong_coins(save).collect::<Vec<_>>() {
                    coins::set_count(save, i, coins::count(save, i)?)?;
                }
            }
            Fix::Pods => {
                let mut list = pods::list(save);
                list.retain(|p| pods::SIZES.iter().any(|s| s.0 == *p));
                pods::set(save, &list)?;
            }
            Fix::Ranch => {
                let all = chocobos::list(save);
                for i in side_games::wrong_chocobos(save).collect::<Vec<_>>() {
                    let nature = all[i].nature.or(Some(Nature::Normal));
                    chocobos::set(save, i, chocobos::Chocobo { nature, ..all[i] })?;
                }
            }
            Fix::Experiment => {
                for side in side_games::ahead(save).collect::<Vec<_>>() {
                    experiment::set_parts(save, side, experiment::parts(save, side));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
