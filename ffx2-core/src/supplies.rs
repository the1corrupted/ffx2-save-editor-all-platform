//! Ready-made sets of items, and what a save lacks at its point of the story.

use crate::auto_build;
use crate::inventory::ITEMS;
use crate::save::Save;
use crate::story::points;

const FULL: u8 = 99;

/// A menu of items to add, by their index in `names::ITEMS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub name: &'static str,
    pub first: usize,
    pub last: usize,
    /// How many of each to add.
    pub count: u8,
}

/// Every item is in one of these. The game's own list has them in this order, from weak to strong.
pub const KINDS: [Kind; 5] = [
    Kind { name: "Healing", first: 0, last: 9, count: 20 },
    Kind { name: "Remedies", first: 10, last: 15, count: 20 },
    Kind { name: "Attack items", first: 16, last: 46, count: 10 },
    Kind { name: "Support", first: 47, last: 63, count: 10 },
    Kind { name: "Greens", first: 64, last: 67, count: 20 },
];

fn have(save: &Save, item: usize) -> Result<u8, String> {
    Ok(ITEMS.list(save)?.into_iter().find(|e| e.0 == item).map_or(0, |e| e.1))
}

/// Add this many, up to 99.
pub fn add(save: &mut Save, item: usize, count: u8) -> Result<(), String> {
    let have = have(save, item)?;
    ITEMS.set(save, item, have.saturating_add(count).min(FULL).max(have))
}

/// What the developers had more of at the point of the story where the save is, and how many to add. Empty if the story
/// is over.
pub fn lacking(save: &Save) -> Result<Vec<(usize, u8)>, String> {
    let Some(here) = points::closest(save) else { return Ok(vec![]) };
    let goal = auto_build::goal(&points::all()[here]);
    let mut out = Vec::new();
    for (item, wanted) in auto_build::ITEMS.into_iter().zip(goal.items) {
        let have = have(save, item)?;
        if have < wanted {
            out.push((item, wanted - have));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::pc;
    use crate::names;

    #[test]
    fn every_item_is_in_one_menu() {
        let all: Vec<_> = KINDS.iter().flat_map(|k| k.first..=k.last).collect();
        assert_eq!(all, (0..names::ITEMS.len()).collect::<Vec<_>>());
        let name = |i: usize| names::ITEMS[i];
        assert_eq!(
            KINDS.map(|k| name(k.first)),
            ["Potion", "Antidote", "Budget Grenade", "Chocobo Feather", "Gysahl Greens"]
        );
    }

    #[test]
    fn adding_stops_at_99_and_takes_nothing() {
        let mut save = pc();
        ITEMS.set(&mut save, 0, 95).unwrap();
        ITEMS.set(&mut save, 1, 0).unwrap();
        add(&mut save, 0, 20).unwrap();
        add(&mut save, 1, 20).unwrap();
        assert_eq!((have(&save, 0), have(&save, 1)), (Ok(99), Ok(20)));
    }

    #[test]
    fn what_is_lacking_can_be_added_once() {
        let mut save = pc();
        ITEMS.clear(&mut save).unwrap();
        points::all()[60].apply(&mut save).unwrap();
        let lacks = lacking(&save).unwrap();
        assert!(!lacks.is_empty());
        lacks.into_iter().for_each(|(item, n)| add(&mut save, item, n).unwrap());
        assert_eq!(lacking(&save), Ok(vec![]));
    }
}
