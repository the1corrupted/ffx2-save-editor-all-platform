//! Auto-Build: bring a party up to what it would have at a point of the story. It only ever adds.
//!
//! How much there is to have comes from one playthrough of the developers: levels, ability points, gil, items, dresspheres,
//! garment grids and the accessories they wore. Where the ability points go follows the advice of guides, see `ORDER` and
//! `FIRST`. The developers had most of them on the same dresspheres.

mod data;

use crate::abilities::{self, ABILITIES, LESSONS};
use crate::fields;
use crate::garment_grids;
use crate::inventory::{self, ACCESSORIES};
use crate::names;
use crate::save::Save;
use crate::stats;
use crate::story::points::{at, Point};

/// What is topped up, by its index in `names::ITEMS`: healing, cures and the curtains. Elixir, Megalixir and Turbo Ether are too
/// rare to hand out.
pub const ITEMS: [usize; 16] = [0, 1, 2, 3, 4, 6, 7, 10, 11, 12, 13, 14, 15, 49, 50, 51];

/// The dresspheres that Yuna, Rikku and Paine learn from first, by their numbers. After these comes whatever else they have.
///
/// Guides want a healer, someone who opens and steals, and someone who hits all enemies: White Mage, Thief and Dark Knight.
/// Alchemist and Berserker rank high as well (<https://www.fandomspot.com/ffx2-best-dresspheres/>,
/// <https://gamerguides.com/ffx2/guide/walkthrough/chapter-5/the-final-bosses>).
const ORDER: [&[usize]; 3] = [&[10, 8, 2, 7], &[11, 3, 9, 5, 29], &[4, 6, 7]];

/// The abilities of a dressphere to learn first, as the guides praise them. The cheapest come after these.
const FIRST: &[(usize, &[&str])] = &[
    (3, &["Potion", "Hi-Potion", "Mega-Potion"]),
    (4, &["Armor Break", "Magic Break", "Mental Break"]),
    (6, &["Charon", "Black Sky"]),
    (7, &["Cripple", "Counterattack"]),
    (9, &["Fira", "Blizzara", "Thundara", "Watera", "MP Absorb"]),
    (10, &["Cura", "Esuna", "Life", "Curaga", "Dispel"]),
    (11, &["First Strike", "Soul Swipe", "Steal Will"]),
];

/// What the developers had at a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    pub levels: [u8; 3],
    /// Ability points earned, without those that a game starts with.
    pub points: [u16; 3],
    pub gil: u32,
    /// Minutes.
    pub play_time: u16,
    /// How many of each of `ITEMS`.
    pub items: [u8; ITEMS.len()],
    worn: [[u8; 2]; 3],
}

pub fn goal(point: &Point) -> Goal {
    let n = point.number;
    Goal {
        levels: at(data::LEVELS, n).unwrap_or([1; 3]),
        points: at(data::POINTS, n).unwrap_or_default(),
        gil: at(data::GIL, n).unwrap_or_default(),
        play_time: at(data::PLAY_TIME, n).unwrap_or_default(),
        items: at(data::ITEM_COUNTS, n).unwrap_or_default(),
        worn: at(data::WORN, n).unwrap_or([[NONE; 2]; 3]),
    }
}

/// No accessory in `data::WORN`.
const NONE: u8 = 255;

/// What `apply` has added.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Added {
    /// The levels of Yuna, Rikku and Paine before and after, where they went up.
    pub levels: [Option<(u8, u8)>; 3],
    /// Ability points, and the abilities that they completed.
    pub points: [u32; 3],
    pub learned: [Vec<&'static str>; 3],
    pub gil: u32,
    /// Items by their index in `names::ITEMS`, with how many.
    pub items: Vec<(usize, u8)>,
    /// Dresspheres by their number.
    pub spheres: Vec<usize>,
    pub grids: Vec<usize>,
    /// The girl and the index in `names::ACCESSORIES` of what she put on. Her slot was empty.
    pub accessories: Vec<(usize, usize)>,
}

impl Added {
    pub fn is_empty(&self) -> bool {
        *self == Added::default()
    }
}

