//! The creatures that joined the party. Eight have room, as characters 15 to 22.
//!
//! The formulas and the record of a new creature come from the game's own tables (`data`). They give every byte of the
//! creatures in the 180 saves that ship with the game, but for those the developers changed by hand and what fights leave behind.

mod data;

use crate::abilities;
use crate::about::Recipe;
use crate::bestiary;
use crate::inventory;
use crate::layout::{span, Character, Creature};
use crate::names;
use crate::new_save;
use crate::save::Save;
use crate::stats::{self, Growth, MAX_LEVEL};
use crate::text;
use data::{DRESSED, NAMES, SPECIES};
use std::cmp::Ordering;
use std::mem::{offset_of, size_of};
use std::ops::Range;

pub const SLOTS: usize = 8;
/// The commands a creature can use, and the auto-abilities it can have on.
pub const CHOICES: usize = 4;
/// The first of them in `guests`, and its number among all characters.
const FIRST: usize = 12;
const FIRST_NUMBER: u8 = 15;
/// The bit of `party_flags` that a creature has. The other one is for everyone who is there.
const IS_CREATURE: u8 = 0x10;
const MEMBER: u8 = 0x11;
/// In a place without an ability.
const NONE: u16 = 0xFF;
/// Nobody, in the order in which the characters stand.
const NOBODY: u8 = 0xFF;
const SPECIES_NUMBERS: u16 = 0x1000;
/// Break HP Limit, and Total Limit Break.
const BREAK_HP: [u16; 2] = [0x800B, 0x80A1];
/// What a garment grid adds to Strength, Defense, Magic and Magic Defense of a creature, though not of the girls. First Steps,
/// which every new creature has, comes from the developers' saves, and the other two from a player's. Guides say that others add
/// 10, but not which.
const GRID_EXTRA: [(u16, i64); 3] = [(0, 5), (47, 0), (61, 20)];
/// The kinds without abilities, which seem to be there only to fight against.
const NOT_TO_ADD: [usize; 3] = [0x153, 0x16F, 0x170];
/// People from the story. The game gives them for what the party does, not in traps.
const STORY: Range<usize> = 0x134..0x149;
/// The last two bytes of a name are something else.
const NAME_ROOM: usize = 38;
/// The longest name among those that the game itself gives to a creature, "Insect Matriarch".
pub const LONGEST_NAME: usize = 16;
/// What the game's tables say about an affinity, times this, is in the save.
const AFFINITY: u16 = 16;

/// One kind of creature.
#[derive(Debug)]
pub struct Species {
    /// The game's number for it, the same as in `bestiary`.
    pub id: usize,
    pub name: &'static str,
    size: u8,
    /// For `stats::level_curve`.
    levels: [u32; 2],
    growth: Growth,
    types: [u16; 16],
    pub first: &'static [u16],
    pub more: &'static [u16],
}

impl Species {
    pub fn size(&self) -> &'static str {
        match self.size {
            1 => "S",
            2 => "M",
            _ => "L",
        }
    }

    /// Whether it is somebody from the story.
    pub fn is_story_character(&self) -> bool {
        STORY.contains(&self.id)
    }

    /// Whether the computer on the airship lists it. The others are bosses and people.
    pub fn is_listed(&self) -> bool {
        bestiary::MONSTERS.iter().any(|m| m.id == self.id)
    }

    /// The experience at which a level begins.
    fn begin(&self, level: u32) -> u32 {
        if level <= 1 {
            0
        } else {
            stats::level_curve(self.levels, level - 1)
        }
    }
}

/// The kinds that can be added.
pub fn to_add() -> impl Iterator<Item = &'static Species> {
    SPECIES.iter().filter(|s| !NOT_TO_ADD.contains(&s.id))
}

/// The number of a creature that is there. It may be one that `SPECIES` doesn't have.
fn number(save: &Save, slot: usize) -> Option<u16> {
    let c = record(save, slot);
    (c.party_flags & IS_CREATURE != 0).then(|| c.species.get())
}

pub fn taken(save: &Save, slot: usize) -> bool {
    number(save, slot).is_some()
}

