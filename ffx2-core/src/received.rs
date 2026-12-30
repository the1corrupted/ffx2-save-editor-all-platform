//! Things that the game gives once, and remembers in a flag of its own that it did. With the flag on and the thing gone, the
//! game never gives it again.
//!
//! The scripts set each of these flags right beside the call that gives the thing. In all 183 saves looked at, the thing is
//! there whenever the flag is on. The other way round is normal: New Game Plus keeps things and clears the flags.

use crate::inventory;
use crate::names;
use crate::save::Save;
use crate::story::data::{BERSERKER_WON, KILIKA_COMPLETE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    Dressphere(usize),
    GarmentGrid(usize),
    KeyItem(usize),
}

impl Thing {
    pub fn name(self) -> String {
        match self {
            Thing::Dressphere(i) => format!("{} dressphere", names::DRESSPHERES[i]),
            Thing::GarmentGrid(i) => format!("{} garment grid", names::GARMENT_GRIDS[i]),
            Thing::KeyItem(i) => names::KEY_ITEMS[i].into(),
        }
    }

    pub fn owned(self, save: &Save) -> Result<bool, String> {
        match self {
            Thing::Dressphere(i) => Ok(inventory::dressphere(save, i)? > 0),
            Thing::GarmentGrid(i) => inventory::garment_grid(save, i),
            Thing::KeyItem(i) => inventory::key_item(save, i),
        }
    }

    pub fn give(self, save: &mut Save) -> Result<(), String> {
        if self.owned(save)? {
            return Ok(());
        }
        match self {
            Thing::Dressphere(i) => inventory::set_dressphere(save, i, 1),
            Thing::GarmentGrid(i) => inventory::set_garment_grid(save, i, true),
            Thing::KeyItem(i) => inventory::set_key_item(save, i, true),
        }
    }
}

/// Where the flag is, counted from the start of the save, its bit, and what it is for.
const FLAGS: &[(usize, usize, Thing)] = &[
    (0x369, 6, Thing::Dressphere(5)), // Samurai
    (0x399, 3, Thing::Dressphere(6)), // Dark Knight
    (BERSERKER_WON.offset, BERSERKER_WON.bit as usize, Thing::Dressphere(7)),
    (0x47e, 5, Thing::Dressphere(13)),  // Lady Luck
    (0x23a, 2, Thing::GarmentGrid(1)),  // Vanguard
    (0x399, 4, Thing::GarmentGrid(15)), // Downtrodder
    (0x255, 0, Thing::GarmentGrid(18)), // Restless Sleep
    (0x3bb, 0, Thing::GarmentGrid(21)), // Raging Giant
    (0x399, 5, Thing::GarmentGrid(26)), // Covetous
    (0x470, 6, Thing::GarmentGrid(43)), // Chaos Maelstrom
    (0xc3f, 5, Thing::GarmentGrid(45)), // Black Tabard
    (KILIKA_COMPLETE.offset, KILIKA_COMPLETE.bit as usize, Thing::GarmentGrid(47)), // Tricks of the Trade
    (0x39b, 0, Thing::KeyItem(0)),      // Crimson Sphere 1
    (0x39a, 5, Thing::KeyItem(5)),      // Crimson Sphere 6
    (0x234, 4, Thing::KeyItem(6)),      // Crimson Sphere 7
    (0x39a, 4, Thing::KeyItem(7)),      // Crimson Sphere 8
    (0x2bd, 5, Thing::KeyItem(42)),     // Logos's Sphere
    (0x2bd, 5, Thing::KeyItem(43)),     // Ormi's Sphere
    (0x238, 2, Thing::KeyItem(45)),     // Nooj's Sphere
    (0x2f9, 3, Thing::KeyItem(54)),     // Letter of Introduction
    (0x3bd, 5, Thing::KeyItem(62)),     // Twilight Rain
    (0x257, 4, Thing::KeyItem(64)),     // Machina Booster
];

/// What the game has given, going by the flags, and the party doesn't have.
pub fn missing(save: &Save) -> Result<Vec<Thing>, String> {
    let mut out = Vec::new();
    for &(offset, bit, thing) in FLAGS {
        if save.bit(offset, bit)? && !thing.owned(save)? {
            out.push(thing);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn a_flag_without_its_thing_is_noticed() {
        let mut s = switch();
        assert_eq!(missing(&s), Ok(vec![]));
        for &(offset, bit, thing) in FLAGS {
            s.set_bit(offset, bit, true).unwrap();
            assert!(missing(&s).unwrap().contains(&thing), "{}", thing.name());
            thing.give(&mut s).unwrap();
            assert!(!missing(&s).unwrap().contains(&thing), "{}", thing.name());
        }
    }
}
