//! What the girls have learned on their dresspheres. The save has the ability points of each girl for each ability, whatever
//! dressphere they came from, and an ability is learned once it has as many as it costs.

mod data;

use crate::layout::{span, AbilityPoints, SaveData};
use crate::names;
use crate::save::Save;
use crate::stats;
use std::mem::offset_of;
use zerocopy::little_endian::U16;

pub use data::{ABILITIES, LESSONS, ONLY};

/// An ability that a dressphere teaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ability {
    pub id: u16,
    /// The points it takes to learn it.
    pub cost: u16,
    pub name: &'static str,
}

/// One of the abilities of a dressphere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lesson {
    pub ability: u16,
    /// Known from the start.
    pub start: bool,
    /// What has to be learned first. From 0x7000 on it is a key item that the party needs.
    pub needs: &'static [u16],
}

/// The first number of the key items.
const KEY_ITEMS: u16 = 0x7000;

pub fn ability(id: u16) -> Option<&'static Ability> {
    ABILITIES.binary_search_by_key(&id, |a| a.id).ok().map(|i| &ABILITIES[i])
}

/// The name of an ability, or of a key item in `Lesson::needs`.
pub fn need_name(id: u16) -> &'static str {
    match id.checked_sub(KEY_ITEMS).and_then(|i| names::KEY_ITEMS.get(usize::from(i))) {
        Some(name) => name,
        None => ability(id).map_or("?", |a| a.name),
    }
}

/// Where the points of an ability are, in the lists of one girl.
fn slot(lists: &AbilityPoints, id: u16) -> Option<&U16> {
    match id {
        0x8000.. => lists.automatic.get(usize::from(id - 0x8000)),
        0x3000.. => lists.commands.get(usize::from(id - 0x3000)),
        _ => None,
    }
}

fn slot_mut(lists: &mut AbilityPoints, id: u16) -> Option<&mut U16> {
    match id {
        0x8000.. => lists.automatic.get_mut(usize::from(id - 0x8000)),
        0x3000.. => lists.commands.get_mut(usize::from(id - 0x3000)),
        _ => None,
    }
}

/// Which of the 23 characters has the points that a girl (0 to 2) earns on a dressphere. The parts of special dresspheres are
/// characters of their own. In 175 of 182 saves looked at, their abilities have points there and never under the girl. The others
/// were made for tests.
pub fn record(who: usize, sphere: usize) -> usize {
    PARTS.iter().position(|&s| s == sphere).map_or(who, |part| part + 3)
}

/// The girl that one of the first nine characters belongs to.
pub fn owner(character: usize) -> usize {
    character.checked_sub(3).map_or(character, |part| part / 2)
}

/// What to call one of the first nine characters.
pub fn character_name(character: usize) -> String {
    let girl = crate::fields::CHARACTERS.get(owner(character)).copied().unwrap_or("?");
    match character.checked_sub(3).and_then(|part| PARTS.get(part)) {
        Some(&sphere) => format!("{girl}'s {}", names::DRESSPHERES[sphere]),
        None => girl.into(),
    }
}

/// The parts beside special dresspheres, in the order in which they are characters 4 to 9.
pub(crate) const PARTS: [usize; 6] = [16, 17, 19, 20, 22, 23];
/// How many characters have ability points of their own.
pub const LEARNERS: usize = 3 + PARTS.len();

/// The points that one of the first nine characters has for an ability, see `record`.
pub fn points(save: &SaveData, who: usize, id: u16) -> u16 {
    save.ability_points.get(who).and_then(|lists| slot(lists, id)).map_or(0, |v| v.get())
}

/// Where these points are, as (offset, length).
pub(crate) fn points_at(who: usize, id: u16) -> Option<(usize, usize)> {
    let size = size_of::<AbilityPoints>();
    let (at, i) = match id {
        0x3000.. if id < 0x8000 => (offset_of!(AbilityPoints, commands), usize::from(id - 0x3000)),
        0x8000.. => (offset_of!(AbilityPoints, automatic), usize::from(id - 0x8000)),
        _ => return None,
    };
    Some((span!(ability_points).start + who * size + at + 2 * i, 2))
}