pub fn species(save: &Save, slot: usize) -> Option<&'static Species> {
    let id = usize::from(number(save, slot)?.checked_sub(SPECIES_NUMBERS)?);
    SPECIES.iter().find(|s| s.id == id)
}

fn record(save: &Save, slot: usize) -> &Character {
    &save.guests[FIRST + slot]
}

fn record_mut(save: &mut Save, slot: usize) -> &mut Character {
    &mut save.guests[FIRST + slot]
}

fn name_index(slot: usize) -> usize {
    usize::from(FIRST_NUMBER) + slot
}

pub fn level(save: &Save, slot: usize) -> u32 {
    record(save, slot).level.into()
}

/// The experience it has, and where the next level begins. That is 0 at the last level.
pub fn experience(save: &Save, slot: usize) -> (u32, u32) {
    let c = record(save, slot);
    (c.experience.get(), c.next_level_exp.get())
}

/// Current HP and MP.
pub fn condition(save: &Save, slot: usize) -> [u32; 2] {
    let c = record(save, slot);
    [c.hp.get(), c.mp.get()]
}

/// In the order of `STAT_NAMES`.
pub fn stats(save: &Save, slot: usize) -> [u32; 10] {
    stats::stored(record(save, slot))
}

/// The name the player gave it.
pub fn name(save: &Save, slot: usize) -> String {
    text::decode(&save.names[name_index(slot)], 0)
}

/// The name it came with. It stays in the save when it gets another one.
pub fn original_name(save: &Save, slot: usize) -> String {
    text::decode(&save.default_names[name_index(slot)], 0)
}

/// Give it a name, in letters that the game has.
pub fn rename(save: &mut Save, slot: usize, name: &str) -> Result<(), String> {
    let name = name.trim();
    if !taken(save, slot) {
        return Err("there is no creature".into());
    }
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        return Err(format!("a name has 1 to {LONGEST_NAME} letters"));
    }
    if let Some(c) = name.chars().find(|&c| !text::has(c)) {
        return Err(format!("the game has no letter '{c}'"));
    }
    let bytes = text::encode(name);
    let to = &mut save.names[name_index(slot)][..NAME_ROOM];
    to.fill(0);
    to[..bytes.len()].copy_from_slice(&bytes);
    Ok(())
}

/// Give it back the name it came with. This also works in languages that the editor can't read.
pub fn restore_name(save: &mut Save, slot: usize) {
    save.names[name_index(slot)] = save.default_names[name_index(slot)];
}

/// What a creature can wear. Accessories are numbers in `names::ACCESSORIES`, the others as the save has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gear {
    /// 0 for none.
    pub dressphere: usize,
    pub garment_grid: usize,
    pub accessories: [Option<usize>; 2],
}

pub fn gear(save: &Save, slot: usize) -> Gear {
    let c = record(save, slot);
    Gear {
        dressphere: usize::from(c.dressphere.get()).saturating_sub(0x5000),
        garment_grid: c.garment_grid.get().into(),
        accessories: [c.accessory_1, c.accessory_2].map(|id| stats::accessory_index(id.get())),
    }
}

/// The dresspheres for creatures, by their number: all that the girls can wear outside of battle, under Yuna's numbers. The game's
/// table of what a dressphere does for a creature has just these.
pub fn dresspheres() -> impl Iterator<Item = usize> {
    names::wearable_dresspheres(0).map(|id| id as usize - 0x5000)
}

/// What is left of its gear without a dressphere or a garment grid that the game isn't known to allow.
pub fn odd_gear(save: &Save, slot: usize) -> Gear {
    let now = gear(save, slot);
    let sphere = now.dressphere == 0 || (dresspheres().any(|d| d == now.dressphere) && owned(save, now.dressphere));
    let grid = now.garment_grid == 0 || inventory::garment_grid(save, now.garment_grid) == Ok(true);
    Gear {
        dressphere: if sphere { now.dressphere } else { 0 },
        garment_grid: if grid { now.garment_grid } else { 0 },
        ..now
    }
}

