//! Where the stats of Yuna, Rikku and Paine come from. The save has their totals, maximum HP and MP included, but the
//! game works them out from level, dressphere, accessories and garment grid. Only current HP and MP stand on their own.
//!
//! The formula was fitted to the game's own tables (`data`). It gives all ten stats in 292 of the 304 different states that
//! the girls are in across the 180 saves that ship with the game and one played to level 88. The other 12 are in saves where
//! the developers set a level of 96 or more and the totals are still those of a lower one.

mod data;

use crate::abilities;
use crate::about::Recipe;
use crate::fields::{self, Value, CHARACTERS};
use crate::inventory::{Bag, ACCESSORIES};
use crate::layout::Character;
use crate::names;
use crate::save::Save;

/// The fields with the totals, without the character's name, in the order used here.
pub const STATS: [&str; 10] =
    ["max_hp", "max_mp", "strength", "defense", "magic", "magic_defense", "agility", "accuracy", "evasion", "luck"];
/// The fields with what is added for good, in the same order. They are 0 unless someone cheated.
pub const BONUSES: [&str; 10] = [
    "hp_bonus",
    "mp_bonus",
    "strength_bonus",
    "defense_bonus",
    "magic_bonus",
    "magic_defense_bonus",
    "agility_bonus",
    "accuracy_bonus",
    "evasion_bonus",
    "luck_bonus",
];
pub const MAX_LEVEL: u32 = 99;

/// One dressphere's numbers for `Growth::at`.
#[derive(Debug)]
pub struct Growth {
    pub(crate) hp: [u8; 3],
    pub(crate) mp: [u8; 3],
    pub(crate) rest: [[u8; 5]; 8],
}

impl Growth {
    /// The stats at a level, before anything is added.
    pub(crate) fn at(&self, level: i64) -> [i64; 10] {
        // The tables have a 0 where a term is left out.
        let div = |a: i64, b: i64| if b == 0 { 0 } else { a / b };
        let square = level * level;
        let [a, b, c] = self.hp.map(i64::from);
        let hp = level * a - div(square * 10, b) + c;
        let [a, b, c] = self.mp.map(i64::from);
        let mp = level * a / 10 - div(square, b) + c;
        std::array::from_fn(|i| match i {
            0 => hp,
            1 => mp,
            _ => {
                let [a, b, c, d, e] = self.rest[i - 2].map(i64::from);
                level * a / 10 + div(level, b) + c - div(square, 16 * d * e)
            }
        })
    }
}

impl Growth {
    /// `at` for one stat, as a calculation that one can follow. Every division in it is rounded down.
    pub(crate) fn formula(&self, level: i64, stat: usize) -> String {
        // A number, and what is done with the level.
        let (up, down, plus, minus) = match stat {
            0 | 1 => {
                let [a, b, c] = if stat == 0 { self.hp } else { self.mp }.map(i64::from);
                let up = if stat == 0 { format!("{level} × {a}") } else { format!("{level} × {a} ÷ 10") };
                let times = if stat == 0 { " × 10" } else { "" };
                (up, 0, c, (b != 0).then(|| format!("{level} × {level}{times} ÷ {b}")))
            }
            _ => {
                let [a, b, c, d, e] = self.rest[stat - 2].map(i64::from);
                let by = 16 * d * e;
                (format!("{level} × {a} ÷ 10"), b, c, (by != 0).then(|| format!("{level} × {level} ÷ {by}")))
            }
        };
        let mut text = up;
        if down != 0 {
            text += &format!(" + {level} ÷ {down}");
        }
        if plus != 0 {
            text += &format!(" + {plus}");
        }
        minus.map(|m| text.clone() + " − " + &m).unwrap_or(text)
    }
}

/// The stats that a dressphere gives at a level, in the order of `STATS`, without gear.
pub(crate) fn at_level(dressphere: usize, level: u8) -> Option<[u32; 10]> {
    Some(data::GROWTH.get(dressphere)?.at(level.into()).map(|n| n.max(1) as u32))
}