pub fn set_points(save: &mut Save, who: usize, id: u16, points: u16) -> Result<(), String> {
    let lists = save.ability_points.get_mut(who).ok_or_else(|| format!("no character {who}"))?;
    slot_mut(lists, id).ok_or_else(|| format!("no ability {id:#06X}"))?.set(points);
    Ok(())
}

pub fn learned(save: &SaveData, who: usize, id: u16) -> bool {
    ability(id).is_some_and(|a| points(save, who, id) >= a.cost)
}

/// The numbers of the dresspheres that Yuna, Rikku or Paine (0 to 2) can learn from, special ones and their parts included.
/// The parts can learn all that their girl can, and know from the start what she does.
pub fn spheres(who: usize) -> impl Iterator<Item = usize> {
    let who = owner(who);
    (1..LESSONS.len()).filter(move |&i| ONLY[i].is_none_or(|only| only == who))
}

/// Each dressphere of this girl that teaches the ability, with the entry that does.
fn lessons(who: usize, id: u16) -> impl Iterator<Item = (usize, &'static Lesson)> {
    spheres(who).flat_map(move |s| LESSONS[s].iter().filter(move |l| l.ability == id).map(move |l| (s, l)))
}

/// Whether the party has the dressphere, by a number that `spheres` gives.
pub fn owned(save: &SaveData, sphere: usize) -> bool {
    save.dresspheres.get(names::party_number(sphere)).is_some_and(|&n| n > 0)
}

fn met(save: &SaveData, who: usize, need: u16) -> bool {
    match need.checked_sub(KEY_ITEMS) {
        Some(i) if usize::from(i) < names::KEY_ITEMS.len() => crate::layout::bit(&save.key_items, i.into()),
        _ => learned(save, who, need) || lessons(who, need).any(|(_, l)| l.start),
    }
}

/// What the game would ask for before this ability could get any points. An ability can be on several dresspheres, and one
/// that allows it is enough.
fn missing(save: &SaveData, who: usize, id: u16) -> Vec<u16> {
    let ways =
        lessons(who, id).map(|(_, l)| l.needs.iter().copied().filter(|&n| !met(save, who, n)).collect::<Vec<_>>());
    ways.min_by_key(Vec::len).unwrap_or_default()
}

/// The abilities that count for `mastered` and `progress`.
fn to_learn(sphere: usize) -> impl Iterator<Item = &'static Lesson> {
    LESSONS.get(sphere).into_iter().flat_map(|l| l.iter())
}

/// How many abilities of a dressphere she has learned, and how many it has.
pub fn progress(save: &SaveData, who: usize, sphere: usize) -> (usize, usize) {
    let who = record(who, sphere);
    let known = to_learn(sphere).filter(|l| l.start || learned(save, who, l.ability)).count();
    (known, to_learn(sphere).count())
}

/// Learn an ability of a dressphere, and first what it needs: other abilities, or key items for the party. Points that are there
/// already are never taken away.
pub fn learn(save: &mut Save, who: usize, sphere: usize, id: u16) -> Result<(), String> {
    let who = record(who, sphere);
    let mut new = save.clone();
    let stats_agree = stats::part_agrees(save, who);
    let mut open = vec![id];
    let mut done = Vec::new();
    while let Some(id) = open.pop() {
        if done.contains(&id) {
            continue;
        }
        done.push(id);
        if let Some(a) = ability(id) {
            if points(&new, who, id) < a.cost {
                set_points(&mut new, who, id, a.cost)?;
            }
        } else if let Some(item) = id.checked_sub(KEY_ITEMS) {
            crate::inventory::set_key_item(&mut new, item.into(), true)?;
        }
        // On this dressphere, or on any of hers for something it needs from elsewhere.
        let here = to_learn(sphere).find(|l| l.ability == id);
        open.extend(here.or_else(|| lessons(who, id).map(|(_, l)| l).next()).into_iter().flat_map(|l| l.needs));
    }
    if stats_agree {
        stats::settle_part(&mut new, who);
    }
    *save = new;
    Ok(())
}

/// Set the points towards an ability of a dressphere.
pub fn put_points(save: &mut Save, who: usize, sphere: usize, id: u16, points: u16) -> Result<(), String> {
    let who = record(who, sphere);
    let stats_agree = stats::part_agrees(save, who);
    set_points(save, who, id, points)?;
    if stats_agree {
        stats::settle_part(save, who);
    }
    Ok(())
}