/// Whether the party has this dressphere.
pub fn owned(save: &Save, dressphere: usize) -> bool {
    inventory::dressphere(save, dressphere).is_ok_and(|n| n > 0)
}

pub fn take_off_odd(save: &mut Save, slot: usize) -> Result<(), String> {
    set_gear(save, slot, odd_gear(save, slot))
}

/// Dress a creature. As with the girls, accessories come out of the bag, and the old ones go back there. That the game does the
/// same for creatures is a guess.
pub fn set_gear(save: &mut Save, slot: usize, to: Gear) -> Result<(), String> {
    known(save, slot)?;
    let old = gear(save, slot);
    if to.dressphere != 0 && to.dressphere != old.dressphere && !dresspheres().any(|d| d == to.dressphere) {
        return Err("creatures can't wear that dressphere".into());
    }
    if to.garment_grid >= names::GARMENT_GRIDS.len() {
        return Err("there is no such garment grid".into());
    }
    let mut new = save.clone();
    for (back, out) in old.accessories.into_iter().zip(to.accessories).filter(|(a, b)| a != b) {
        stats::swap_in_bag(&mut new, back, out)?;
    }
    change(&mut new, slot, |save| {
        let c = record_mut(save, slot);
        if to.dressphere != old.dressphere {
            c.dressphere.set(0x5000 + to.dressphere as u16);
            c.previous_dressphere = c.dressphere;
        }
        c.garment_grid.set(to.garment_grid as u16);
        let id = |index: Option<usize>| index.map_or(0, |i| 0x9000 + i as u16);
        if to.accessories[0] != old.accessories[0] {
            c.accessory_1.set(id(to.accessories[0]));
        }
        if to.accessories[1] != old.accessories[1] {
            c.accessory_2.set(id(to.accessories[1]));
        }
    });
    *save = new;
    Ok(())
}

/// Let a creature go. Its place is then as in a new game, and its accessories are back in the bag.
pub fn release(save: &mut Save, slot: usize) -> Result<(), String> {
    if !taken(save, slot) {
        return Err("there is no creature".into());
    }
    let mut new = save.clone();
    for accessory in gear(save, slot).accessories.into_iter().flatten() {
        stats::swap_in_bag(&mut new, Some(accessory), None)?;
    }
    line_up(&mut new, slot, false)?;
    let fresh = new_save::create()?;
    for r in parts(slot) {
        new.set(r.start, fresh.get(r.start, r.len())?)?;
    }
    record_mut(&mut new, slot).deaths.set(0);
    *save = new;
    Ok(())
}

pub fn ability_name(id: u16) -> &'static str {
    let own = || NAMES.binary_search_by_key(&id, |n| n.0).ok().map(|i| NAMES[i].1);
    abilities::ability(id).map(|a| a.name).or_else(own).unwrap_or("An ability without a known name")
}

