//! What the girls have learned on their dresspheres. The save has the ability points of each girl for each ability, whatever
//! dressphere they came from, and an ability is learned once it has as many as it costs.

mod data;

use crate::layout::{AbilityPoints, SaveData};
use crate::names;
use crate::save::Save;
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

/// The points that Yuna, Rikku or Paine (0 to 2) has for an ability.
pub fn points(save: &SaveData, who: usize, id: u16) -> u16 {
    save.ability_points.get(who).and_then(|lists| slot(lists, id)).map_or(0, |v| v.get())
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
pub fn spheres(who: usize) -> impl Iterator<Item = usize> {
    (1..LESSONS.len()).filter(move |&i| ONLY[i].is_none_or(|only| only == who))
}

/// Each dressphere of this girl that teaches the ability, with the entry that does.
fn lessons(who: usize, id: u16) -> impl Iterator<Item = (usize, &'static Lesson)> {
    spheres(who).flat_map(move |s| LESSONS[s].iter().filter(move |l| l.ability == id).map(move |l| (s, l)))
}

fn owned(save: &SaveData, sphere: usize) -> bool {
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
        let hers = lessons(who, a.id).next().is_some();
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
    fn learning_goes_back_to_the_dressphere() {
        let mut s = switch();
        let before = s.clone();
        s.learning[30 + 12].set(0x3033);
        assert_eq!(wrong_learning(&s, 1), [12]);
        fix_learning(&mut s, 1).unwrap();
        assert!(s == before, "the first ability to learn is what a new game has");
    }
}