/// The stats of a part of a special dressphere, as character 3 to 8 counted from 0. It has the level of its girl. The first six
/// stats are 24% higher than the tables say, in all 1,056 records of saves that weren't made for tests. That Double HP doubles is
/// from its name. Triple HP is seen.
fn part_stats(save: &Save, character: usize) -> Option<[u32; 10]> {
    let sphere = *abilities::PARTS.get(character.checked_sub(3)?)?;
    let level = save.party.get(abilities::owner(character))?.level;
    let knows = |name: &str| {
        let mut lessons = abilities::LESSONS[sphere].iter().map(|l| l.ability);
        lessons.any(|id| abilities::need_name(id) == name && abilities::learned(save, character, id))
    };
    let times = [("Triple HP", 3), ("Double HP", 2)].iter().find(|t| knows(t.0)).map_or(1, |t| t.1);
    let most = if knows("Break HP Limit") { 99_999 } else { 9_999 };
    let mut out = at_level(sphere, level)?;
    for (i, stat) in out.iter_mut().enumerate() {
        *stat = match i {
            0 => (*stat * 124 / 100 * times).min(most),
            1 => (*stat * 124 / 100).min(999),
            2..=5 => (*stat * 124 / 100).min(255),
            _ => (*stat).min(255),
        };
    }
    Some(out)
}

/// Whether a part of a special dressphere has the stats that the game works out. False for anyone else.
pub(crate) fn part_agrees(save: &Save, character: usize) -> bool {
    part_stats(save, character).is_some_and(|s| {
        let c = &save.guests[character - 3];
        stored(c) == s && c.level == save.party[abilities::owner(character)].level
    })
}

/// Give a part of a special dressphere the level of its girl and the stats that go with it.
pub(crate) fn settle_part(save: &mut Save, character: usize) {
    let Some(stats) = part_stats(save, character) else { return };
    let level = save.party[abilities::owner(character)].level;
    let c = &mut save.guests[character - 3];
    store(c, stats);
    c.level = level;
    (c.hp, c.mp) = (c.max_hp, c.max_mp);
}

/// Give one of the other characters these stats.
pub(crate) fn store(c: &mut Character, stats: [u32; 10]) {
    c.max_hp.set(stats[0]);
    c.max_mp.set(stats[1]);
    let small = [
        &mut c.strength,
        &mut c.defense,
        &mut c.magic,
        &mut c.magic_defense,
        &mut c.agility,
        &mut c.accuracy,
        &mut c.evasion,
        &mut c.luck,
    ];
    for (stat, value) in small.into_iter().zip(&stats[2..]) {
        *stat = *value as u8;
    }
}

/// How one stat is made up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts {
    /// From level and dressphere.
    pub level: i64,
    /// From accessories and garment grid.
    pub gear: i64,
    pub bonus: u32,
    /// The sum, within the game's limits.
    pub total: u32,
    /// The total in the save. The game's own saves always have the same as `total`.
    pub stored: u32,
}

/// Something worn that changes stats: its name and what it adds, in percent for HP and MP.
pub struct Gear {
    pub name: &'static str,
    pub adds: [i16; 10],
}

/// The index of a worn accessory in `names::ACCESSORIES`. 0 in the save is none.
pub(crate) fn accessory_index(id: u16) -> Option<usize> {
    (id as usize).checked_sub(0x9000).filter(|&i| i < data::ACCESSORIES.len())
}

/// The accessories and the garment grid, if they change any stat.
pub fn gear(save: &Save, who: usize) -> Vec<Gear> {
    gear_of(&save.party[who])
}

pub(crate) fn gear_of(c: &Character) -> Vec<Gear> {
    let worn = [c.accessory_1.get(), c.accessory_2.get()].into_iter().filter_map(accessory_index);
    let mut out: Vec<_> = worn.map(|i| Gear { name: names::ACCESSORIES[i], adds: data::ACCESSORIES[i] }).collect();
    let grid = data::GARMENT_GRIDS.iter().find(|(i, _)| *i == c.garment_grid.get() as usize);
    out.extend(grid.map(|&(i, adds)| Gear { name: names::GARMENT_GRIDS[i], adds }));
    out.retain(|g| g.adds != [0; 10]);
    out
}