/// Every ability that has a name here because some creature has it.
#[cfg(test)]
pub(crate) fn all_abilities() -> Vec<u16> {
    SPECIES
        .iter()
        .flat_map(|s| s.first.iter().chain(s.more))
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn is_automatic(id: u16) -> bool {
    id >= 0x8000
}

/// The stats that the game works out, in the order of `stats::STATS`.
fn totals(save: &Save, slot: usize) -> Option<[u32; 10]> {
    let c = record(save, slot);
    let base = species(save, slot)?.growth.at(c.level.into());
    let dressed = DRESSED.get(usize::from(c.dressphere.get()).checked_sub(0x5000)?)?.map(i64::from);
    let gear = stats::gear_of(c);
    let bonuses = stats::bonuses(c);
    let grid = GRID_EXTRA.iter().find(|g| g.0 == c.garment_grid.get()).map_or(0, |g| g.1);
    Some(std::array::from_fn(|i| {
        let worn: i64 = gear.iter().map(|g| i64::from(g.adds[i])).sum();
        let own = base[i] + i64::from(bonuses[i]);
        let (sum, most) = if i < 2 {
            let own = own + own * dressed[i] / 100;
            (own + own * worn / 100, [most_hp(save, slot), 999][i])
        } else {
            (own + dressed[i] + worn + if i < 6 { grid } else { 0 }, 255)
        };
        sum.clamp(1, most) as u32
    }))
}

/// How one of its stats comes about, a line for each step. None if the editor doesn't know all of it.
pub fn explain(save: &Save, slot: usize, stat: usize) -> Option<String> {
    recipe(save, slot, stat).map(|r| r.explain(stat).0)
}

fn recipe(save: &Save, slot: usize, stat: usize) -> Option<Recipe<'static>> {
    let c = record(save, slot);
    let kind = species(save, slot).filter(|_| grid_is_known(save, slot))?;
    let sphere = c.dressphere.get();
    let mut worn = stats::gear_of(c);
    if let Some(&(grid, extra)) = GRID_EXTRA.iter().find(|g| g.0 == c.garment_grid.get() && (2..6).contains(&stat)) {
        worn.push(stats::Gear { name: names::GARMENT_GRIDS.get(usize::from(grid))?, adds: [extra as i16; 10] });
    }
    worn.retain(|g| g.adds[stat] != 0);
    Some(Recipe {
        growth: &kind.growth,
        kind: kind.name,
        level: c.level.into(),
        bonus: stats::bonuses(c)[stat].into(),
        dressphere: names::worn_dressphere(sphere.into())
            .and_then(|name| Some(stats::Gear { name, adds: *DRESSED.get(usize::from(sphere) - 0x5000)? })),
        worn,
        limit: [most_hp(save, slot), 999].get(stat).copied().unwrap_or(255),
    })
}

fn most_hp(save: &Save, slot: usize) -> i64 {
    let breaks = BREAK_HP.iter().any(|&id| knows(save, slot, id));
    if breaks {
        99_999
    } else {
        stats::hp_limit(record(save, slot))
    }
}

/// Whether the stats are what the game would work out.
pub fn agrees(save: &Save, slot: usize) -> bool {
    totals(save, slot) == Some(stats::stored(record(save, slot)))
}

/// Whether it is known what its garment grid adds to its stats.
pub fn grid_is_known(save: &Save, slot: usize) -> bool {
    GRID_EXTRA.iter().any(|g| g.0 == record(save, slot).garment_grid.get())
}

/// Whether the experience belongs to the level, which the game has from 1 to 99.
pub fn level_agrees(save: &Save, slot: usize) -> bool {
    let Some(s) = species(save, slot) else { return true };
    let (level, (now, _)) = (level(save, slot), experience(save, slot));
    (1..=MAX_LEVEL).contains(&level) && now >= s.begin(level) && (level == MAX_LEVEL || now < s.begin(level + 1))
}

/// Store the stats that the game would work out. HP and MP stay within them.
pub fn recalculate(save: &mut Save, slot: usize) -> Result<(), String> {
    let new = totals(save, slot).ok_or("its stats are unknown")?;
    let c = record_mut(save, slot);
    stats::store(c, new);
    c.hp.set(c.hp.get().min(new[0]));
    c.mp.set(c.mp.get().min(new[1]));
    Ok(())
}

/// The chosen abilities that it doesn't know: whether it is an auto-ability, and its place.
pub fn unknown_choices(save: &Save, slot: usize) -> impl Iterator<Item = (bool, usize)> + '_ {
    [false, true].into_iter().flat_map(move |automatic| {
        let all = chosen(save, slot, automatic).into_iter().enumerate();
        all.filter(move |(_, id)| id.is_some_and(|id| !knows(save, slot, id))).map(move |(i, _)| (automatic, i))
    })
}

/// Change something that the stats depend on. They follow if they were right before, and full HP or MP stay full.
fn change(save: &mut Save, slot: usize, f: impl FnOnce(&mut Save)) {
    let agreed = agrees(save, slot);
    let c = record(save, slot);
    let full = [c.hp == c.max_hp, c.mp == c.max_mp];
    f(save);
    let Some(stats) = totals(save, slot).filter(|_| agreed) else { return };
    let c = record_mut(save, slot);
    stats::store(c, stats);
    let keep = |full, now: u32, most: u32| if full { most } else { now.min(most) };
    c.hp.set(keep(full[0], c.hp.get(), c.max_hp.get()));
    c.mp.set(keep(full[1], c.mp.get(), c.max_mp.get()));
}

