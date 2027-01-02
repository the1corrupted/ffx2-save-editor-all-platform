//! Treasure chests: what is in them, and whether they were opened. Most are filled again in a later chapter.
//!
//! The list comes from the game's event scripts, which set each of these flags right after the chest gives what is in it.

use crate::save::Save;

#[derive(Debug, PartialEq, Eq)]
pub struct Chest {
    pub place: &'static str,
    /// Counts the chests of a place.
    pub number: u8,
    /// When it has these contents, or 0 if they don't depend on the chapter.
    pub chapter: u8,
    pub contents: &'static str,
    pub(crate) offset: usize,
    pub(crate) bit: usize,
}

impl Chest {
    pub fn opened(&self, save: &Save) -> Result<bool, String> {
        save.bit(self.offset, self.bit)
    }

    /// This neither gives nor takes what is in it.
    pub fn set_opened(&self, save: &mut Save, opened: bool) -> Result<(), String> {
        save.set_bit(self.offset, self.bit, opened)
    }
}

const fn chest(
    place: &'static str,
    number: u8,
    chapter: u8,
    contents: &'static str,
    offset: usize,
    bit: usize,
) -> Chest {
    Chest { place, number, chapter, contents, offset, bit }
}

/// By place, chest and chapter.
pub const CHESTS: &[Chest] = &[
    chest("Airship", 1, 1, "4x Potion", 0x25a, 0),
    chest("Airship", 1, 2, "8x Potion", 0x25a, 4),
    chest("Airship", 1, 3, "4x Hi-Potion", 0x25b, 0),
    chest("Airship", 1, 4, "8x Hi-Potion", 0x25b, 4),
    chest("Airship", 1, 5, "4x X-Potion", 0x25c, 0),
    chest("Airship", 2, 1, "4x Phoenix Down", 0x25a, 1),
    chest("Airship", 2, 2, "5x Phoenix Down", 0x25a, 5),
    chest("Airship", 2, 3, "6x Phoenix Down", 0x25b, 1),
    chest("Airship", 2, 4, "7x Phoenix Down", 0x25b, 5),
    chest("Airship", 2, 5, "8x Phoenix Down", 0x25c, 1),
    chest("Airship", 3, 1, "3x Remedy", 0x25a, 2),
    chest("Airship", 3, 2, "4x Remedy", 0x25a, 6),
    chest("Airship", 3, 3, "5x Remedy", 0x25b, 2),
    chest("Airship", 3, 4, "6x Remedy", 0x25b, 6),
    chest("Airship", 3, 5, "7x Remedy", 0x25c, 2),
    chest("Airship", 4, 1, "Ether", 0x25a, 3),
    chest("Airship", 4, 2, "2x Ether", 0x25a, 7),
    chest("Airship", 4, 3, "3x Ether", 0x25b, 3),
    chest("Airship", 4, 4, "3x Turbo Ether", 0x25b, 7),
    chest("Airship", 4, 5, "4x Turbo Ether", 0x25c, 3),
    chest("Besaid", 1, 1, "Hi-Potion", 0x3bb, 4),
    chest("Besaid", 1, 2, "2x Hi-Potion", 0x3bb, 5),
    chest("Besaid", 1, 3, "X-Potion", 0x3bb, 6),
    chest("Besaid", 1, 5, "2x X-Potion", 0x3bb, 7),
    chest("Besaid", 2, 1, "1,000 gil", 0x3bc, 0),
    chest("Besaid", 2, 2, "1,500 gil", 0x3bc, 1),
    chest("Besaid", 2, 3, "2,500 gil", 0x3bc, 2),
    chest("Besaid", 2, 5, "3,500 gil", 0x3bc, 3),
    chest("Besaid", 3, 0, "Raging Giant", 0x3bb, 0),
    chest("Besaid", 4, 1, "2x Chocobo Wing", 0x3bd, 2),
    chest("Besaid", 4, 2, "Wall Ring", 0x3bd, 3),
    chest("Besaid", 4, 3, "Moon Bracer", 0x3bd, 4),
    chest("Besaid", 4, 5, "Twilight Rain", 0x3bd, 5),
    chest("Besaid", 5, 1, "2x Potion", 0x3ba, 0),
    chest("Besaid", 5, 2, "3x Potion", 0x3ba, 1),
    chest("Besaid", 5, 3, "2x Hi-Potion", 0x3ba, 2),
    chest("Besaid", 5, 5, "Mega-Potion", 0x3ba, 3),
    chest("Besaid", 6, 1, "Ether", 0x3ba, 4),
    chest("Besaid", 6, 2, "2x Ether", 0x3ba, 5),
    chest("Besaid", 6, 3, "3x Ether", 0x3ba, 6),
    chest("Besaid", 6, 5, "4x Ether", 0x3ba, 7),
    chest("Besaid", 7, 3, "Favorite Outfit", 0x3bc, 4),
    chest("Besaid", 7, 5, "2x Mega Phoenix", 0x3bc, 5),
    chest("Besaid", 8, 3, "2x Mana Spring", 0x3bc, 6),
    chest("Besaid", 8, 5, "3x Mana Spring", 0x3bc, 7),
    chest("Besaid", 9, 3, "NulFrost Ring", 0x3bd, 0),
    chest("Besaid", 9, 5, "3x Stamina Spring", 0x3bd, 1),
    chest("Bevelle", 1, 2, "3,000 gil", 0x39e, 1),
    chest("Bevelle", 1, 3, "5,000 gil", 0x39e, 2),
    chest("Bevelle", 1, 5, "10,000 gil", 0x39e, 3),
    chest("Bevelle", 2, 2, "3x Remedy", 0x39e, 5),
    chest("Bevelle", 2, 3, "Oath Veil", 0x39e, 6),
    chest("Bevelle", 2, 5, "Crystal Gloves", 0x39e, 7),
    chest("Bevelle", 3, 2, "8x Potion", 0x3a3, 1),
    chest("Bevelle", 3, 3, "9x Potion", 0x3a3, 2),
    chest("Bevelle", 3, 5, "10x Potion", 0x3a3, 3),
    chest("Bevelle", 4, 2, "4x Phoenix Down", 0x3a3, 5),
    chest("Bevelle", 4, 3, "5x Phoenix Down", 0x3a3, 6),
    chest("Bevelle", 4, 5, "8x Phoenix Down", 0x3a3, 7),
    chest("Bevelle", 5, 2, "4x Hi-Potion", 0x3a4, 1),
    chest("Bevelle", 5, 3, "5x Hi-Potion", 0x3a4, 2),
    chest("Bevelle", 5, 5, "6x Hi-Potion", 0x3a4, 3),
    chest("Bevelle", 6, 2, "3x Remedy", 0x3a4, 5),
    chest("Bevelle", 6, 3, "4x Remedy", 0x3a4, 6),
    chest("Bevelle", 6, 5, "5x Remedy", 0x3a4, 7),
    chest("Bevelle", 7, 2, "Chocobo Feather", 0x3a5, 1),
    chest("Bevelle", 7, 3, "2x Chocobo Feather", 0x3a5, 2),
    chest("Bevelle", 7, 5, "3x Chocobo Feather", 0x3a5, 3),
    chest("Bevelle", 8, 0, "Hypno Crown", 0x399, 1),
    chest("Bevelle", 9, 0, "Electrocutioner", 0x399, 2),
    chest("Bevelle", 10, 0, "Cat's Bell", 0x399, 0),
    chest("Bevelle", 11, 0, "Downtrodder", 0x399, 4),
    chest("Bevelle", 12, 0, "Ribbon", 0x39a, 3),
    chest("Bevelle", 13, 0, "Wring", 0x399, 6),
    chest("Bevelle", 14, 2, "Glass Buckle", 0x3a1, 5),
    chest("Bevelle", 14, 3, "Faerie Earrings", 0x3a1, 6),
    chest("Bevelle", 14, 5, "Oath Veil", 0x3a1, 7),
    chest("Bevelle", 15, 2, "Pearl Necklace", 0x3a2, 1),
    chest("Bevelle", 15, 3, "Beaded Brooch", 0x3a2, 2),
    chest("Bevelle", 15, 5, "White Lore", 0x3a2, 3),
    chest("Bevelle", 16, 2, "500 gil", 0x3a2, 5),
    chest("Bevelle", 16, 3, "800 gil", 0x3a2, 6),
    chest("Bevelle", 16, 5, "1,200 gil", 0x3a2, 7),
    chest("Bevelle", 17, 0, "Bloodlust", 0x39a, 2),
    chest("Bevelle", 18, 2, "5x Phoenix Down", 0x3a6, 5),
    chest("Bevelle", 18, 3, "6x Phoenix Down", 0x3a6, 6),
    chest("Bevelle", 18, 5, "8x Phoenix Down", 0x3a6, 7),
    chest("Bevelle", 19, 2, "4x Ether", 0x3a5, 5),
    chest("Bevelle", 19, 3, "5x Ether", 0x3a5, 6),
    chest("Bevelle", 19, 5, "6x Ether", 0x3a5, 7),
    chest("Bevelle", 20, 2, "4x Remedy", 0x3a6, 1),
    chest("Bevelle", 20, 3, "5x Remedy", 0x3a6, 2),
    chest("Bevelle", 20, 5, "6x Remedy", 0x3a6, 3),
    chest("Bevelle", 21, 0, "Dark Knight", 0x399, 3),
    chest("Bevelle", 22, 2, "Hi-Potion", 0x3a7, 1),
    chest("Bevelle", 22, 3, "Remedy", 0x3a7, 2),
    chest("Bevelle", 22, 5, "Dispel Tonic", 0x3a7, 3),
    chest("Bikanel", 1, 5, "Horn of Plenty", 0x36a, 5),
    chest("Kilika", 1, 5, "Ether", 0x368, 4),
    chest("Kilika", 2, 5, "X-Potion", 0x368, 5),
    chest("Kilika", 3, 5, "Mega-Potion", 0x368, 6),
    chest("Kilika", 4, 5, "Megalixir", 0x368, 7),
    chest("Kilika", 5, 5, "Regen Bangle", 0x369, 0),
    chest("Kilika", 6, 0, "Wall Ring", 0x369, 1),
    chest("Kilika", 7, 5, "2x Ether", 0x369, 2),
    chest("Kilika", 8, 5, "Cat's Bell", 0x369, 3),
    chest("Kilika", 9, 5, "Wizard Bracelet", 0x369, 4),
    chest("Kilika", 10, 5, "Samurai", 0x369, 5),
    chest("Kilika", 11, 0, "Samurai", 0x369, 6),
    chest("Kilika", 12, 1, "Ether", 0x364, 0),
    chest("Kilika", 12, 2, "Turbo Ether", 0x364, 1),
    chest("Kilika", 12, 3, "Ether", 0x364, 2),
    chest("Kilika", 12, 5, "Ether", 0x364, 3),
    chest("Kilika", 13, 1, "Mana Tablet", 0x364, 4),
    chest("Kilika", 13, 2, "2x Mana Tablet", 0x364, 5),
    chest("Kilika", 13, 3, "2x Mana Tablet", 0x364, 6),
    chest("Kilika", 13, 5, "2x Mana Tablet", 0x364, 7),
    chest("Kilika", 14, 1, "2x Antidote", 0x365, 0),
    chest("Kilika", 14, 3, "3x Antidote", 0x365, 1),
    chest("Kilika", 14, 5, "Remedy", 0x365, 2),
    chest("Kilika", 15, 1, "2x Eye Drops", 0x365, 3),
    chest("Kilika", 15, 3, "3x Eye Drops", 0x365, 4),
    chest("Kilika", 15, 5, "Remedy", 0x365, 5),
    chest("Kilika", 16, 1, "Phoenix Down", 0x365, 6),
    chest("Kilika", 16, 3, "2x Phoenix Down", 0x365, 7),
    chest("Kilika", 16, 5, "3x Phoenix Down", 0x366, 0),
    chest("Kilika", 17, 1, "Star Curtain", 0x366, 1),
    chest("Kilika", 17, 3, "Star Curtain", 0x366, 2),
    chest("Kilika", 17, 5, "3x Star Curtain", 0x366, 3),
    chest("Kilika", 18, 1, "2x Holy Water", 0x366, 4),
    chest("Kilika", 18, 3, "3x Holy Water", 0x366, 5),
    chest("Kilika", 18, 5, "Dispel Tonic", 0x366, 6),
    chest("Kilika", 19, 1, "Lunar Curtain", 0x366, 7),
    chest("Kilika", 19, 3, "2x Lunar Curtain", 0x367, 0),
    chest("Kilika", 19, 5, "3x Lunar Curtain", 0x367, 1),
    chest("Kilika", 20, 1, "Light Curtain", 0x367, 2),
    chest("Kilika", 20, 3, "2x Light Curtain", 0x367, 3),
    chest("Kilika", 20, 5, "3x Light Curtain", 0x367, 4),
    chest("Kilika", 21, 1, "Megalixir", 0x367, 5),
    chest("Kilika", 21, 3, "Black Ring", 0x367, 6),
    chest("Kilika", 21, 5, "Arcane Lore", 0x367, 7),
    chest("Kilika", 22, 1, "1,500 gil", 0x368, 0),
    chest("Kilika", 22, 3, "2,000 gil", 0x368, 1),
    chest("Kilika", 22, 5, "3,000 gil", 0x368, 2),
    chest("Kilika", 23, 3, "Bushido Lore", 0x369, 7),
    chest("Luca", 1, 0, "Thunder Spawn", 0xf8a, 0),
    chest("Luca", 2, 1, "2x Lunar Curtain", 0xf8a, 1),
    chest("Luca", 2, 2, "2x Light Curtain", 0xf8a, 2),
    chest("Luca", 2, 3, "3x Lunar Curtain", 0xf8a, 3),
    chest("Luca", 2, 5, "3x Light Curtain", 0xf8a, 5),
    chest("Macalania", 1, 1, "Hi-Potion", 0x259, 0),
    chest("Macalania", 1, 2, "2x Hi-Potion", 0x259, 1),
    chest("Macalania", 1, 3, "X-Potion", 0x259, 2),
    chest("Macalania", 1, 5, "Elixir", 0x259, 3),
    chest("Macalania", 2, 1, "Turbo Ether", 0x39f, 0),
    chest("Macalania", 2, 2, "Silver Bracer", 0x39f, 1),
    chest("Macalania", 2, 3, "Gold Bracer", 0x39f, 2),
    chest("Macalania", 2, 5, "Rune Bracer", 0x39f, 3),
    chest("Macalania", 3, 1, "White Ring", 0x39f, 4),
    chest("Macalania", 3, 2, "Icy Gleam", 0x39f, 5),
    chest("Macalania", 3, 3, "NulFrost Ring", 0x39f, 6),
    chest("Macalania", 3, 5, "Snow Ring", 0x39f, 7),
    chest("Mushroom Rock", 1, 1, "1,000 gil", 0x255, 3),
    chest("Mushroom Rock", 1, 2, "1,500 gil", 0x255, 4),
    chest("Mushroom Rock", 1, 3, "2,000 gil", 0x255, 6),
    chest("Mushroom Rock", 1, 5, "2,500 gil", 0x255, 7),
    chest("Mushroom Rock", 2, 2, "Hi-Potion", 0x255, 5),
    chest("Mushroom Rock", 2, 5, "Mega-Potion", 0x256, 0),
    chest("Mushroom Rock", 3, 1, "Turbo Ether", 0x256, 1),
    chest("Mushroom Rock", 3, 2, "2x Turbo Ether", 0x256, 4),
    chest("Mushroom Rock", 3, 5, "3x Turbo Ether", 0x256, 7),
    chest("Mushroom Rock", 4, 1, "Phoenix Down", 0x256, 2),
    chest("Mushroom Rock", 4, 2, "Phoenix Down", 0x256, 5),
    chest("Mushroom Rock", 4, 5, "Elixir", 0x257, 0),
    chest("Mushroom Rock", 5, 1, "Hi-Potion", 0x256, 3),
    chest("Mushroom Rock", 5, 2, "Ether", 0x256, 6),
    chest("Mushroom Rock", 5, 5, "Elixir", 0x257, 1),
    chest("Mushroom Rock", 6, 1, "Favorite Outfit", 0x257, 2),
    chest("Mushroom Rock", 6, 2, "Shining Bracer", 0x257, 3),
    chest("Mushroom Rock", 6, 5, "Machina Booster", 0x257, 4),
    chest("Mushroom Rock", 7, 1, "Restless Sleep", 0x255, 0),
    chest("Mushroom Rock", 7, 2, "Mythril Bangle", 0x255, 1),
    chest("Mushroom Rock", 7, 5, "Crystal Bangle", 0x255, 2),
    chest("Thunder Plains", 1, 5, "2x Mega-Potion", 0x46a, 3),
    chest("Thunder Plains", 2, 5, "Mana Tonic", 0x46a, 4),
    chest("Thunder Plains", 3, 5, "2x Turbo Ether", 0x46a, 5),
    chest("Thunder Plains", 4, 5, "Elixir", 0x46a, 6),
    chest("Thunder Plains", 5, 5, "Shining Gem", 0x46a, 7),
    chest("Via Infinito", 1, 0, "Cat Nip", 0x39a, 0),
    chest("Via Infinito", 2, 0, "Gold Hairpin", 0x39a, 7),
    chest("Zanarkand", 1, 1, "Mega Phoenix", 0x285, 0),
    chest("Zanarkand", 1, 2, "Dispel Tonic", 0x285, 1),
    chest("Zanarkand", 1, 3, "2x Dispel Tonic", 0x285, 2),
    chest("Zanarkand", 1, 5, "3x Dispel Tonic", 0x285, 4),
    chest("Zanarkand", 2, 1, "Phoenix Down", 0x286, 0),
    chest("Zanarkand", 2, 2, "2x Phoenix Down", 0x286, 1),
    chest("Zanarkand", 2, 3, "3x Phoenix Down", 0x286, 2),
    chest("Zanarkand", 2, 5, "4x Phoenix Down", 0x286, 4),
    chest("Zanarkand", 3, 2, "2x Hi-Potion", 0x287, 1),
    chest("Zanarkand", 3, 3, "3x Hi-Potion", 0x287, 2),
    chest("Zanarkand", 4, 2, "2x Grenade", 0x288, 1),
    chest("Zanarkand", 4, 3, "2x S-Bomb", 0x288, 2),
    chest("Zanarkand", 4, 5, "2x M-Bomb", 0x288, 4),
    chest("Zanarkand", 5, 2, "2x L-Bomb", 0x289, 1),
    chest("Zanarkand", 5, 3, "Stamina Spring", 0x289, 2),
    chest("Zanarkand", 5, 5, "2x Stamina Spring", 0x289, 4),
    chest("Zanarkand", 6, 2, "Remedy", 0x28a, 1),
    chest("Zanarkand", 6, 3, "2x Remedy", 0x28a, 2),
    chest("Zanarkand", 6, 5, "3x Remedy", 0x28a, 4),
    chest("Zanarkand", 7, 1, "2x Remedy", 0x291, 0),
    chest("Zanarkand", 7, 2, "3x Remedy", 0x291, 1),
    chest("Zanarkand", 7, 3, "4x Remedy", 0x291, 2),
    chest("Zanarkand", 8, 1, "Hi-Potion", 0x292, 0),
    chest("Zanarkand", 8, 2, "2x Hi-Potion", 0x292, 1),
    chest("Zanarkand", 8, 3, "3x Hi-Potion", 0x292, 2),
    chest("Zanarkand", 8, 5, "Mega-Potion", 0x292, 4),
    chest("Zanarkand", 9, 1, "Phoenix Down", 0x293, 0),
    chest("Zanarkand", 9, 2, "2x Phoenix Down", 0x293, 1),
    chest("Zanarkand", 9, 3, "3x Phoenix Down", 0x293, 2),
    chest("Zanarkand", 9, 5, "Mega Phoenix", 0x293, 4),
    chest("Zanarkand", 10, 1, "Remedy", 0x294, 0),
    chest("Zanarkand", 10, 2, "2x Remedy", 0x294, 1),
    chest("Zanarkand", 10, 3, "3x Remedy", 0x294, 2),
    chest("Zanarkand", 10, 5, "4x Remedy", 0x294, 4),
    chest("Zanarkand", 11, 1, "Ether", 0x295, 0),
    chest("Zanarkand", 11, 2, "2x Ether", 0x295, 1),
    chest("Zanarkand", 11, 3, "3x Ether", 0x295, 2),
    chest("Zanarkand", 11, 5, "4x Ether", 0x295, 4),
    chest("Zanarkand", 12, 1, "Elixir", 0x296, 0),
    chest("Zanarkand", 12, 2, "2x Elixir", 0x296, 1),
    chest("Zanarkand", 12, 3, "Mythril Bangle", 0x296, 2),
    chest("Zanarkand", 12, 5, "2x Stamina Tablet", 0x296, 4),
    chest("Zanarkand", 13, 2, "Mana Spring", 0x28b, 1),
    chest("Zanarkand", 13, 3, "2x Mana Spring", 0x28b, 2),
    chest("Zanarkand", 14, 2, "Lunar Curtain", 0x28c, 1),
    chest("Zanarkand", 14, 3, "2x Lunar Curtain", 0x28c, 2),
    chest("Zanarkand", 15, 2, "1,000 gil", 0x28d, 1),
    chest("Zanarkand", 15, 3, "2,000 gil", 0x28d, 2),
    chest("Zanarkand", 15, 5, "4,000 gil", 0x28d, 4),
    chest("Zanarkand", 16, 2, "Light Curtain", 0x28e, 1),
    chest("Zanarkand", 16, 3, "2x Light Curtain", 0x28e, 2),
    chest("Zanarkand", 16, 5, "4x Light Curtain", 0x28e, 4),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;
    use crate::story::EVENTS;
    use std::collections::HashSet;

    #[test]
    fn every_chest_has_a_flag_of_its_own() {
        let flags: HashSet<_> = CHESTS.iter().map(|c| (c.offset, c.bit)).collect();
        assert_eq!(flags.len(), CHESTS.len());
        let keys: HashSet<_> = CHESTS.iter().map(|c| (c.place, c.number, c.chapter, c.contents)).collect();
        assert_eq!(keys.len(), CHESTS.len());
        for e in EVENTS.iter().filter(|e| flags.contains(&(e.offset, e.bit.into()))) {
            assert!(e.text.contains("grid") || e.text.contains("Crimson"), "{}", e.text);
        }
    }

    #[test]
    fn a_chest_can_be_closed_again() {
        let mut s = switch();
        let old = s.clone();
        for c in CHESTS {
            let opened = c.opened(&s).unwrap();
            c.set_opened(&mut s, !opened).unwrap();
            assert_eq!(c.opened(&s), Ok(!opened));
            c.set_opened(&mut s, opened).unwrap();
        }
        assert!(s == old);
    }
}