pub(crate) fn stored(c: &Character) -> [u32; 10] {
    let small =
        [c.strength, c.defense, c.magic, c.magic_defense, c.agility, c.accuracy, c.evasion, c.luck].map(u32::from);
    std::array::from_fn(|i| match i {
        0 => c.max_hp.get(),
        1 => c.max_mp.get(),
        _ => small[i - 2],
    })
}

pub(crate) fn bonuses(c: &Character) -> [u32; 10] {
    let small = [
        c.strength_bonus,
        c.defense_bonus,
        c.magic_bonus,
        c.magic_defense_bonus,
        c.agility_bonus,
        c.accuracy_bonus,
        c.evasion_bonus,
        c.luck_bonus,
    ];
    std::array::from_fn(|i| match i {
        0 => c.hp_bonus.get(),
        1 => c.mp_bonus.get(),
        _ => small[i - 2].into(),
    })
}

/// The highest maximum HP the game allows with what the character wears.
pub(crate) fn hp_limit(c: &Character) -> i64 {
    let worn = [c.accessory_1.get(), c.accessory_2.get()].map(accessory_index);
    let grid = data::BREAK_HP_GRIDS.contains(&(c.garment_grid.get() as usize));
    if grid || worn.contains(&Some(data::BREAK_HP_ACCESSORY)) {
        99_999
    } else {
        9_999
    }
}

/// How the stats of Yuna, Rikku or Paine (0 to 2) are made up, in the order of `STATS`. None if the dressphere is unknown.
pub fn parts(save: &Save, who: usize) -> Option<[Parts; 10]> {
    let c = save.party.get(who)?;
    let job = (c.dressphere.get() as usize).checked_sub(0x5000).filter(|&i| i > 0)?;
    let base = data::GROWTH.get(job)?.at(c.level.into());
    let (stored, bonuses, gear) = (stored(c), bonuses(c), gear(save, who));
    Some(std::array::from_fn(|i| {
        let adds: i64 = gear.iter().map(|g| i64::from(g.adds[i])).sum();
        // Creatures get their percent of what was added for good too, in the game's own saves. No save shows it for the girls.
        let gear = if i < 2 { (base[i] + i64::from(bonuses[i])) * adds / 100 } else { adds };
        let limit = [hp_limit(c), 999].get(i).copied().unwrap_or(255);
        // A stat that gear takes below 1 stays at 1, as seen for Magic and Magic Defense.
        let total = (base[i] + gear + i64::from(bonuses[i])).clamp(1, limit) as u32;
        Parts { level: base[i], gear, bonus: bonuses[i], total, stored: stored[i] }
    }))
}

/// How one of the totals comes about, a line for each step, with the numbers of this save.
pub fn explain(save: &Save, who: usize, stat: usize) -> Option<String> {
    recipe(save, who, stat).map(|r| r.explain(stat).0)
}

fn recipe(save: &Save, who: usize, stat: usize) -> Option<Recipe<'static>> {
    let c = save.party.get(who)?;
    let sphere = c.dressphere.get();
    let job = usize::from(sphere).checked_sub(0x5000).filter(|&i| i > 0)?;
    Some(Recipe {
        growth: data::GROWTH.get(job)?,
        kind: names::worn_dressphere(sphere.into())?,
        level: c.level.into(),
        bonus: bonuses(c)[stat].into(),
        dressphere: None,
        worn: gear(save, who),
        limit: [hp_limit(c), 999].get(stat).copied().unwrap_or(255),
    })
}

/// What an accessory adds: percent for HP and MP, points for the rest.
pub(crate) fn accessory_adds(index: usize) -> Option<[i16; 10]> {
    data::ACCESSORIES.get(index).copied()
}

/// Whether the totals in the save are what the game would work out.
pub fn agree(save: &Save, who: usize) -> bool {
    parts(save, who).is_some_and(|p| p.iter().all(|p| p.total == p.stored))
}