fn known(save: &Save, slot: usize) -> Result<&'static Species, String> {
    species(save, slot).ok_or_else(|| "there is no creature of a known kind there".into())
}

/// Set the level, with experience that belongs to it.
pub fn set_level(save: &mut Save, slot: usize, level: u32) -> Result<(), String> {
    let s = known(save, slot)?;
    if !(1..=MAX_LEVEL).contains(&level) {
        return Err(format!("the level can be 1 to {MAX_LEVEL}, not {level}"));
    }
    change(save, slot, |save| {
        let c = record_mut(save, slot);
        c.level = level as u8;
        let last = level == MAX_LEVEL;
        let end = if last { u32::MAX } else { s.begin(level + 1) - 1 };
        c.experience.set(c.experience.get().clamp(s.begin(level), end));
        c.next_level_exp.set(if last { 0 } else { end + 1 });
    });
    Ok(())
}

/// Set the experience, with the level that belongs to it.
pub fn set_experience(save: &mut Save, slot: usize, experience: u32) -> Result<(), String> {
    let s = known(save, slot)?;
    record_mut(save, slot).experience.set(experience);
    let level = (1..=MAX_LEVEL).rev().find(|&l| experience >= s.begin(l)).unwrap_or(1);
    set_level(save, slot, level)
}

/// What is added to a stat for good, by its place in `stats::STATS`.
pub fn bonus(save: &Save, slot: usize, stat: usize) -> u32 {
    stats::bonuses(record(save, slot))[stat]
}

/// The highest number for it.
pub fn most_bonus(stat: usize) -> u32 {
    [99_999, 999].get(stat).copied().unwrap_or(255)
}

pub fn set_bonus(save: &mut Save, slot: usize, stat: usize, value: u32) -> Result<(), String> {
    known(save, slot)?;
    if value > most_bonus(stat) {
        return Err(format!("that can be {} at most", most_bonus(stat)));
    }
    change(save, slot, |save| {
        let c = record_mut(save, slot);
        let small = value.min(255) as u8;
        match stat {
            0 => c.hp_bonus.set(value),
            1 => c.mp_bonus.set(value),
            2 => c.strength_bonus = small,
            3 => c.defense_bonus = small,
            4 => c.magic_bonus = small,
            5 => c.magic_defense_bonus = small,
            6 => c.agility_bonus = small,
            7 => c.accuracy_bonus = small,
            8 => c.evasion_bonus = small,
            _ => c.luck_bonus = small,
        }
    });
    Ok(())
}

/// Full HP and MP.
pub fn heal(save: &mut Save, slot: usize) {
    let c = record_mut(save, slot);
    (c.hp, c.mp) = (c.max_hp, c.max_mp);
}

/// The byte and the bit that say whether a creature knows an ability.
fn place(slot: usize, id: u16) -> Option<(usize, usize)> {
    let base = span!(creatures).start + slot * size_of::<Creature>();
    let (at, len, bit) = match id {
        0x3000..0x4000 => (offset_of!(Creature, knows_commands), 0x4A, id - 0x3000),
        0x4000..0x5000 => (offset_of!(Creature, knows_monster_commands), 0x4A, id - 0x4000),
        0x8000.. => (offset_of!(Creature, knows_automatic), 0x20, id - 0x8000),
        _ => return None,
    };
    (usize::from(bit) < len * 8).then_some((base + at, bit.into()))
}

pub fn knows(save: &Save, slot: usize, id: u16) -> bool {
    place(slot, id).is_some_and(|(at, bit)| save.bit(at, bit) == Ok(true))
}

/// Everything it knows, in order of number.
pub fn abilities(save: &Save, slot: usize) -> Vec<u16> {
    let all = (0x3000..0x3250).chain(0x4000..0x4250).chain(0x8000..0x8100);
    all.filter(|&id| knows(save, slot, id)).collect()
}