/// Take an ability of a dressphere away, and with it what can't be had without. What was out of order before stays as it is.
pub fn forget(save: &mut Save, who: usize, sphere: usize, id: u16) -> Result<(), String> {
    let who = record(who, sphere);
    if lessons(who, id).any(|(_, l)| l.start) {
        return Err(format!("{} is known from the start", need_name(id)));
    }
    let in_order = |save: &Save| -> Vec<u16> {
        let has = |a: &&Ability| points(save, who, a.id) > 0 && !lessons(who, a.id).any(|(_, l)| l.start);
        ABILITIES.iter().filter(has).filter(|a| missing(save, who, a.id).is_empty()).map(|a| a.id).collect()
    };
    let mut new = save.clone();
    let stats_agree = stats::part_agrees(save, who);
    let mut before = in_order(&new);
    set_points(&mut new, who, id, 0)?;
    loop {
        let after = in_order(&new);
        let lost: Vec<_> =
            before.iter().filter(|id| points(&new, who, **id) > 0 && !after.contains(id)).copied().collect();
        if lost.is_empty() {
            break;
        }
        for id in lost {
            set_points(&mut new, who, id, 0)?;
        }
        before = after;
    }
    if stats_agree {
        stats::settle_part(&mut new, who);
    }
    *save = new;
    Ok(())
}

/// Learn everything a dressphere teaches.
pub fn master(save: &mut Save, who: usize, sphere: usize) -> Result<(), String> {
    let mut new = save.clone();
    to_learn(sphere).try_for_each(|l| learn(&mut new, who, sphere, l.ability))?;
    fix_learning(&mut new, record(who, sphere))?;
    *save = new;
    Ok(())
}

/// Where an ability stands in the drawing of a dressphere: `tier` columns behind those that need nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub lesson: &'static Lesson,
    pub tier: usize,
    pub row: usize,
}

/// The abilities of a dressphere as a tree: each stands to the right of what it needs, and the first that needs an ability is in
/// the same row. What needs several belongs to the first of them.
pub fn tree(sphere: usize) -> Vec<Spot> {
    let all: Vec<&'static Lesson> = to_learn(sphere).collect();
    let find = |id: u16| all.iter().position(|l| l.ability == id);
    let mut tier = vec![0; all.len()];
    // Each round gets at least one step further along the longest chain.
    for _ in 0..all.len() {
        for (i, l) in all.iter().enumerate() {
            tier[i] = l.needs.iter().filter_map(|&n| find(n)).map(|n| tier[n] + 1).max().unwrap_or(0);
        }
    }
    let parent: Vec<_> = all.iter().map(|l| l.needs.iter().find_map(|&n| find(n))).collect();
    let mut out = Vec::new();
    let mut rows = 0;
    // What is still to be placed, the next one last, and whether it goes on in the row of the one before.
    let mut open: Vec<_> = (0..all.len()).rev().filter(|&i| parent[i].is_none()).map(|i| (i, false)).collect();
    while let Some((i, same_row)) = open.pop() {
        rows += usize::from(!same_row);
        out.push(Spot { lesson: all[i], tier: tier[i], row: rows - 1 });
        let mut children: Vec<_> = (0..all.len()).filter(|&c| parent[c] == Some(i)).map(|c| (c, false)).collect();
        if let Some(first) = children.first_mut() {
            first.1 = true;
        }
        open.extend(children.into_iter().rev());
    }
    out
}

/// What an ability still needs before she can learn it on this dressphere.
pub fn unmet(save: &SaveData, who: usize, sphere: usize, id: u16) -> Vec<u16> {
    let who = record(who, sphere);
    let needs = to_learn(sphere).find(|l| l.ability == id).map_or(&[][..], |l| l.needs);
    needs.iter().copied().filter(|&n| !met(save, who, n)).collect()
}

/// Something about one girl's abilities that a normal game doesn't have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oddity {
    /// More points than the ability costs.
    TooManyPoints,
    /// Points for an ability whose requirements aren't met.
    NeedsMissing,
    /// Points for an ability of dresspheres that the party doesn't have.
    SphereMissing,
    /// Points for an ability that only the others' dresspheres teach.
    NotHers,
    /// Not learned, although the game gives it from the start.
    StartMissing,
}

