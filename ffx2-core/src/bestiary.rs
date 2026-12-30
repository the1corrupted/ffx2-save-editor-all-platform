//! What Shinra's computer on the airship knows: the monsters that were met and defeated, and the people.
//!
//! The monsters are those that the game goes through for the list's prize, in its order. It wants an Oversoul of each.

use crate::layout::span;
use crate::save::Save;

/// How well a monster is known. Each includes the ones before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    Met,
    Defeated,
    /// Defeated in Oversoul.
    Oversoul,
}

impl Known {
    pub const ALL: [Known; 3] = [Known::Met, Known::Defeated, Known::Oversoul];

    pub(crate) fn offset(self) -> usize {
        match self {
            Known::Met => span!(monsters_met).start,
            Known::Defeated => span!(monsters_defeated).start,
            Known::Oversoul => span!(monsters_defeated_oversoul).start,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Monster {
    /// The game's number for it.
    pub(crate) id: usize,
    pub name: &'static str,
}

impl Monster {
    pub fn known(&self, save: &Save, how: Known) -> Result<bool, String> {
        save.bit(how.offset(), self.id)
    }

    /// Turning one on turns on the ones before it, and turning it off turns off the ones after it.
    pub fn set_known(&self, save: &mut Save, how: Known, on: bool) -> Result<(), String> {
        for k in Known::ALL {
            if if on { k as u8 <= how as u8 } else { k as u8 >= how as u8 } {
                save.set_bit(k.offset(), self.id, on)?;
            }
        }
        Ok(())
    }
}

pub fn count(save: &Save, how: Known) -> Result<usize, String> {
    let known: Vec<bool> = MONSTERS.iter().map(|m| m.known(save, how)).collect::<Result<_, _>>()?;
    Ok(known.into_iter().filter(|&k| k).count())
}

/// Whether a profile of this person can be read, by the place in `PEOPLE`.
pub fn person(save: &Save, index: usize) -> Result<bool, String> {
    PEOPLE.get(index).ok_or("there is no such person")?;
    save.bit(span!(people_met).start, index)
}

pub fn set_person(save: &mut Save, index: usize, on: bool) -> Result<(), String> {
    PEOPLE.get(index).ok_or("there is no such person")?;
    save.set_bit(span!(people_met).start, index, on)
}

/// In the order of their bits.
pub const PEOPLE: [&str; 49] = [
    "Auron",
    "Brother",
    "Isaaru",
    "Ormi",
    "Elma",
    "O'aka",
    "The Aurochs",
    "Garik",
    "Gippal",
    "Kinoc",
    "Kimahri",
    "Clasko",
    "Logos",
    "Seymour",
    "Jecht",
    "Shelinda",
    "Cid",
    "Shuyin",
    "Shinra",
    "Buddy",
    "Chappu",
    "Tobli",
    "Dona",
    "Trema",
    "Tromell",
    "Nhadala",
    "Nooj",
    "Paine",
    "Pacce",
    "Baralai",
    "Barthello",
    "Calli",
    "Braska",
    "Beclem",
    "Benzo",
    "Barkeep and Darling",
    "Maroda",
    "Maechen",
    "Yaibal",
    "Yuna",
    "Lian and Ayde",
    "Rikku",
    "Rin",
    "Lulu",
    "Lucil",
    "Leblanc",
    "Lenne",
    "Wakka",
    "Wantz",
];

const fn m(id: usize, name: &'static str) -> Monster {
    Monster { id, name }
}

pub const MONSTERS: [Monster; 131] = [
    m(1, "Sallet"),
    m(2, "Bicocette"),
    m(3, "Barbuta"),
    m(4, "Armet"),
    m(5, "Bascinet"),
    m(294, "Heavy Sallet"),
    m(9, "Coyote"),
    m(10, "Wild Wolf"),
    m(11, "Killer Hound"),
    m(12, "White Fang"),
    m(13, "Canis Major"),
    m(14, "Lupus"),
    m(15, "Tindalos"),
    m(28, "Divebeak"),
    m(29, "Peregrine"),
    m(30, "Aquila"),
    m(149, "Tentacles"),
    m(22, "Gecko"),
    m(23, "Agama"),
    m(24, "Skink"),
    m(25, "Anole"),
    m(26, "Archaeothyris"),
    m(27, "Lacerta"),
    m(31, "Death Dauber"),
    m(32, "Assassin Bee"),
    m(33, "Aculeate"),
    m(34, "Vespa"),
    m(273, "Wasp Queen"),
    m(16, "Flan Azul"),
    m(17, "Flan Amarillo"),
    m(18, "Flan Palido"),
    m(19, "Flan Blanco"),
    m(20, "Flan Rojo"),
    m(21, "Flan Azabache"),
    m(39, "Purpurea"),
    m(40, "Leucophylla"),
    m(41, "Cephalotus"),
    m(144, "Sahagin"),
    m(220, "Sahagin Prince"),
    m(274, "Sahagin Chief"),
    m(50, "Nashorn"),
    m(51, "Quadricorn"),
    m(52, "Balivarha"),
    m(35, "Ahriman"),
    m(36, "Fly Eye"),
    m(37, "Vertigo"),
    m(38, "Grim Gaze"),
    m(63, "Yellow Elemental"),
    m(64, "White Elemental"),
    m(65, "Red Elemental"),
    m(66, "Gold Elemental"),
    m(67, "Blue Elemental"),
    m(68, "Dark Elemental"),
    m(69, "Black Elemental"),
    m(70, "Takouba"),
    m(71, "Barong"),
    m(276, "King Takouba"),
    m(74, "Protochimera"),
    m(75, "Rhyos"),
    m(62, "Hrimthurs"),
    m(60, "Gigas"),
    m(61, "Gug"),
    m(42, "Shantak"),
    m(43, "Zu"),
    m(231, "Rukh"),
    m(53, "Lesser Drake"),
    m(54, "Spine Drake"),
    m(55, "Bolt Drake"),
    m(56, "Greater Drake"),
    m(57, "Elder Drake"),
    m(88, "Kukulcan"),
    m(89, "Gucumatz"),
    m(239, "Chac"),
    m(109, "Bully Cap"),
    m(110, "Mycotoxin"),
    m(111, "Mushroom Cloud"),
    m(277, "Big Bully Cap"),
    m(145, "Haizhe"),
    m(146, "Deep Haizhe"),
    m(44, "Sand Worm"),
    m(45, "Earth Worm"),
    m(147, "Xiphactinus"),
    m(148, "Dinictus"),
    m(158, "Amorphous Gel"),
    m(159, "Protean Gel"),
    m(72, "Behemoth"),
    m(73, "Humbaba"),
    m(122, "Flame Dragon"),
    m(121, "Zalamander"),
    m(120, "Claret Dragon"),
    m(92, "Ochu"),
    m(238, "Drowsy Ochu"),
    m(93, "Flailing Ochu"),
    m(76, "Coeurl"),
    m(77, "Queen Coeurl"),
    m(108, "Stalwart"),
    m(230, "Ironside"),
    m(58, "Malboro"),
    m(59, "Great Malboro"),
    m(96, "Bomb"),
    m(97, "Detonator"),
    m(98, "Volcano"),
    m(85, "Iron Giant"),
    m(87, "Gemini"),
    m(132, "Boris"),
    m(221, "Aranea"),
    m(47, "YSLS-Zero"),
    m(46, "YSLS-99"),
    m(155, "Shell Shocker"),
    m(232, "Concherer"),
    m(262, "Georapella"),
    m(263, "Precepts Guard"),
    m(153, "Chocobo Eater"),
    m(154, "Anything Eater"),
    m(90, "Adamantoise"),
    m(229, "Adamantortoise"),
    m(150, "Ultima Weapon"),
    m(151, "Omega Weapon"),
    m(152, "Paragon"),
    m(162, "Guardian Beast"),
    m(163, "Azi Dahaka"),
    m(114, "Tonberry"),
    m(115, "Mega Tonberry"),
    m(126, "Creeper"),
    m(127, "Hug Bug"),
    m(217, "Hexapod"),
    m(128, "King VERMIN!"),
    m(303, "Insect Matriarch"),
    m(304, "Critical Bug"),
    m(106, "Cactuar"),
    m(237, "Jumbo Cactuar"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn an_oversoul_counts_as_met_and_defeated() {
        let mut s = switch();
        let old = s.clone();
        for m in &MONSTERS {
            m.set_known(&mut s, Known::Met, false).unwrap();
            assert!(Known::ALL.iter().all(|&k| m.known(&s, k) == Ok(false)));
            m.set_known(&mut s, Known::Oversoul, true).unwrap();
            assert!(Known::ALL.iter().all(|&k| m.known(&s, k) == Ok(true)));
            m.set_known(&mut s, Known::Defeated, false).unwrap();
            assert_eq!(Known::ALL.map(|k| m.known(&s, k).unwrap()), [true, false, false]);
        }
        assert_eq!((count(&s, Known::Met), count(&s, Known::Defeated)), (Ok(131), Ok(0)));
        let lists = span!(monsters_met).start..span!(monsters_defeated_oversoul).end;
        assert!((0..s.bytes().len()).all(|i| lists.contains(&i) || s.bytes()[i] == old.bytes()[i]));
    }

    #[test]
    fn people_fit_their_field() {
        let mut s = switch();
        for i in 0..PEOPLE.len() {
            set_person(&mut s, i, true).unwrap();
            assert_eq!(person(&s, i), Ok(true));
            set_person(&mut s, i, false).unwrap();
            assert_eq!(person(&s, i), Ok(false));
        }
        assert!(PEOPLE.len() <= 8 * span!(people_met).len());
        assert!(set_person(&mut s, PEOPLE.len(), true).is_err());
    }
}