/// What it has chosen to use. A place can be empty.
pub fn chosen(save: &Save, slot: usize, automatic: bool) -> [Option<u16>; CHOICES] {
    let c = &save.creatures[slot];
    let list = if automatic { &c.automatic } else { &c.commands };
    list.map(|id| Some(id.get()).filter(|&id| id != NONE && id != 0))
}

/// Learn or forget an ability. A new one goes to an empty place among the chosen ones.
pub fn learn(save: &mut Save, slot: usize, id: u16, on: bool) -> Result<(), String> {
    known(save, slot)?;
    let (at, bit) = place(slot, id).ok_or("there is no such ability")?;
    if knows(save, slot, id) == on {
        return Ok(());
    }
    let mut done = Ok(());
    change(save, slot, |save| done = save.set_bit(at, bit, on));
    done?;
    let chosen = chosen(save, slot, is_automatic(id));
    let place = chosen.iter().position(|&c| c == if on { None } else { Some(id) });
    if let Some(place) = place {
        choose(save, slot, place, id, on);
    }
    Ok(())
}

/// Put an ability it knows in one of the four places. It changes places with the one there if it had another.
pub fn set_chosen(save: &mut Save, slot: usize, place: usize, id: u16) -> Result<(), String> {
    if !knows(save, slot, id) || place >= CHOICES {
        return Err("it doesn't know that ability".into());
    }
    let list = chosen(save, slot, is_automatic(id));
    if let Some(before) = list.iter().position(|&c| c == Some(id)) {
        match list[place] {
            Some(other) => choose(save, slot, before, other, true),
            None => choose(save, slot, before, id, false),
        }
    }
    choose(save, slot, place, id, true);
    Ok(())
}

/// Empty one of the four places.
pub fn clear_chosen(save: &mut Save, slot: usize, automatic: bool, place: usize) {
    choose(save, slot, place, if automatic { 0x8000 } else { 0 }, false);
}

fn choose(save: &mut Save, slot: usize, place: usize, id: u16, on: bool) {
    let c = &mut save.creatures[slot];
    let list = if is_automatic(id) { &mut c.automatic } else { &mut c.commands };
    list[place].set(if on { id } else { NONE });
}

/// Learn all that its kind can.
pub fn learn_all(save: &mut Save, slot: usize) -> Result<(), String> {
    let s = known(save, slot)?;
    s.first.iter().chain(s.more).try_for_each(|&id| learn(save, slot, id, true))
}

/// Add a creature like one that was just caught. Returns its place.
pub fn add(save: &mut Save, id: usize, level: u32) -> Result<usize, String> {
    let s = to_add().find(|s| s.id == id).ok_or("there is no such creature")?;
    let slot = (0..SLOTS).find(|&i| !taken(save, i)).ok_or("there is room for eight creatures")?;
    let mut new = save.clone();
    blank(&mut new, slot)?;
    let name = text::encode(s.name);
    let index = name_index(slot);
    new.names[index][..name.len()].copy_from_slice(&name);
    new.default_names[index][..name.len()].copy_from_slice(&name);
    let c = record_mut(&mut new, slot);
    c.party_flags = MEMBER;
    c.dressphere.set(0x5000);
    c.previous_dressphere.set(0x5000);
    for (to, from) in c.affinities.iter_mut().zip(s.types) {
        to.set(from * AFFINITY);
    }
    c.species.set(SPECIES_NUMBERS + s.id as u16);
    c.size = s.size;
    let c = &mut new.creatures[slot];
    c.commands.iter_mut().chain(&mut c.automatic).for_each(|a| a.set(NONE));
    c.habits.iter_mut().for_each(|h| h[0] = NONE as u8);
    c.experiences.fill(0xFF);
    set_level(&mut new, slot, level)?;
    let stats = totals(&new, slot).ok_or("its stats are unknown")?;
    stats::store(record_mut(&mut new, slot), stats);
    heal(&mut new, slot);
    s.first.iter().try_for_each(|&id| learn(&mut new, slot, id, true))?;
    line_up(&mut new, slot, true)?;
    *save = new;
    Ok(slot)
}