fn write(save: &mut Save, who: usize, name: &str, value: u32) -> Result<(), String> {
    fields::find(&format!("{}_{name}", CHARACTERS[who].to_lowercase()))?.write(save, Value::Int(value))
}

/// Store the totals the game would work out. Current HP and MP come down to the new maximum if they are above it.
pub fn recalculate(save: &mut Save, who: usize) -> Result<(), String> {
    let parts = parts(save, who).ok_or("the dressphere is unknown")?;
    for (name, p) in STATS.iter().zip(parts) {
        write(save, who, name, p.total)?;
    }
    let c = &mut save.party[who];
    c.hp.set(c.hp.get().min(c.max_hp.get()));
    c.mp.set(c.mp.get().min(c.max_mp.get()));
    Ok(())
}

/// Change something that the totals depend on. They follow if they were right before, and full HP or MP stay full.
fn change(save: &mut Save, who: usize, f: impl FnOnce(&mut Save) -> Result<(), String>) -> Result<(), String> {
    let agreed = agree(save, who);
    let c = &save.party[who];
    let full = [c.hp == c.max_hp, c.mp == c.max_mp];
    f(save)?;
    if agreed && parts(save, who).is_some() {
        recalculate(save, who)?;
        let c = &mut save.party[who];
        if full[0] {
            c.hp = c.max_hp;
        }
        if full[1] {
            c.mp = c.max_mp;
        }
    }
    Ok(())
}

/// The experience at which a level ends. Checked against the game's own saves, as the stats are.
fn level_end(who: usize, level: u32) -> u32 {
    level_curve([[14, 20], [13, 14], [12, 30]][who], level)
}

/// The same for anyone, by two numbers from the game's tables.
pub(crate) fn level_curve([a, b]: [u32; 2], level: u32) -> u32 {
    level * level * (a * (level + 1) + b) / 10
}

/// Whether the experience belongs to the level, and the end of the level is right.
pub fn level_agrees(save: &Save, who: usize) -> bool {
    let c = &save.party[who];
    let (level, experience) = (u32::from(c.level), c.experience.get());
    if !(1..=MAX_LEVEL).contains(&level) {
        return false;
    }
    let end = if level == MAX_LEVEL { 0 } else { level_end(who, level) };
    (level == 1 || experience >= level_end(who, level - 1))
        && (level == MAX_LEVEL || experience < end)
        && c.next_level_exp.get() == end
}

/// The level of Yuna, Rikku or Paine (0 to 2).
pub fn level(save: &Save, who: usize) -> u32 {
    save.party[who].level.into()
}

/// Set the level, with experience that belongs to it.
pub fn set_level(save: &mut Save, who: usize, level: u32) -> Result<(), String> {
    if !(1..=MAX_LEVEL).contains(&level) {
        return Err(format!("the level can be 1 to {MAX_LEVEL}, not {level}"));
    }
    let start = if level == 1 { 0 } else { level_end(who, level - 1) };
    let end = if level == MAX_LEVEL { u32::MAX } else { level_end(who, level) - 1 };
    let parts: Vec<_> = (3..abilities::LEARNERS).filter(|&c| abilities::owner(c) == who).collect();
    let agreed: Vec<_> = parts.into_iter().filter(|&c| part_agrees(save, c)).collect();
    change(save, who, |save| {
        write(save, who, "level", level)?;
        write(save, who, "experience", save.party[who].experience.get().clamp(start, end))?;
        // The game has 0 here at the last level.
        write(save, who, "next_level_exp", if level == MAX_LEVEL { 0 } else { end + 1 })
    })?;
    agreed.into_iter().for_each(|c| settle_part(save, c));
    Ok(())
}

/// Set the experience, with the level that belongs to it.
pub fn set_experience(save: &mut Save, who: usize, experience: u32) -> Result<(), String> {
    write(save, who, "experience", experience)?;
    let level = (1..MAX_LEVEL).find(|&l| experience < level_end(who, l)).unwrap_or(MAX_LEVEL);
    set_level(save, who, level)
}