/// The abilities of Yuna, Rikku or Paine (0 to 2) with this oddity.
pub fn odd(save: &SaveData, who: usize, oddity: Oddity) -> Vec<&'static Ability> {
    let is = |a: &&Ability| {
        let points = points(save, who, a.id);
        // Most abilities are done here, without a look at what teaches them.
        let fine = if oddity == Oddity::StartMissing { points >= a.cost } else { points == 0 };
        if fine {
            return false;
        }
        let start = lessons(who, a.id).any(|(_, l)| l.start);
        // The parts of a special dressphere learn for themselves, but she knows what they start with.
        let hers = start || lessons(who, a.id).any(|(s, _)| record(who, s) == who);
        match oddity {
            Oddity::NotHers => !hers,
            Oddity::StartMissing => start,
            _ if !hers || start => false,
            Oddity::TooManyPoints => points > a.cost,
            Oddity::NeedsMissing => !missing(save, who, a.id).is_empty(),
            Oddity::SphereMissing => !lessons(who, a.id).any(|(s, _)| owned(save, s)),
        }
    };
    ABILITIES.iter().filter(is).collect()
}

/// The requirements that aren't met, for `Oddity::NeedsMissing`.
pub fn missing_needs(save: &SaveData, who: usize) -> Vec<u16> {
    let mut out: Vec<_> = odd(save, who, Oddity::NeedsMissing).iter().flat_map(|a| missing(save, who, a.id)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The dresspheres to give for `Oddity::SphereMissing`: for each ability the first that teaches it.
pub fn missing_spheres(save: &SaveData, who: usize) -> Vec<usize> {
    let odd = odd(save, who, Oddity::SphereMissing);
    let mut out: Vec<_> =
        odd.iter().filter_map(|a| lessons(who, a.id).next()).map(|(s, _)| names::party_number(s)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Put an oddity right. An ability that can stay keeps its points.
pub fn fix(save: &mut Save, who: usize, oddity: Oddity) -> Result<(), String> {
    match oddity {
        Oddity::TooManyPoints | Oddity::StartMissing => {
            for a in odd(save, who, oddity) {
                set_points(save, who, a.id, a.cost)?;
            }
        }
        Oddity::NotHers => {
            for a in odd(save, who, oddity) {
                set_points(save, who, a.id, 0)?;
            }
        }
        // What is taught may need something itself.
        Oddity::NeedsMissing => {
            for _ in 0..ABILITIES.len() {
                let needs = missing_needs(save, who);
                if needs.is_empty() {
                    break;
                }
                for id in needs {
                    match ability(id) {
                        Some(a) => set_points(save, who, id, a.cost)?,
                        None => crate::inventory::set_key_item(save, usize::from(id - KEY_ITEMS), true)?,
                    }
                }
            }
        }
        Oddity::SphereMissing => {
            for s in missing_spheres(save, who) {
                crate::inventory::set_dressphere(save, s, 1)?;
            }
        }
    }
    Ok(())
}

/// The abilities that a girl learns next on the dressphere the party has as this number, if she can wear it. The save has
/// special dresspheres under Yuna's numbers here, for all three.
fn lessons_in_row(who: usize, row: usize) -> &'static [Lesson] {
    spheres(who).find(|&s| names::learning_row(s) == row).map_or(&[], |s| LESSONS[s])
}

/// The ability that a girl learns next on a dressphere.
pub fn learning(save: &SaveData, who: usize, sphere: usize) -> Option<u16> {
    let at = record(who, sphere) * names::DRESSPHERES.len() + names::learning_row(sphere);
    save.learning.get(at).map(|v| v.get()).filter(|&id| to_learn(sphere).any(|l| l.ability == id))
}

/// Choose what a girl learns next. The game only offers abilities whose requirements are met.
pub fn set_learning(save: &mut Save, who: usize, sphere: usize, id: u16) -> Result<(), String> {
    if !spheres(who).any(|s| s == sphere) || !to_learn(sphere).any(|l| l.ability == id) {
        return Err(format!("{} isn't on this dressphere", need_name(id)));
    }
    let who = record(who, sphere);
    if !missing(save, who, id).is_empty() {
        return Err(format!("{} needs something else first", need_name(id)));
    }
    save.learning[who * names::DRESSPHERES.len() + names::learning_row(sphere)].set(id);
    Ok(())
}

/// The rows of `learning` where Yuna, Rikku or Paine (0 to 2) learns something that isn't on that dressphere.
pub fn wrong_learning(save: &SaveData, who: usize) -> Vec<usize> {
    let row = |row: &usize| save.learning[who * names::DRESSPHERES.len() + row].get();
    let known = |r: &usize| lessons_in_row(who, *r).iter().any(|l| l.ability == row(r));
    (1..names::DRESSPHERES.len()).filter(|r| !lessons_in_row(who, *r).is_empty() && !known(r)).collect()
}

/// Let her learn the first ability she can still learn there, as after picking one in the menu.
pub fn fix_learning(save: &mut Save, who: usize) -> Result<(), String> {
    for row in wrong_learning(save, who) {
        let list = lessons_in_row(who, row);
        let open = |l: &&Lesson| !learned(save, who, l.ability) && missing(save, who, l.ability).is_empty();
        let next = list.iter().find(open).or(list.last()).ok_or("this dressphere teaches nothing")?;
        save.learning[who * names::DRESSPHERES.len() + row].set(next.ability);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};

    #[test]
    fn the_tables_fit_together() {
        assert!(ABILITIES.windows(2).all(|w| w[0].id < w[1].id));
        for (s, list) in LESSONS.iter().enumerate().skip(1) {
            assert_eq!(list.len(), 16, "dressphere {s}");
            for l in *list {
                assert!(ability(l.ability).is_some());
                assert!(l.needs.iter().all(|&n| need_name(n) != "?"), "{l:?}");
                assert!(!l.start || l.needs.is_empty());
            }
        }
        assert_eq!((spheres(0).count(), spheres(1).count(), spheres(2).count()), (19, 19, 19));
    }

    #[test]
    fn every_tree_shows_each_ability_once_behind_what_it_needs() {
        for sphere in 1..LESSONS.len() {
            let tree = tree(sphere);
            assert_eq!(tree.len(), 16, "{sphere}");
            for (i, s) in tree.iter().enumerate() {
                assert!(tree[..i].iter().all(|o| (o.tier, o.row) != (s.tier, s.row)), "{sphere} {s:?}");
                let needed = tree.iter().filter(|o| s.lesson.needs.contains(&o.lesson.ability));
                assert!(needed.clone().all(|o| o.tier < s.tier), "{sphere} {s:?}");
                assert!(s.tier == 0 || needed.count() > 0);
            }
            assert!(tree.iter().all(|s| s.tier < 6 && s.row < 16));
        }
    }

    #[test]
    fn learning_brings_what_it_needs_and_forgetting_takes_what_needs_it() {
        for save in [switch(), pc()] {
            for who in 0..3 {
                for sphere in spheres(who) {
                    let mut s = save.clone();
                    let start = progress(&s, who, sphere);
                    master(&mut s, who, sphere).unwrap();
                    assert_eq!(progress(&s, who, sphere), (16, 16));
                    for o in [Oddity::NeedsMissing, Oddity::NotHers, Oddity::TooManyPoints] {
                        assert!(odd(&s, who, o).len() <= odd(&save, who, o).len(), "{who} {sphere} {o:?}");
                    }
                    assert_eq!(wrong_learning(&s, who), []);
                    for l in
                        LESSONS[sphere].iter().filter(|l| !l.start && !lessons(who, l.ability).any(|(_, l)| l.start))
                    {
                        forget(&mut s, who, sphere, l.ability).unwrap();
                        assert!(!learned(&s, record(who, sphere), l.ability));
                    }
                    assert!(progress(&s, who, sphere).0 <= start.0);
                }
            }
        }
        // Excalibur needs Demi Sword, which needs four more.
        let mut s = switch();
        let (before, excalibur) = (progress(&s, 2, 4).0, 0x306E);
        learn(&mut s, 2, 4, excalibur).unwrap();
        assert_eq!(progress(&s, 2, 4).0, before + 6);
        forget(&mut s, 2, 4, LESSONS[4].iter().find(|l| need_name(l.ability) == "Ice Brand").unwrap().ability).unwrap();
        assert_eq!(progress(&s, 2, 4).0, before + 3);
        assert!(forget(&mut s, 2, 4, 0x302c).is_err() || !lessons(2, 0x302c).any(|(_, l)| l.start));
    }

    #[test]
    fn the_parts_of_a_special_dressphere_learn_for_themselves() {
        let mut s = switch();
        let triple = LESSONS[17].iter().find(|l| need_name(l.ability) == "Triple HP").unwrap().ability;
        let (girl, hp) = (s.ability_points[0].commands, s.guests[1].max_hp.get());
        learn(&mut s, 0, 17, triple).unwrap();
        assert!(learned(&s, 4, triple) && !learned(&s, 0, triple) && !learned(&s, 3, triple));
        assert!(s.ability_points[0].commands == girl);
        assert_eq!((s.guests[1].max_hp.get(), s.guests[1].hp.get()), (3 * hp, 3 * hp));
        assert_eq!((character_name(4).as_str(), owner(4)), ("Yuna's Left Pistil", 0));
        forget(&mut s, 0, 17, triple).unwrap();
        assert_eq!(s.guests[1].max_hp.get(), 2 * hp);
    }

    #[test]
    fn a_new_game_has_nothing_odd() {
        let s = switch();
        for who in 0..3 {
            use Oddity::*;
            for o in [TooManyPoints, NeedsMissing, SphereMissing, NotHers, StartMissing] {
                assert!(odd(&s, who, o).is_empty(), "{who} {o:?}");
            }
            assert_eq!(wrong_learning(&s, who), []);
        }
    }

    /// The sample was edited by someone: it has abilities of dresspheres that the party doesn't have.
    #[test]
    fn an_edited_save_is_noticed() {
        assert!(odd(&pc(), 0, Oddity::SphereMissing).iter().any(|a| a.name == "Shell Cracker"));
        assert!(!odd(&pc(), 0, Oddity::NotHers).is_empty());
    }

    #[test]
    fn needs_are_taught_all_the_way_down() {
        let mut s = switch();
        // Excalibur needs Demi Sword, which needs four others.
        set_points(&mut s, 2, 0x306E, 5).unwrap();
        assert_eq!(missing_needs(&s, 2), [0x306D]);
        fix(&mut s, 2, Oddity::NeedsMissing).unwrap();
        assert!([0x3069, 0x306A, 0x306B, 0x306C, 0x306D].iter().all(|&a| learned(&s, 2, a)));
        assert_eq!((missing_needs(&s, 2).len(), points(&s, 2, 0x306E)), (0, 5));
    }

    #[test]
    fn a_break_limit_ability_needs_its_key_item() {
        let mut s = switch();
        crate::inventory::set_dressphere(&mut s, 15, 1).unwrap();
        set_points(&mut s, 0, 0x800B, 20).unwrap();
        assert_eq!(missing_needs(&s, 0).iter().map(|&n| need_name(n)).collect::<Vec<_>>(), ["Aurora Rain"]);
        fix(&mut s, 0, Oddity::NeedsMissing).unwrap();
        assert_eq!(crate::inventory::key_item(&s, 63), Ok(true));
    }

    #[test]
    fn what_she_learns_next_can_be_chosen() {
        let mut s = switch();
        assert!(spheres(1).all(|sphere| learning(&s, 1, sphere).is_some()));
        // Cheap Shot needs Potshot.
        assert!(set_learning(&mut s, 1, 1, 0x3034).is_err() && set_learning(&mut s, 1, 4, 0x3033).is_err());
        set_learning(&mut s, 1, 1, 0x3035).unwrap();
        assert_eq!((learning(&s, 1, 1), learning(&s, 0, 1) != Some(0x3035)), (Some(0x3035), true));
        assert_eq!(wrong_learning(&s, 1), []);
    }

    #[test]
    fn learning_goes_back_to_the_dressphere() {
        let mut s = switch();
        let before = s.clone();
        s.learning[30 + 12].set(0x3033);
        assert_eq!(wrong_learning(&s, 1), [12]);
        fix_learning(&mut s, 1).unwrap();
        assert!(s == before, "the first ability to learn is what a new game has");
    }
}