/// Zeros for everything about a creature.
fn blank(save: &mut Save, slot: usize) -> Result<(), String> {
    parts(slot).into_iter().try_for_each(|r| save.set(r.start, &vec![0; r.len()]))
}

/// All that belongs to one creature, apart from its place in the order of the party.
pub(crate) fn parts(slot: usize) -> [Range<usize>; 4] {
    let part = |start: usize, i: usize, size: usize| start + i * size..start + (i + 1) * size;
    [
        part(span!(guests).start, FIRST + slot, size_of::<Character>()),
        part(span!(names).start, name_index(slot), 40),
        part(span!(default_names).start, name_index(slot), 40),
        part(span!(creatures).start, slot, size_of::<Creature>()),
    ]
}

/// Put it at the end of the party's order, or take it out.
fn line_up(save: &mut Save, slot: usize, there: bool) -> Result<(), String> {
    let who = FIRST_NUMBER + slot as u8;
    let mut order: Vec<_> = save.extended_party.iter().copied().filter(|&c| c != NOBODY).collect();
    if order.contains(&who) == there {
        return Ok(());
    }
    if there {
        order.push(who);
    } else {
        order.retain(|&c| c != who);
    }
    if order.len() > save.extended_party.len() {
        return Err("the party has no more room".into());
    }
    save.extended_party.fill(NOBODY);
    save.extended_party[..order.len()].copy_from_slice(&order);
    Ok(())
}

/// Make a creature the same in `to` as in `from`, or leave the place empty as there.
pub(crate) fn copy(from: &Save, to: &mut Save, slot: usize) -> Result<(), String> {
    for r in parts(slot) {
        to.set(r.start, from.get(r.start, r.len())?)?;
    }
    line_up(to, slot, taken(from, slot))
}

/// The bytes that `lines` looks at.
pub(crate) fn explained(old: &Save, new: &Save) -> Vec<Range<usize>> {
    let mut out = vec![span!(extended_party)];
    for slot in 0..SLOTS {
        let [record, _, _, own] = parts(slot);
        match (number(old, slot), number(new, slot)) {
            (None, None) => {}
            (a, b) if a != b => out.extend(parts(slot)),
            _ => {
                let at = |from: usize, to: usize| record.start + from..record.start + to;
                out.extend([
                    at(offset_of!(Character, hp_bonus), offset_of!(Character, command)),
                    at(offset_of!(Character, species), offset_of!(Character, species) + 2),
                    own.start..own.start + offset_of!(Creature, habits),
                ]);
            }
        }
    }
    out
}

/// What differs between two saves, in words, with the slot that it is about. Names have lines of their own elsewhere.
pub fn lines(old: &Save, new: &Save) -> Vec<(Ordering, String, Option<usize>)> {
    let mut out = Vec::new();
    for slot in 0..SLOTS {
        let title = |s: &Save| match number(s, slot) {
            None => "none".to_owned(),
            Some(n) => {
                let kind = species(s, slot).map_or_else(|| format!("kind {n:#06X}"), |s| s.name.to_owned());
                format!("{kind}, level {}", record(s, slot).level)
            }
        };
        let (a, b) = (number(old, slot), number(new, slot));
        if a != b {
            let sign = b.is_some().cmp(&a.is_some());
            out.push((sign, format!("Creature {}: {} to {}", slot + 1, title(old), title(new)), Some(slot)));
        } else if a.is_some() {
            let who = format!("Creature {}, {}", slot + 1, name(new, slot));
            let same = same_kind(old, new, slot);
            out.extend(same.into_iter().map(|(sign, text)| (sign, format!("{who}: {text}"), Some(slot))));
        }
    }
    if old.extended_party != new.extended_party {
        let names = |s: &Save| {
            let who = |&c: &u8| match c {
                0..3 => crate::fields::CHARACTERS[usize::from(c)].to_owned(),
                FIRST_NUMBER..=22 => name(s, usize::from(c - FIRST_NUMBER)),
                _ => format!("character {c}"),
            };
            s.extended_party.iter().filter(|&&c| c != NOBODY).map(who).collect::<Vec<_>>().join(", ")
        };
        out.push((Ordering::Equal, format!("Order of the party: {}", names(new)), None));
    }
    out
}

