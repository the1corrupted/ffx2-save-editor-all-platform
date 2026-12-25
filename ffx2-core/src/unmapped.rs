//! What is known about the parts of the save the editor has no field for: names to go by when two saves are compared.
//!
//! **All of these are leads, not facts.** They come from Fahrenheit's `savedata.cs` (plus 0x40), and no pair of saves
//! has shown yet that a change does what the name says. A value that is confirmed belongs in `fields` instead.

use crate::fields::CHARACTERS;
use crate::names::DRESSPHERES;

/// A row of `count` values of `size` bytes each.
struct Lead {
    offset: usize,
    size: usize,
    count: usize,
    name: &'static str,
}

const fn lead(offset: usize, size: usize, count: usize, name: &'static str) -> Lead {
    Lead { offset, size, count, name }
}

/// In order of offset.
#[rustfmt::skip]
const LEADS: &[Lead] = &[
    lead(0x08, 1, 3, "Load screen: level"),
    lead(0x0C, 1, 1, "Load screen: completion"),
    lead(0x0D, 1, 3, "Load screen: dressphere"),
    lead(0x10, 4, 1, "Load screen: play time"),
    lead(0x14, 4, 1, "Load screen: gil"),
    lead(0x44, 2, 2, "Event jump: map number"),
    lead(0x48, 2, 2, "Event jump: map"),
    lead(0x4E, 2, 1, "Script save index"),
    lead(0x50, 1, 1, "Battle scene group"),
    lead(0x51, 1, 2, "Screen fade"),
    lead(0x53, 1, 1, "Battle status"),
    lead(0x58, 4, 2, "Airship position"),
    lead(0x60, 1, 5, "Party set aside by a script"),
    lead(0x68, 1, 2, "Under water"),
    lead(0x6B, 1, 1, "New game event"),
    lead(0x6C, 4, 8, "Affection"),
    lead(0x8C, 4, 20, "Affection by room"),
    lead(0xF4, 2, 2, "Item map position"),
    lead(0x111, 1, 1, "Al Bhed, Rikku"),
    lead(0x112, 1, 1, "Shadow setting"),
    lead(0x114, 2, 1, "Place name forced by a script"),
    lead(0x116, 1, 1, "Place name forced by a script"),
    lead(0x117, 1, 1, "Battle water effect"),
    lead(0x118, 4, 3, "Movie"),
    lead(0x124, 4, 1, "Random encounter changes"),
    lead(0x128, 2, 1, "Battle end tag"),
    lead(0x12A, 2, 1, "Sphere monitor"),
    lead(0x15C, 2, 2, "Event skip: place"),
    lead(0x164, 2, 2, "Event skip"),
    lead(0x168, 4, 1, "Light"),
    lead(0x16C, 4, 3, "Timer"),
    lead(0x178, 4, 3, "Scene counts"),
    lead(0x188, 4, 1, "Times the game was finished"),
    lead(0x22C, 1, 1, "Scenario list"),
    lead(0x113C, 8, 1, "Capture pod"),
    lead(0x1144, 1, 1, "Capture pod"),
    lead(0x222C, 1, 0x4000, "Voice line or scene"),
    lead(0x6230, 4, 1, "Result card"),
    lead(0x7010, 4, 1, "Walk map"),
    lead(0x7814, 4, 1, "Al Bhed primers, second copy"),
    lead(0x781C, 4, 1, "Play time, second copy"),
    lead(0x7820, 4, 1, "Battle time"),
    lead(0x782C, 2, 8, "Battle item"),
    lead(0x783C, 1, 8, "Battle item count"),
    lead(0x786C, 4, 1, "Reserve"),
    lead(0x7880, 1, 0x80, "Event flags"),
    lead(0x7980, 2, 0x44, "Item slot"),
    lead(0x7B80, 1, 0x44, "Item slot count"),
    lead(0x7C80, 2, 1, "Item check"),
    lead(0x7CA0, 1, 1, "Item use"),
    lead(0x7CC0, 2, 0x80, "Accessory slot"),
    lead(0x7DC0, 1, 0x80, "Accessory slot count"),
    lead(0x7E40, 1, 1, "Accessory check"),
    lead(0x7E50, 1, 1, "Accessory use"),
    lead(0x8060, 1, 0x40, "Monsters met"),
    lead(0x80A0, 1, 0x40, "Monsters defeated"),
    lead(0x80E0, 1, 0x40, "Monsters defeated in Oversoul"),
    lead(0x8160, 2, 8, "Key items"),
    lead(PARTY, 1, 23 * 0x80, "Character record"),
    lead(ABILITY_POINTS, 2, 9 * 0x350, "Ability points"),
    lead(LEARNING, 2, 9 * 30, "Now learning"),
    lead(0xCB2C, 1, 23 * 40, "Character name"),
    lead(0xCEC4, 1, 23 * 40, "Default character name"),
    lead(DRESS_UPS, 1, 270, "Dressphere uses"),
    lead(0xD588, 1, 0xE, "Extended party"),
    lead(CAPTURED, 1, 8 * 0xE38, "Captured monster"),
];