/// Bring the party up to what the developers had at this point. What it has more of stays. Nothing changes if this fails.
pub fn apply(save: &mut Save, point: &Point) -> Result<Added, String> {
    let goal = goal(point);
    let mut new = save.clone();
    let mut added = Added::default();
    for &(_, sphere) in data::SPHERES.iter().filter(|s| s.0 <= point.number) {
        if inventory::dressphere(&new, sphere)? == 0 {
            inventory::set_dressphere(&mut new, sphere, 1)?;
            added.spheres.push(sphere);
        }
    }
    for &(_, grid) in data::GRIDS.iter().filter(|g| g.0 <= point.number) {
        if !inventory::garment_grid(&new, grid)? {
            inventory::set_garment_grid(&mut new, grid, true)?;
            added.grids.push(grid);
        }
    }
    added.gil = goal.gil.saturating_sub(new.gil.get());
    if added.gil > 0 {
        fields::find("gil")?.write(&mut new, fields::Value::Int(goal.gil))?;
    }
    let held = inventory::ITEMS.list(&new)?;
    for (item, wanted) in ITEMS.into_iter().zip(goal.items) {
        let have = held.iter().filter(|h| h.0 == item).map(|h| h.1).max().unwrap_or(0);
        if have < wanted {
            inventory::ITEMS.set(&mut new, item, wanted)?;
            added.items.push((item, wanted - have));
        }
    }
    for who in 0..3 {
        for (slot, accessory) in goal.worn[who].into_iter().enumerate().filter(|a| a.1 != NONE) {
            if put_on(&mut new, who, slot, accessory.into())? {
                added.accessories.push((who, accessory.into()));
            }
        }
        let level = new.party[who].level;
        if level < goal.levels[who] {
            stats::set_level(&mut new, who, goal.levels[who].into())?;
            let c = &mut new.party[who];
            (c.hp, c.mp) = (c.max_hp, c.max_mp);
            added.levels[who] = Some((level, goal.levels[who]));
        }
        let budget = u32::from(goal.points[who]).saturating_sub(earned(&new, who));
        (added.points[who], added.learned[who]) = spend(&mut new, who, budget)?;
        if let Some(grid) = garment_grids::worn_grid(&new, who) {
            garment_grids::fill(&mut new, grid)?;
        }
    }
    *save = new;
    Ok(added)
}

/// Fill an empty accessory slot, with a new one if the party has none to spare.
fn put_on(save: &mut Save, who: usize, slot: usize, accessory: usize) -> Result<bool, String> {
    if stats::accessory(save, who, slot).is_some() || stats::unknown_accessories(save, who).any(|s| s == slot) {
        return Ok(false);
    }
    if !ACCESSORIES.list(save)?.iter().any(|a| a.0 == accessory && a.1 > 0) {
        ACCESSORIES.set(save, accessory, 1)?;
    }
    stats::set_accessory(save, who, slot, Some(accessory))?;
    Ok(true)
}

/// The dresspheres that teach her. The parts of special ones learn for themselves, and so little that Auto-Build leaves them out.
fn hers(who: usize) -> impl Iterator<Item = usize> {
    abilities::spheres(who).filter(move |&s| abilities::record(who, s) == who)
}

/// The abilities that a girl has to learn, without those she starts with on any dressphere.
fn to_earn(who: usize) -> impl Iterator<Item = &'static abilities::Ability> {
    ABILITIES.iter().filter(move |a| {
        let mut lessons = hers(who).flat_map(|s| LESSONS[s]).filter(|l| l.ability == a.id).peekable();
        lessons.peek().is_some() && lessons.all(|l| !l.start)
    })
}

/// The ability points a girl has earned. More than an ability takes don't count.
fn earned(save: &Save, who: usize) -> u32 {
    to_earn(who).map(|a| u32::from(abilities::points(save, who, a.id).min(a.cost))).sum()
}

/// Spend ability points. Gives how many were used, and what was learned.
fn spend(save: &mut Save, who: usize, budget: u32) -> Result<(u32, Vec<&'static str>), String> {
    let (mut left, mut learned) = (budget, Vec::new());
    while left > 0 {
        let Some(a) = next(save, who) else { break };
        let have = abilities::points(save, who, a.id);
        let more = u32::from(a.cost - have).min(left) as u16;
        abilities::set_points(save, who, a.id, have + more)?;
        left -= u32::from(more);
        if have + more == a.cost {
            learned.push(a.name);
        }
    }
    if left < budget {
        abilities::fix_learning(save, who)?;
    }
    Ok((budget - left, learned))
}