fn same_kind(old: &Save, new: &Save, slot: usize) -> Vec<(Ordering, String)> {
    let mut out = Vec::new();
    let (a, b) = (record(old, slot), record(new, slot));
    let mut number = |what: &str, a: u32, b: u32| {
        if a != b {
            out.push((b.cmp(&a), format!("{what} {a} to {b}")));
        }
    };
    number("level", a.level.into(), b.level.into());
    number("experience", a.experience.get(), b.experience.get());
    number("experience for the next level", a.next_level_exp.get(), b.next_level_exp.get());
    number("HP", a.hp.get(), b.hp.get());
    number("MP", a.mp.get(), b.mp.get());
    for (i, (a, b)) in stats::stored(a).into_iter().zip(stats::stored(b)).enumerate() {
        number(STAT_NAMES[i], a, b);
    }
    for (i, (a, b)) in stats::bonuses(a).into_iter().zip(stats::bonuses(b)).enumerate() {
        number(&format!("{} added for good", STAT_NAMES[i]), a, b);
    }
    number("party flags", a.party_flags.into(), b.party_flags.into());
    let worn = |c: &Character| [c.dressphere, c.garment_grid, c.accessory_1, c.accessory_2].map(|id| id.get());
    for (i, (a, b)) in worn(a).into_iter().zip(worn(b)).enumerate() {
        if a != b {
            out.push((Ordering::Equal, format!("{} to {}", gear_name(i, a), gear_name(i, b))));
        }
    }
    let (a, b) = (&old.creatures[slot], &new.creatures[slot]);
    for id in (0x3000..0x3250).chain(0x4000..0x4250).chain(0x8000..0x8100) {
        let (a, b) = (knows(old, slot, id), knows(new, slot, id));
        if a != b {
            out.push((b.cmp(&a), format!("{} {}", ability_name(id), if b { "learned" } else { "forgotten" })));
        }
    }
    if (a.commands, a.automatic) != (b.commands, b.automatic) {
        let both = b.commands.iter().chain(&b.automatic).map(|id| id.get()).filter(|&id| id != NONE && id != 0);
        out.push((Ordering::Equal, format!("uses {}", both.map(ability_name).collect::<Vec<_>>().join(", "))));
    }
    out
}

/// The names of `stats::STATS`.
pub const STAT_NAMES: [&str; 10] = [
    "Maximum HP",
    "Maximum MP",
    "Strength",
    "Defense",
    "Magic",
    "Magic Defense",
    "Agility",
    "Accuracy",
    "Evasion",
    "Luck",
];

/// The name of what it wears: 0 for the dressphere, 1 for the garment grid, 2 and 3 for the accessories.
fn gear_name(which: usize, id: u16) -> String {
    let i = usize::from(id);
    let name = match which {
        0 if id == 0x5000 => Some("no dressphere"),
        0 => names::worn_dressphere(id.into()),
        1 => names::GARMENT_GRIDS.get(i).copied(),
        _ if id == 0 => Some("no accessory"),
        _ => i.checked_sub(0x9000).and_then(|i| names::ACCESSORIES.get(i)).copied(),
    };
    name.map_or_else(|| format!("{id:#06X}"), str::to_owned)
}

/// What it wears, in words.
pub fn worn(save: &Save, slot: usize) -> Vec<String> {
    let c = record(save, slot);
    let ids = [c.dressphere, c.garment_grid, c.accessory_1, c.accessory_2].map(|id| id.get());
    let some = ids.into_iter().enumerate().filter(|&(i, id)| id != if i == 0 { 0x5000 } else { 0 });
    some.map(|(i, id)| gear_name(i, id)).collect()
}

#[cfg(test)]
mod tests;