const PARTY: usize = 0x81F0;
const ABILITY_POINTS: usize = 0x8D70;
const LEARNING: usize = 0xC910;
const DRESS_UPS: usize = 0xD25C;
const CAPTURED: usize = 0xD5B0;

/// The value a byte belongs to, with a name if anyone has an idea of what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub offset: usize,
    pub size: usize,
    /// Empty if nobody knows.
    pub name: String,
}

pub fn at(i: usize) -> Place {
    let Some(l) = LEADS.iter().find(|l| (l.offset..l.offset + l.size * l.count).contains(&i)) else {
        return Place { offset: i, size: 1, name: String::new() };
    };
    let n = (i - l.offset) / l.size;
    let name = match l.offset {
        PARTY => format!("{}: {who}, +{:#04X}", l.name, n % 0x80, who = who(n / 0x80)),
        // 0x250 commands from 0x3000, then 0x100 automatic abilities from 0x8000. See `fields::ability_points_offset`.
        ABILITY_POINTS => {
            let (character, slot) = (n / 0x350, n % 0x350);
            let ability = if slot < 0x250 { 0x3000 + slot } else { 0x8000 + slot - 0x250 };
            format!("{}: {}, ability {ability:#06X}", l.name, who(character))
        }
        LEARNING => format!("{}: {}, {}", l.name, who(n / 30), DRESSPHERES[n % 30]),
        DRESS_UPS => format!("{}: {}, {}", l.name, who(n / 90), DRESSPHERES[n % 30]),
        CAPTURED => format!("{} {}, +{:#05X}", l.name, n / 0xE38 + 1, n % 0xE38),
        _ if l.count > 1 && l.size > 1 => format!("{} {}", l.name, n + 1),
        _ => l.name.into(),
    };
    Place { offset: l.offset + n * l.size, size: l.size, name }
}

fn who(character: usize) -> String {
    CHARACTERS.get(character).map_or_else(|| format!("character {}", character + 1), |c| c.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::ability_points_offset;
    use crate::save::SAVE_LEN;

    #[test]
    fn leads_are_in_order_and_inside_the_save() {
        let mut end = 0;
        for l in LEADS {
            assert!(l.offset >= end, "{} at {:#x}", l.name, l.offset);
            end = l.offset + l.size * l.count;
        }
        assert!(end <= SAVE_LEN);
    }

    #[test]
    fn values_in_a_row_are_told_apart() {
        let points = at(ability_points_offset(1, 0x3012).unwrap() + 1);
        assert_eq!((points.size, points.name.as_str()), (2, "Ability points: Rikku, ability 0x3012"));
        assert_eq!(points.offset, ability_points_offset(1, 0x3012).unwrap());
        let auto = at(ability_points_offset(2, 0x8001).unwrap());
        assert_eq!(auto.name, "Ability points: Paine, ability 0x8001");
        assert_eq!(at(LEARNING + 2 * 31).name, "Now learning: Rikku, Gunner");
        assert_eq!(at(PARTY + 0x82).name, "Character record: Rikku, +0x02");
        assert_eq!(at(0x3).name, "");
    }
}