/// The ability that a girl should put points in next.
fn next(save: &Save, who: usize) -> Option<&'static abilities::Ability> {
    let others = hers(who).filter(|s| !ORDER[who].contains(s));
    ORDER[who].iter().copied().chain(others).find_map(|sphere| {
        if inventory::dressphere(save, names::party_number(sphere)).ok()? == 0 {
            return None;
        }
        let open = |id: u16| {
            let lesson = LESSONS[sphere].iter().find(|l| l.ability == id && !l.start)?;
            abilities::ability(lesson.ability).filter(|a| abilities::points(save, who, id) < a.cost)
        };
        let first = FIRST.iter().filter(|f| f.0 == sphere).flat_map(|f| f.1);
        let first = first.filter_map(|name| LESSONS[sphere].iter().find(|l| abilities::need_name(l.ability) == *name));
        // What the first of these needs comes before it. Needing a key item, it has to wait.
        let ready = |mut id: u16| {
            let mut a = open(id)?;
            while let Some(&need) = abilities::unmet(save, who, sphere, id).first() {
                a = open(need)?;
                id = need;
            }
            Some(a)
        };
        first.filter_map(|l| ready(l.ability)).next().or_else(|| {
            let ready = LESSONS[sphere].iter().filter_map(|l| ready(l.ability));
            ready.min_by_key(|a| a.cost - abilities::points(save, who, a.id))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks;
    use crate::fixtures;
    use crate::story::points;

    #[test]
    fn it_never_takes_anything_away_and_a_second_time_adds_nothing() {
        let mut poor = fixtures::pc();
        for who in 0..3 {
            for slot in 0..2 {
                stats::set_accessory(&mut poor, who, slot, None).unwrap();
            }
            for a in to_earn(who) {
                abilities::set_points(&mut poor, who, a.id, 0).unwrap();
            }
            stats::set_experience(&mut poor, who, 0).unwrap();
        }
        for bag in [inventory::ITEMS, ACCESSORIES] {
            for (i, _) in bag.list(&poor).unwrap() {
                bag.set(&mut poor, i, 0).unwrap();
            }
        }
        for old in [poor, fixtures::pc(), fixtures::switch()] {
            for point in points::all().iter().step_by(15).chain(points::all().last()) {
                let mut new = old.clone();
                apply(&mut new, point).unwrap();
                assert!(new.gil.get() >= old.gil.get().max(goal(point).gil));
                for i in 0..30 {
                    assert!(new.dresspheres[i] >= old.dresspheres[i]);
                }
                for (a, b) in old.garment_grids.iter().zip(&new.garment_grids) {
                    assert_eq!(a & b, *a);
                }
                for (a, b) in old.grid_spheres.iter().flatten().zip(new.grid_spheres.iter().flatten()) {
                    assert!(*a == 0 || a == b);
                }
                for who in 0..3 {
                    let (a, b) = (&old.party[who], &new.party[who]);
                    assert!(b.level >= a.level.max(goal(point).levels[who]) && b.experience >= a.experience);
                    assert!(b.hp >= a.hp && b.mp >= a.mp);
                    assert!((0..2).all(|s| {
                        let worn = stats::accessory(&old, who, s);
                        worn.is_none() || worn == stats::accessory(&new, who, s)
                    }));
                    assert!(ABILITIES
                        .iter()
                        .all(|a| abilities::points(&new, who, a.id) >= abilities::points(&old, who, a.id)));
                    assert!(earned(&new, who) >= goal(point).points[who].into(), "{who} at {}", point.number);
                }
                for bag in [inventory::ITEMS, ACCESSORIES] {
                    let all = bag.list(&new).unwrap();
                    for (i, n) in bag.list(&old).unwrap() {
                        let worn = (0..3).flat_map(|w| [0, 1].map(|s| (w, s)));
                        let on =
                            |save: &Save| worn.clone().filter(|w| stats::accessory(save, w.0, w.1) == Some(i)).count();
                        let put_on = if bag == ACCESSORIES { on(&new) - on(&old) } else { 0 };
                        let now = all.iter().find(|e| e.0 == i).map_or(0, |e| e.1);
                        assert!(usize::from(now) + put_on >= n.into());
                    }
                }
                let mut again = new.clone();
                assert!(apply(&mut again, point).unwrap().is_empty());
                assert!(again == new);
            }
        }
    }

    #[test]
    fn a_party_that_is_caught_up_has_no_new_problems() {
        for old in [fixtures::pc(), fixtures::switch()] {
            let problems = |save: &Save| checks::list(save).unwrap().len();
            for point in points::all().iter().step_by(25) {
                let mut new = old.clone();
                point.apply(&mut new).unwrap();
                let before = problems(&new);
                apply(&mut new, point).unwrap();
                assert!(problems(&new) <= before, "{:?}", checks::list(&new).unwrap());
            }
        }
    }

    #[test]
    fn points_go_to_what_guides_praise_first() {
        for (sphere, names) in FIRST {
            for name in *names {
                assert!(LESSONS[*sphere].iter().any(|l| abilities::need_name(l.ability) == *name), "{name}");
            }
        }
        let mut save = fixtures::pc();
        for a in to_earn(0) {
            abilities::set_points(&mut save, 0, a.id, 0).unwrap();
        }
        inventory::set_dressphere(&mut save, 10, 1).unwrap();
        let (used, learned) = spend(&mut save, 0, 95).unwrap();
        assert_eq!((used, learned), (95, vec!["Cura", "Esuna", "Life"]));
        assert_eq!(earned(&save, 0), 95);
    }

    #[test]
    fn goals_only_rise_apart_from_what_gets_spent() {
        let goals: Vec<_> = points::all().iter().map(goal).collect();
        assert_eq!(goals.len(), 152);
        assert!(goals.windows(2).all(|g| (0..3).all(|w| g[0].levels[w] <= g[1].levels[w])));
        assert!(goals.windows(2).all(|g| g[0].play_time <= g[1].play_time));
    }
}