/// Dress the character in dressphere `0x5000` and up.
pub fn set_dressphere(save: &mut Save, who: usize, id: u32) -> Result<(), String> {
    change(save, who, |save| write(save, who, "dressphere", id))?;
    // The game has the same number in both outside of battle, in all 183 saves looked at.
    let c = &mut save.party[who];
    c.previous_dressphere = c.dressphere;
    crate::garment_grids::stand_right(save, who);
    Ok(())
}

/// Put on a garment grid, by its index in `names::GARMENT_GRIDS`.
pub fn set_garment_grid(save: &mut Save, who: usize, grid: usize) -> Result<(), String> {
    change(save, who, |save| write(save, who, "garment_grid", grid as u32))?;
    crate::garment_grids::stand_right(save, who);
    Ok(())
}

/// The accessory slots, 0 or 1, with a number that is no accessory.
pub fn unknown_accessories(save: &Save, who: usize) -> impl Iterator<Item = usize> {
    let c = &save.party[who];
    let worn = [c.accessory_1.get(), c.accessory_2.get()];
    (0..2).filter(move |&slot| worn[slot] != 0 && accessory_index(worn[slot]).is_none())
}

/// Empty those slots. An unknown accessory adds nothing to the stats.
pub fn take_off_unknown(save: &mut Save, who: usize) {
    for slot in unknown_accessories(save, who) {
        let c = &mut save.party[who];
        [&mut c.accessory_1, &mut c.accessory_2][slot].set(0);
    }
}

/// Set what is added to a stat for good, by its index in `BONUSES`.
pub fn set_bonus(save: &mut Save, who: usize, stat: usize, value: u32) -> Result<(), String> {
    change(save, who, |save| write(save, who, BONUSES[stat], value))
}

/// What is worn in accessory slot 0 or 1, by its index in `names::ACCESSORIES`.
pub fn accessory(save: &Save, who: usize, slot: usize) -> Option<usize> {
    let c = &save.party[who];
    accessory_index([c.accessory_1.get(), c.accessory_2.get()][slot])
}

/// Take one accessory out of the bag and put another back.
pub(crate) fn swap_in_bag(save: &mut Save, back: Option<usize>, out: Option<usize>) -> Result<(), String> {
    let bag: &Bag = &ACCESSORIES;
    let owned = |save: &Save, i: usize| bag.list(save).map(|l| l.iter().find(|e| e.0 == i).map_or(0, |e| e.1));
    if let Some(i) = out {
        let count = owned(save, i)?.checked_sub(1).ok_or("the party has none to spare")?;
        bag.set(save, i, count)?;
    }
    if let Some(i) = back {
        let count = owned(save, i)?;
        bag.set(save, i, (count + 1).min(99))?;
    }
    Ok(())
}

