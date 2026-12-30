//! The fiend tales of the Creature Creator: what each creature has to tell once it has grown up.

use crate::layout::span;
use crate::save::Save;

#[derive(Debug, PartialEq, Eq)]
pub struct Tale {
    pub(crate) bit: usize,
    /// The creature.
    pub name: &'static str,
    /// What the tale can bring, as well as its story.
    pub prize: Option<&'static str>,
}

impl Tale {
    pub fn complete(&self, save: &Save) -> Result<bool, String> {
        save.bit(span!(tales_complete).start, self.bit)
    }

    /// The game counts the tales beside the list.
    pub fn set_complete(&self, save: &mut Save, on: bool) -> Result<(), String> {
        save.set_bit(span!(tales_complete).start, self.bit, on)?;
        save.tales_count = count(save)? as u8;
        Ok(())
    }
}

pub fn count(save: &Save) -> Result<usize, String> {
    TALES.iter().map(|t| t.complete(save).map(usize::from)).sum()
}

const fn t(bit: usize, name: &'static str) -> Tale {
    Tale { bit, name, prize: None }
}

const fn p(bit: usize, name: &'static str, prize: &'static str) -> Tale {
    Tale { bit, name, prize: Some(prize) }
}

/// In the order of their bits. The game's last ending wants all of them.
#[rustfmt::skip]
pub const TALES: [Tale; 184] = [
    t(1, "Sallet"),
    t(2, "Bicocette"),
    t(3, "Barbuta"),
    t(4, "Armet"),
    t(5, "Bascinet"),
    t(6, "Heavy Sallet"),
    t(7, "Zurvan"),
    t(8, "Varan"),
    t(9, "Arast"),
    t(10, "Elder Zurvan"),
    t(11, "Coyote"),
    t(12, "Wild Wolf"),
    t(13, "Killer Hound"),
    t(14, "White Fang"),
    t(15, "Canis Major"),
    p(16, "Lupus", "Sublimator"),
    t(17, "Tindalos"),
    t(18, "Flan Azul"),
    p(19, "Flan Amarillo", "Poison Fang or Lightning Marble or Lightning Gem or 2x Lightning Gem"),
    t(20, "Flan Palido"),
    t(21, "Flan Blanco"),
    p(22, "Flan Rojo", "Freezerburn"),
    p(23, "Flan Azabache", "Rune Bracer"),
    t(24, "Gecko"),
    t(25, "Agama"),
    t(26, "Skink"),
    t(27, "Anole"),
    p(28, "Archaeothyris", "Shining Bracer"),
    t(29, "Lacerta"),
    t(30, "Divebeak"),
    t(31, "Peregrine"),
    t(32, "Aquila"),
    t(33, "Death Dauber"),
    t(34, "Assassin Bee"),
    t(35, "Aculeate"),
    t(36, "Vespa"),
    t(37, "Wasp Queen"),
    t(38, "Ahriman"),
    t(39, "Fly Eye"),
    t(40, "Vertigo"),
    t(41, "Grim Gaze"),
    p(42, "Purpurea", "Glass Buckle"),
    t(43, "Leucophylla"),
    t(44, "Cephalotus"),
    t(45, "Shantak"),
    t(46, "Zu"),
    t(47, "Rukh"),
    t(48, "YSLS-99"),
    t(49, "YSLS-Zero"),
    p(50, "Haunt", "Safety Bit"),
    t(53, "Lich"),
    t(55, "Nashorn"),
    t(56, "Quadricorn"),
    t(57, "Balivarha"),
    t(58, "Lesser Drake"),
    t(59, "Spine Drake"),
    t(60, "Bolt Drake"),
    t(61, "Greater Drake"),
    t(62, "Elder Drake"),
    t(63, "Malboro"),
    t(64, "Great Malboro"),
    p(65, "Gigas", "Kaiser Knuckles"),
    t(66, "Gug"),
    t(67, "Hrimthurs"),
    t(68, "Yellow Elemental"),
    p(69, "White Elemental", "Beaded Brooch"),
    p(70, "Red Elemental", "Megalixir"),
    t(71, "Gold Elemental"),
    t(72, "Blue Elemental"),
    t(73, "Dark Elemental"),
    t(74, "Black Elemental"),
    t(75, "Takouba"),
    t(76, "Barong"),
    t(77, "King Takouba"),
    t(78, "Behemoth"),
    t(79, "Humbaba"),
    t(80, "Protochimera"),
    t(81, "Rhyos"),
    t(82, "Coeurl"),
    t(83, "Queen Coeurl"),
    t(84, "Machina Ranger"),
    t(85, "Machina Hunter"),
    t(86, "Machina Soldier"),
    t(87, "Machina Leader"),
    t(88, "Tomb"),
    t(89, "Monolith"),
    t(90, "Dolmen"),
    t(92, "Scout Machina"),
    t(93, "Guard Machina"),
    t(94, "Assault Machina"),
    t(95, "Killer Machina"),
    t(96, "Iron Giant"),
    t(98, "Kukulcan"),
    t(99, "Gucumatz"),
    t(100, "Chac"),
    t(101, "Adamantoise"),
    t(102, "Adamantortoise"),
    t(103, "Daeva"),
    t(104, "Aka Manah"),
    t(105, "Aeshma"),
    t(106, "Ochu"),
    t(107, "Flailing Ochu"),
    t(108, "Drowsy Ochu"),
    t(109, "YAC-13"),
    t(110, "YAC-62"),
    t(111, "Bomb"),
    t(112, "Detonator"),
    t(113, "Volcano"),
    t(114, "YAU-28"),
    t(115, "YAU-71"),
    t(116, "Cactuar"),
    t(117, "Jumbo Cactuar"),
    t(118, "Stalwart"),
    t(119, "Ironside"),
    p(120, "Bully Cap", "Glass Buckle"),
    t(121, "Mycotoxin"),
    t(122, "Mushroom Cloud"),
    t(123, "Big Bully Cap"),
    t(125, "Jahi"),
    t(127, "Tonberry"),
    p(128, "Mega Tonberry", "Defense Bracer"),
    t(129, "Claret Dragon"),
    t(130, "Zalamander"),
    t(131, "Flame Dragon"),
    t(132, "Recoil"),
    p(133, "Flak Python", "Mortal Shock"),
    p(134, "Viper Sniper", "Faerie Earrings"),
    t(135, "Battlesnake"),
    t(136, "Creeper"),
    t(137, "Hug Bug"),
    t(138, "Hexapod"),
    t(139, "King VERMIN!"),
    t(140, "Insect Matriarch"),
    t(141, "Critical Bug"),
    t(142, "Boris"),
    t(143, "Aranea"),
    t(144, "Goon"),
    t(145, "Mr. Goon"),
    t(146, "Dr. Goon"),
    t(147, "She-Goon"),
    t(148, "Ms. Goon"),
    t(149, "Fem-Goon"),
    t(150, "Sahagin"),
    t(151, "Sahagin Prince"),
    t(152, "Sahagin Chief"),
    t(153, "Haizhe"),
    t(154, "Deep Haizhe"),
    t(155, "Xiphactinus"),
    t(156, "Dinictus"),
    t(157, "Tentacles"),
    t(158, "Ultima Weapon"),
    t(159, "Omega Weapon"),
    t(160, "Paragon"),
    t(161, "Chocobo Eater"),
    t(162, "Anything Eater"),
    t(163, "Shell Shocker"),
    t(164, "Concherer"),
    p(165, "Pop Fry", "Potion or Remedy or Hi-Potion"),
    t(166, "Machina Striker"),
    t(167, "Amorphous Gel"),
    t(168, "Protean Gel"),
    t(169, "Machina Panzer"),
    t(170, "Guardian Beast"),
    t(171, "Azi Dahaka"),
    t(172, "Chocobo"),
    t(173, "Ormi"),
    t(174, "Logos"),
    t(175, "Leblanc"),
    t(176, "Brother"),
    t(177, "Buddy"),
    t(178, "Auron"),
    t(179, "Kimahri"),
    t(180, "Lulu"),
    t(181, "????"),
    t(182, "Seymour"),
    t(183, "Baralai"),
    t(184, "Nooj"),
    t(185, "Gippal"),
    t(186, "Garik Ronso"),
    t(187, "Yaibal"),
    t(188, "Lucil"),
    t(189, "Elma"),
    t(190, "Trema"),
    p(191, "Almighty Shinra", "Last Resort"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn the_count_follows_the_list() {
        let mut s = switch();
        for (i, t) in TALES.iter().enumerate() {
            t.set_complete(&mut s, true).unwrap();
            assert_eq!((usize::from(s.tales_count), t.complete(&s)), (i + 1, Ok(true)), "{}", t.name);
        }
        TALES[5].set_complete(&mut s, false).unwrap();
        assert_eq!((s.tales_count, TALES[5].complete(&s)), (183, Ok(false)));
    }
}
