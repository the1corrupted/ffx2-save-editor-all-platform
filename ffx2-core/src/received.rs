//! Things that the game gives once, and remembers in a flag of its own that it did. With the flag on and the thing gone, the
//! game never gives it again.
//!
//! The scripts set each of these flags right beside the call that gives the thing. In all 183 saves looked at, the thing is
//! there whenever the flag is on. The other way round is normal: New Game Plus keeps things and clears the flags.

use crate::inventory;
use crate::names;
use crate::save::Save;
use crate::story::data::*;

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
    (0xc3f, 1, Thing::Dressphere(2)), // Gun Mage
    (0x369, 6, Thing::Dressphere(5)), // Samurai
    (0x399, 3, Thing::Dressphere(6)), // Dark Knight
    (BERSERKER_WON.offset, BERSERKER_WON.bit as usize, Thing::Dressphere(7)),
    (0x23b, 0, Thing::Dressphere(9)),   // Black Mage
    (0x113b, 0, Thing::Dressphere(12)), // Trainer
    (0x47e, 5, Thing::Dressphere(13)),  // Lady Luck
    (0x38a, 3, Thing::Dressphere(21)),  // Full Throttle
    (0x239, 3, Thing::Dressphere(29)),  // Festivalist
    (0x23a, 2, Thing::GarmentGrid(1)),  // Vanguard
    (UNDYING_STORM.offset, UNDYING_STORM.bit as usize, Thing::GarmentGrid(3)),
    (0xc33, 1, Thing::GarmentGrid(5)), // Protection Halo
    (THUNDER_SPAWN.offset, THUNDER_SPAWN.bit as usize, Thing::GarmentGrid(13)),
    (0xc35, 1, Thing::GarmentGrid(14)), // Menace of the Deep
    (0x399, 4, Thing::GarmentGrid(15)), // Downtrodder
    (GAGAZET_COMPLETE.offset, GAGAZET_COMPLETE.bit as usize, Thing::GarmentGrid(16)), // Sacred Beast
    (RESTLESS_SLEEP.offset, RESTLESS_SLEEP.bit as usize, Thing::GarmentGrid(18)),
    (0x3bb, 0, Thing::GarmentGrid(21)), // Raging Giant
    (BITTER_FAREWELL.offset, BITTER_FAREWELL.bit as usize, Thing::GarmentGrid(22)),
    (0xc3f, 1, Thing::GarmentGrid(24)), // Helios Guard
    (COVETOUS.offset, COVETOUS.bit as usize, Thing::GarmentGrid(26)),
    (BEVELLE_COMPLETE.offset, BEVELLE_COMPLETE.bit as usize, Thing::GarmentGrid(28)), // Scourgebane
    (0x391, 6, Thing::GarmentGrid(29)),                                               // Healing Wind
    (0x4ae, 0, Thing::GarmentGrid(32)),                                               // Immortal Soul
    (0x390, 3, Thing::GarmentGrid(39)),                                               // Ray of Hope
    (TOWERS_PRIZE.offset, TOWERS_PRIZE.bit as usize, Thing::GarmentGrid(41)),         // Samurai's Honor
    (BLOOD_OF_THE_BEAST.offset, BLOOD_OF_THE_BEAST.bit as usize, Thing::GarmentGrid(42)),
    (CHAOS_MAELSTROM.offset, CHAOS_MAELSTROM.bit as usize, Thing::GarmentGrid(43)),
    (0xc3f, 5, Thing::GarmentGrid(45)), // Black Tabard
    (KILIKA_COMPLETE.offset, KILIKA_COMPLETE.bit as usize, Thing::GarmentGrid(47)), // Tricks of the Trade
    (0x36a, 5, Thing::GarmentGrid(48)), // Horn of Plenty
    (0x2c0, 0, Thing::GarmentGrid(50)), // Tempered Will
    (0x36a, 7, Thing::GarmentGrid(51)), // Covenant of Growth
    (0x4ae, 5, Thing::GarmentGrid(55)), // Megiddo
    (0x38a, 3, Thing::GarmentGrid(56)), // Unerring Path
    (0x327, 5, Thing::GarmentGrid(58)), // Higher Power
    (MONSTERS_PRIZE.offset, MONSTERS_PRIZE.bit as usize, Thing::GarmentGrid(59)), // The End
    (CRIMSON_1.offset, CRIMSON_1.bit as usize, Thing::KeyItem(0)),
    (CRIMSON_2_3.offset, CRIMSON_2_3.bit as usize, Thing::KeyItem(1)),
    (CRIMSON_2_3.offset, CRIMSON_2_3.bit as usize, Thing::KeyItem(2)),
    (CRIMSON_4.offset, CRIMSON_4.bit as usize, Thing::KeyItem(3)),
    (CRIMSON_5.offset, CRIMSON_5.bit as usize, Thing::KeyItem(4)),
    (CRIMSON_6.offset, CRIMSON_6.bit as usize, Thing::KeyItem(5)),
    (CRIMSON_7.offset, CRIMSON_7.bit as usize, Thing::KeyItem(6)),
    (CRIMSON_8.offset, CRIMSON_8.bit as usize, Thing::KeyItem(7)),
    (CRIMSON_9.offset, CRIMSON_9.bit as usize, Thing::KeyItem(8)),
    (CRIMSON_10.offset, CRIMSON_10.bit as usize, Thing::KeyItem(9)),
    (0x2bd, 5, Thing::KeyItem(42)),     // Logos's Sphere
    (0x2bd, 5, Thing::KeyItem(43)),     // Ormi's Sphere
    (0x2bd, 7, Thing::KeyItem(44)),     // Gaol Sphere
    (0x238, 2, Thing::KeyItem(45)),     // Nooj's Sphere
    (0x2e7, 5, Thing::KeyItem(47)),     // Baralai's Sphere
    (0x2db, 7, Thing::KeyItem(48)),     // Paine's Sphere
    (0xc33, 1, Thing::KeyItem(50)),     // Besaid Sphere
    (0x2f9, 3, Thing::KeyItem(54)),     // Letter of Introduction
    (0xd91, 0, Thing::KeyItem(60)),     // Besaid Key
    (0x36a, 4, Thing::KeyItem(61)),     // Desert Key
    (0x3bd, 5, Thing::KeyItem(62)),     // Twilight Rain
    (0x257, 4, Thing::KeyItem(64)),     // Machina Booster
    (0xc4b, 3, Thing::Dressphere(3)),   // Alchemist
    (0xc47, 3, Thing::GarmentGrid(6)),  // Hour of Need
    (0xc3d, 1, Thing::GarmentGrid(7)),  // Unwavering Guard
    (0xc43, 3, Thing::GarmentGrid(8)),  // Valiant Lustre
    (0xc4b, 3, Thing::GarmentGrid(9)),  // Highroad Winds
    (0xc4b, 1, Thing::GarmentGrid(17)), // Tetra Master
    (0x438, 1, Thing::GarmentGrid(23)), // Selene Guard
    (0xc4d, 5, Thing::GarmentGrid(33)), // Wishbringer
    (0xc4d, 3, Thing::GarmentGrid(36)), // Stonehewn
    (0xc45, 5, Thing::GarmentGrid(40)), // Pride of the Sword
    (0x269, 5, Thing::GarmentGrid(54)), // Supreme Light
    (0x4af, 1, Thing::GarmentGrid(57)), // Font of Power
    (0x57c, 1, Thing::GarmentGrid(60)), // Intrepid
    (0x57c, 4, Thing::GarmentGrid(61)), // Abominable
    (0x4b9, 2, Thing::GarmentGrid(10)), // Mounted Assault
    (0x4b9, 1, Thing::GarmentGrid(34)), // Strength of One
    (0xc3d, 5, Thing::KeyItem(71)),     // Magical Dances, Vol. II
];

/// What the game has given, going by the flags, and the party doesn't have.
/// Whether a flag stands for one of these things.
pub(crate) fn is_flag(offset: usize, bit: usize) -> bool {
    FLAGS.iter().any(|f| (f.0, f.1) == (offset, bit))
}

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