/// Put on an accessory that the party has to spare, or none. The bag doesn't count what is worn, so the old one goes
/// back there and the new one leaves it.
pub fn set_accessory(save: &mut Save, who: usize, slot: usize, index: Option<usize>) -> Result<(), String> {
    let old = accessory(save, who, slot);
    if old == index {
        return Ok(());
    }
    let mut new = save.clone();
    swap_in_bag(&mut new, old, index)?;
    let name = ["accessory_1", "accessory_2"][slot];
    change(&mut new, who, |save| write(save, who, name, index.map_or(0, |i| 0x9000 + i as u32)))?;
    *save = new;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};

    fn totals(save: &Save, who: usize) -> [u32; 10] {
        parts(save, who).unwrap().map(|p| p.total)
    }

    #[test]
    fn the_parts_of_special_dresspheres_go_up_with_their_girl() {
        for mut save in [crate::fixtures::pc(), crate::fixtures::switch()] {
            assert!((3..9).all(|c| part_agrees(&save, c)));
            set_level(&mut save, 1, 40).unwrap();
            assert!((3..9).all(|c| part_agrees(&save, c)));
            assert_eq!([2, 3].map(|g| save.guests[g].level), [40, 40]);
        }
    }

    #[test]
    fn the_formula_gives_the_stats_in_the_sample_saves() {
        for save in [pc(), switch()] {
            for who in 0..3 {
                assert_eq!(totals(&save, who), stored(&save.party[who]), "{}", CHARACTERS[who]);
                let c = &save.party[who];
                assert_eq!(level_end(who, c.level.into()), c.next_level_exp.get());
            }
        }
    }

    /// Values from the game's own saves, with gear and at higher levels: level, dressphere, garment grid, accessories, totals.
    #[test]
    #[rustfmt::skip]
    fn the_formula_gives_the_stats_of_later_saves() {
        let cases = [
            (0, 32, 0x500A, 0x03, 0x902A, 0x9001, [1279, 160, 25, 12, 103, 139, 51, 99, 5, 10]),
            (1, 41, 0x501E, 0x03, 0x900C, 0x9001, [2791, 186, 98, 82, 109, 58, 58, 102, 15, 13]),
            (2, 60, 0x5007, 0x03, 0x9009, 0x9001, [5198, 92, 171, 28, 17, 4, 64, 106, 17, 14]),
            (2, 40, 0x5006, 0x03, 0x9008, 0x9018, [2402, 203, 144, 131, 82, 86, 38, 102, 2, 10]),
        ];
        for (who, level, dressphere, grid, a, b, want) in cases {
            let mut s = pc();
            let c = &mut s.party[who];
            c.level = level;
            c.dressphere.set(dressphere);
            c.garment_grid.set(grid);
            c.accessory_1.set(a);
            c.accessory_2.set(b);
            assert_eq!(totals(&s, who), want);
        }
    }

    #[test]
    fn limits() {
        let mut s = pc();
        s.party[0].hp_bonus.set(99_999);
        s.party[0].mp_bonus.set(99_999);
        s.party[0].luck_bonus = 255;
        // Bloodlust takes 50 from Magic.
        s.party[0].accessory_1.set(0x9030);
        let t = totals(&s, 0);
        assert_eq!((t[0], t[1], t[4], t[9]), (9_999, 999, 1, 255));
        // Its 40% less HP and MP count for the bonus too.
        s.party[0].accessory_2.set(0x907E);
        assert!((60_000..61_000).contains(&totals(&s, 0)[0]));
        s.party[0].accessory_1.set(0);
        assert_eq!(totals(&s, 0)[0], 99_999);
    }

    /// What a formula such as `12 × 40 ÷ 10 + 12 ÷ 3 + 5 − 12 × 12 ÷ 80` comes to, with each division rounded down.
    fn worked_out(formula: &str) -> i64 {
        let mut sum = 0;
        let mut sign = 1;
        for part in formula.replace(" + ", "|+").replace(" − ", "|−").split('|') {
            let part = match part.chars().next() {
                Some(c @ ('+' | '−')) => {
                    sign = if c == '+' { 1 } else { -1 };
                    &part[c.len_utf8()..]
                }
                _ => part,
            };
            let mut words = part.split(' ');
            let mut value: i64 = words.next().unwrap().parse().unwrap();
            while let (Some(by), Some(n)) = (words.next(), words.next()) {
                let n: i64 = n.parse().unwrap();
                value = if by == "×" { value * n } else { value / n };
            }
            sum += sign * value;
        }
        sum
    }

    #[test]
    fn the_formula_in_words_is_the_one_that_counts() {
        for growth in &data::GROWTH {
            for level in 1..=99 {
                let stats = growth.at(level);
                for (i, n) in stats.into_iter().enumerate() {
                    let text = growth.formula(level, i);
                    assert_eq!(worked_out(&text), n, "{text}");
                }
            }
        }
    }

    #[test]
    fn explanations_end_at_the_total() {
        let mut s = pc();
        let lines = explain(&s, 0, 2).unwrap();
        assert!(lines.starts_with(&format!("Level {} as ", s.party[0].level)), "{lines}");
        // Bloodlust with Crystal Bangle, then with Iron Duke, and something added for good.
        for accessories in [[0x9000, 0], [0x9030, 0x9003], [0x9030, 0x907C], [0x907E, 0x907C]] {
            s.party[0].accessory_1.set(accessories[0]);
            s.party[0].accessory_2.set(accessories[1]);
            for bonus in [0, 200] {
                for (i, level) in (0..10).flat_map(|i| [(i, 1), (i, 99)]) {
                    write(&mut s, 0, BONUSES[i], bonus).unwrap();
                    s.party[0].level = level;
                    let (text, total) = recipe(&s, 0, i).unwrap().explain(i);
                    assert_eq!(total, i64::from(totals(&s, 0)[i]), "{text}");
                    assert!(text.contains(&crate::about::grouped(total as u32)), "{text}");
                }
            }
        }
        s.party[0].accessory_1.set(0x9000);
        s.party[0].accessory_2.set(0x9003);
        write(&mut s, 0, "hp_bonus", 0).unwrap();
        let text = explain(&s, 0, 0).unwrap();
        assert!(text.contains("\nIron Bangle +20%, Crystal Bangle +100%: 120% of "), "{text}");
        assert!(text.ends_with(&format!("\nTotal: {}", crate::about::grouped(totals(&s, 0)[0]))), "{text}");
        write(&mut s, 0, "hp_bonus", 9_000).unwrap();
        let text = explain(&s, 0, 0).unwrap();
        assert!(text.contains("\nAdded for good: +9,000\n") && text.ends_with("over the limit of 9,999"), "{text}");
    }

    #[test]
    fn totals_follow_the_level() {
        let mut s = pc();
        s.party[1].mp.set(1);
        set_level(&mut s, 1, 24).unwrap();
        let c = &s.party[1];
        assert!(agree(&s, 1) && c.max_hp.get() > 1000);
        assert_eq!((c.hp, c.mp.get(), s.shown_level[1]), (c.max_hp, 1, 24));
        assert_eq!((c.experience.get(), c.next_level_exp.get()), (17_245, 19_526));
        set_level(&mut s, 1, 99).unwrap();
        assert_eq!(s.party[1].next_level_exp.get(), 0);
        set_level(&mut s, 1, 1).unwrap();
        assert!(s.party[1].experience < s.party[1].next_level_exp);
        assert!(set_level(&mut s, 1, 0).is_err() && set_level(&mut s, 1, 100).is_err());
    }

    #[test]
    fn the_level_follows_experience() {
        let mut s = pc();
        for (experience, level) in [(17_244, 23), (17_245, 24), (19_525, 24), (0, 1), (u32::MAX, 99)] {
            set_experience(&mut s, 1, experience).unwrap();
            assert_eq!((u32::from(s.party[1].level), s.party[1].experience.get()), (level, experience));
        }
    }

    #[test]
    fn totals_that_were_changed_by_hand_are_kept() {
        let mut s = pc();
        s.party[0].max_hp.set(5000);
        set_level(&mut s, 0, 50).unwrap();
        assert_eq!(s.party[0].max_hp.get(), 5000);
        recalculate(&mut s, 0).unwrap();
        assert!(agree(&s, 0));
    }

    #[test]
    fn accessories_move_between_bag_and_character() {
        let mut s = pc();
        for c in &mut s.party {
            c.accessory_1.set(0);
        }
        recalculate(&mut s, 0).unwrap();
        ACCESSORIES.set(&mut s, 3, 1).unwrap();
        let (bare, before) = (s.party[0].max_hp.get(), s.clone());
        set_accessory(&mut s, 0, 0, Some(3)).unwrap();
        // The Crystal Bangle doubles HP.
        assert_eq!((s.party[0].max_hp.get(), accessory(&s, 0, 0)), (2 * bare, Some(3)));
        assert_eq!(ACCESSORIES.list(&s).unwrap().iter().filter(|e| e.0 == 3).count(), 0);
        assert!(set_accessory(&mut s, 1, 0, Some(3)).is_err());
        set_accessory(&mut s, 0, 0, None).unwrap();
        assert!(s == before);
    }

    #[test]
    fn an_unknown_dressphere_has_no_parts() {
        let mut s = pc();
        for id in [0, 0x5000, 0x5020, 0xFFFF] {
            s.party[0].dressphere.set(id);
            assert!(parts(&s, 0).is_none());
        }
        assert!(recalculate(&mut s, 0).is_err());
    }
}
