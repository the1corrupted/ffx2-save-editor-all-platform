//! A new save, put together from known values at the first point of the story: after the opening in Luca, when the game first
//! lets the player save. Nothing is read from a save.
//!
//! `story::points` supplies the story. The rest is here: what each of the 23 characters starts with, from the game's own table
//! of starting characters (`ply_save`), and what the party has by then. Stats, abilities and what each girl learns next are
//! worked out, as everywhere else in the editor. The values nobody can explain are in `UNEXPLAINED`.
//!
//! `plus` makes a New Game Plus from a save instead.

use crate::abilities::{self, LESSONS};
use crate::fields::{self, Value, CHARACTERS};
use crate::format::SaveFile;
use crate::garment_grids;
use crate::inventory::{self, ACCESSORIES, ITEMS};
use crate::names::{self, DRESSPHERES};
use crate::save::{Save, SAVE_LEN};
use crate::stats;
use crate::story::points;
use crate::text;
use std::io::Write;
use std::path::Path;

/// What a girl has when the game first lets the player save.
struct Girl {
    dressphere: usize,
    experience: u32,
    kills: u32,
    /// Points earned for abilities: the dressphere and the name of the ability, with the points.
    earned: &'static [(&'static str, u16)],
}

const GIRLS: [Girl; 3] = [
    Girl { dressphere: 8, experience: 14, kills: 1, earned: &[("Potshot", 3), ("Samba of Silence", 5)] },
    Girl { dressphere: 11, experience: 55, kills: 3, earned: &[("Pilfer Gil", 30), ("Borrowed Time", 39)] },
    Girl {
        dressphere: 4,
        experience: 55,
        kills: 38,
        earned: &[("Sentinel", 20), ("Flametongue", 20), ("Ice Brand", 3)],
    },
];
/// The places of the first garment grid, First Steps, with the dresspheres that come with it.
const FIRST_STEPS: [(usize, u8); 4] = [(0, 11), (2, 1), (3, 4), (4, 8)];
const PLAY_TIME: u32 = 24 * 60 + 16;
const GIL: u32 = 2541;
const BATTLES: u32 = 14;
/// Potion, Phoenix Down, Budget Grenade and Hi-Potion.
const START_ITEMS: [(usize, u8); 4] = [(0, 28), (6, 7), (16, 20), (1, 2)];
const START_ACCESSORIES: [usize; 3] = [73, 0, 4];
/// The key item and the monsters of the opening: a byte of the list with its bits.
const KEY_ITEM: usize = 36;
const MONSTERS_MET: [(usize, u8); 5] = [(0x10, 0x2E), (0x11, 0x09), (0x21, 2), (0x23, 3), (0x25, 0x20)];
const MONSTERS_DEFEATED: [(usize, u8); 3] = [(0x10, 0x2E), (0x11, 1), (0x23, 1)];
/// Yuna has worn two dresspheres by then, Gunner and Songstress.
const DRESS_UPS: [usize; 2] = [1, 68];
const OAKA_DEBT: i32 = 100_000;
/// Stereo, voices, subtitles, and what else is on in a new game.
const CONFIG: u32 = 0x12761;

/// The name of a character, a number that goes with where it starts, and what stats it has.
struct Other {
    name: &'static str,
    number: u16,
    kind: Kind,
}

enum Kind {
    /// The part of a special dressphere: whose, and its number.
    Part(usize, usize),
    /// A companion of the Trainer dressphere, with the experience of its next level.
    Companion(u32),
    /// Nobody seems to use these.
    Spare,
    /// A place for a monster of the Creature Creator, the same way.
    Monster(u32),
}

/// Characters 4 to 23. The names are those of the English version.
const OTHERS: [Other; 20] = [
    Other { name: "Right Pistil", number: 0x5D, kind: Kind::Part(0, 16) },
    Other { name: "Left Pistil", number: 0x5D, kind: Kind::Part(0, 17) },
    Other { name: "Smasher-R", number: 0x58, kind: Kind::Part(1, 19) },
    Other { name: "Crusher-L", number: 0x55, kind: Kind::Part(1, 20) },
    Other { name: "Dextral Wing", number: 0x2E, kind: Kind::Part(2, 22) },
    Other { name: "Sinistral Wing", number: 0x2E, kind: Kind::Part(2, 23) },
    Other { name: "Kogoro", number: 0x36, kind: Kind::Companion(4) },
    Other { name: "Ghiki", number: 0x1C, kind: Kind::Companion(4) },
    Other { name: "Flurry", number: 0x31, kind: Kind::Companion(5) },
    Other { name: "Gullwings", number: 0x36, kind: Kind::Spare },
    Other { name: "?", number: 0x0A, kind: Kind::Spare },
    Other { name: "?", number: 0x0A, kind: Kind::Spare },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(4) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(4) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(4) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(4) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(4) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(4) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(5) },
    Other { name: "?", number: 0x4D, kind: Kind::Monster(5) },
];
/// The same number for Yuna, Rikku and Paine.
const NUMBERS: [u16; 3] = [0x28, 0x2D, 0x29];
/// Maximum HP and MP, and the stats from Strength to Luck, of a companion or a spare character.
const COMPANION: [u32; 10] = [121, 19, 13, 12, 12, 12, 50, 120, 2, 12];
const MONSTER: [u32; 10] = [1, 1, 5, 5, 5, 5, 1, 1, 0, 1];

/// Where the party probably stands on the bridge, in front of the save sphere.
const POSITION: [f32; 3] = [6.01, -2.25, 191.06];
/// Deaths of four characters that the party never has. They grow with the number of battles.
const DEATHS: [(usize, u32); 4] = [(12, 13), (13, 13), (14, 8), (15, 8)];
/// Bytes that are the same in all saves looked at, in all from a first playthrough, or in all from the save sphere of the bridge,
/// and that nobody can explain.
const UNEXPLAINED: [(usize, &[u8]); 12] = [
    (0x0001D, &[1]),
    (0x0006A, &[1]),
    (0x000ED, &[1, 2, 3, 4, 5, 6, 7]),
    (0x00110, &[2]),
    (0x0826A, &[1]),
    (0x082EA, &[1]),
    (0x0836A, &[1]),
    (0x00004, &[1]),
    (0x00028, &[1]),
    (0x000E8, &[0xFF; 4]),
    (0x000F8, &[4]),
    (0x01198, &[1]),
];

/// A save of a new game, for the PC version.
pub fn create() -> Result<Save, String> {
    let mut save = Save::from_bytes(&[0; SAVE_LEN])?;
    points::forget_scenes(&mut save)?;
    for (offset, bytes) in UNEXPLAINED {
        save.set(offset, bytes)?;
    }
    for bag in [ITEMS, ACCESSORIES] {
        bag.clear(&mut save)?;
    }
    party(&mut save)?;
    others(&mut save)?;
    points::all().first().ok_or("no first point")?.apply(&mut save)?;
    // A flag of the opening, which the developers' playthrough has and the saves of players don't.
    save.set_bit(0x0025F, 2, false)?;
    for (i, n) in POSITION.into_iter().enumerate() {
        save.set(0x000DC + 4 * i, &n.to_le_bytes())?;
    }
    save.event_skip_place[0] = save.room;
    save.event_skip[0].set(12);
    save.light.set(12);
    for (who, deaths) in DEATHS {
        save.guests[who].deaths.set(deaths);
    }
    // The game works the completion out later, on the airship.
    save.completion.set(0);
    save.oaka_debt.set(OAKA_DEBT as f32);

    save.save_number.set(1);
    save.shown_party = [0, 1, 2];
    save.shown_times_finished.set(1);
    save.times_finished.set(1);
    save.battle_status = 2;
    save.party_set_aside = [0, 0xFF, 0xFF, 0xFF, 0];
    save.play_time_seconds.set(PLAY_TIME);
    save.gil.set(GIL);
    save.battles.set(BATTLES);
    save.config.set(CONFIG);
    save.atb_speed = 1;
    save.extended_party = std::array::from_fn(|i| if i < 3 { i as u8 } else { 0xFF });
    save.scene_counts[0].set(525);
    save.scene_counts[1].set(0x0AFB_F574);
    (save.item_map_position[0], save.item_map_position[1]) = (118.into(), 201.into());
    for (slot, (item, count)) in [(0x2000, 10), (0x2006, 3)].into_iter().enumerate() {
        save.battle_items[slot].set(item);
        save.battle_item_counts[slot] = count;
    }
    for f in fields::all().iter().filter(|f| f.header_copy.is_some()) {
        f.update_header_copy(&mut save)?;
    }
    save.update_crc();
    Ok(save)
}

/// A New Game Plus from a save, at the same point. This follows what [guides] say about it: levels, greens and key items go,
/// apart from the key items that abilities need, and so does the way the first garment grid was laid out. Everything else that the
/// party has stays. No save shows how the game itself does it.
///
/// [guides]: https://finalfantasy.fandom.com/wiki/New_Game_Plus
pub fn plus(old: &Save) -> Result<Save, String> {
    let mut save = old.clone();
    let needed = |item: usize| LESSONS.iter().flat_map(|l| l.iter()).any(|l| l.needs.contains(&(0x7000 + item as u16)));
    for item in (0..names::KEY_ITEMS.len()).filter(|&i| i != KEY_ITEM && !needed(i)) {
        inventory::set_key_item(&mut save, item, false)?;
    }
    inventory::set_key_item(&mut save, KEY_ITEM, true)?;
    points::new_game_plus(&mut save)?;
    for name in ["pahsana_greens", "mimett_greens", "sylkis_greens", "gysahl_greens"] {
        fields::find(name)?.write(&mut save, Value::Int(0))?;
    }
    save.grid_spheres[0].fill(0);
    inventory::set_garment_grid(&mut save, 0, true)?;
    for (place, sphere) in FIRST_STEPS {
        if inventory::dressphere(&save, sphere.into())? == 0 {
            inventory::set_dressphere(&mut save, sphere.into(), 1)?;
        }
        save.grid_spheres[0][place] = sphere;
    }
    for (who, girl) in GIRLS.iter().enumerate() {
        for slot in 0..2 {
            stats::set_accessory(&mut save, who, slot, None)?;
        }
        stats::set_garment_grid(&mut save, who, 0)?;
        stats::set_dressphere(&mut save, who, 0x5000 + girl.dressphere as u32)?;
        stats::set_experience(&mut save, who, girl.experience)?;
        stats::recalculate(&mut save, who)?;
        let c = &mut save.party[who];
        (c.hp, c.mp) = (c.max_hp, c.max_mp);
    }
    let finished = save.times_finished.get().saturating_add(1).min(99);
    save.times_finished.set(finished);
    save.shown_times_finished.set(finished);
    for f in fields::all().iter().filter(|f| f.header_copy.is_some()) {
        f.update_header_copy(&mut save)?;
    }
    save.update_crc();
    Ok(save)
}

/// The most saves that the game lists, going by FFX, which is the same on disk.
const LAST: u16 = 199;

/// The lowest number that no save in the folder has, as a file name. `ffx2_000` is left out, as the game has its autosave there.
pub fn free_name(folder: &Path) -> Option<String> {
    (1..=LAST).map(|n| format!("ffx2_{n:03}")).find(|name| std::fs::symlink_metadata(folder.join(name)).is_err())
}

/// The next free name above this one in its folder, to save a copy as: `ffx2_005` for `ffx2_002` if 3 and 4 are taken. A
/// name without a number, or one with no free name above it, is the same again. But none is ever number 0, which the game's
/// autosave has: then there is no room.
pub fn next_name(path: &Path) -> Option<String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (start, number) = name.split_at(name.len() - digits);
    let folder = path.parent().unwrap_or(Path::new(""));
    let above = number.parse::<u16>().ok().filter(|_| digits == 3).unwrap_or(LAST);
    let mut names = (above.saturating_add(1)..=LAST).map(|n| format!("{start}{n:03}"));
    let free = names.find(|n| std::fs::symlink_metadata(folder.join(n)).is_err());
    free.or_else(|| (above != 0).then(|| name.to_string()))
}

/// Write a new file. One that is there already stays as it is, and this fails.
pub fn write_new(path: &Path, file: &SaveFile) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut out = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(failed)?;
    out.write_all(&file.to_bytes()).and_then(|()| out.sync_all()).map_err(|e| {
        // This one is new, and only half written.
        let _ = std::fs::remove_file(path);
        failed(e)
    })
}

/// Yuna, Rikku and Paine, and what they own.
fn party(save: &mut Save) -> Result<(), String> {
    for (item, count) in START_ITEMS {
        ITEMS.set(save, item, count)?;
        // One bit for each item. In a new game, those that the party has.
        save.item_check[item / 8] |= 1 << (item % 8);
    }
    for accessory in START_ACCESSORIES {
        ACCESSORIES.set(save, accessory, 1)?;
    }
    inventory::set_garment_grid(save, 0, true)?;
    for (place, sphere) in FIRST_STEPS {
        inventory::set_dressphere(save, sphere.into(), 1)?;
        save.grid_spheres[0][place] = sphere;
    }
    inventory::set_key_item(save, KEY_ITEM, true)?;
    for (at, bits) in MONSTERS_MET {
        save.monsters_met[at] = bits;
    }
    for (at, bits) in MONSTERS_DEFEATED {
        save.monsters_defeated[at] = bits;
    }
    save.party_1 = 0;
    save.party_2 = 1;
    save.party_3 = 2;
    for at in DRESS_UPS {
        save.dress_ups[at] = 1;
    }
    for (who, girl) in GIRLS.iter().enumerate() {
        stats::set_dressphere(save, who, 0x5000 + girl.dressphere as u32)?;
        stats::set_experience(save, who, girl.experience)?;
        stats::recalculate(save, who)?;
        let c = &mut save.party[who];
        (c.hp, c.mp) = (c.max_hp, c.max_mp);
        c.kills.set(girl.kills);
        c.command.set(3);
        c.party_flags = 0x11;
        start_abilities(save, who, who)?;
        for (name, points) in girl.earned {
            let lesson = LESSONS[girl.dressphere].iter().chain(LESSONS[1]);
            let id =
                lesson.map(|l| l.ability).find(|&id| abilities::need_name(id) == *name).ok_or("no such ability")?;
            abilities::set_points(save, who, id, *points)?;
        }
        abilities::fix_learning(save, who)?;
        garment_grids::stand_right(save, who);
    }
    Ok(())
}

/// The abilities that `owner` knows from the start, for one of the first nine characters.
fn start_abilities(save: &mut Save, character: usize, owner: usize) -> Result<(), String> {
    for sphere in abilities::spheres(owner) {
        for l in LESSONS[sphere].iter().filter(|l| l.start) {
            let cost = abilities::ability(l.ability).map_or(0, |a| a.cost);
            abilities::set_points(save, character, l.ability, cost)?;
        }
    }
    Ok(())
}

/// The names of all 23 characters, and the records of those who aren't Yuna, Rikku or Paine.
fn others(save: &mut Save) -> Result<(), String> {
    let mut start = 0;
    let all =
        CHARACTERS.iter().zip(NUMBERS).map(|(&name, n)| (name, n)).chain(OTHERS.iter().map(|o| (o.name, o.number)));
    for (i, (name, number)) in all.enumerate() {
        let name = text::encode(name);
        save.names[i][..name.len()].copy_from_slice(&name);
        save.names[i][38..].copy_from_slice(&[1, 1]);
        let c = if i < 3 { &mut save.party[i] } else { &mut save.guests[i - 3] };
        c.name_start.set(start);
        c.name_number.set(number);
        start += name.len() as u16 + 1;
    }
    for (i, other) in OTHERS.iter().enumerate() {
        let (values, next) = match other.kind {
            // Worked out below, from the level of their girl.
            Kind::Part(..) => (MONSTER, 0),
            Kind::Companion(next) => (COMPANION, next),
            Kind::Spare => (COMPANION, 0),
            Kind::Monster(next) => (MONSTER, next),
        };
        let c = &mut save.guests[i];
        stats::store(c, values);
        c.next_level_exp.set(next);
        if !matches!(other.kind, Kind::Spare) {
            (c.hp, c.mp) = (c.max_hp, c.max_mp);
        }
        c.previous_dressphere.set(0x5000);
        match other.kind {
            Kind::Part(_, sphere) => {
                c.party_flags = 1;
                c.dressphere.set(0x5000 + sphere as u16);
                c.previous_dressphere.set(0x5000 + sphere as u16);
                c.ability_type[2].set(3);
            }
            Kind::Companion(_) => {
                c.level = 1;
                c.party_flags = 1;
                c.command.set(3);
            }
            Kind::Spare => {
                c.level = 1;
                c.command.set(8);
            }
            Kind::Monster(_) => c.level = 1,
        }
    }
    // The parts of special dresspheres have their owner's abilities, as they are before she earns any points.
    for (i, other) in OTHERS.iter().enumerate() {
        let Kind::Part(owner, _) = other.kind else { continue };
        let mut fresh = Save::from_bytes(&[0; SAVE_LEN])?;
        start_abilities(&mut fresh, owner, owner)?;
        abilities::fix_learning(&mut fresh, owner)?;
        start_abilities(save, i + 3, owner)?;
        stats::settle_part(save, i + 3);
        let row = |who: usize| who * DRESSPHERES.len()..(who + 1) * DRESSPHERES.len();
        save.learning[row(i + 3)].copy_from_slice(&fresh.learning[row(owner)]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::{self, Level};
    use crate::fixtures;
    use crate::fixtures::Folder;
    use crate::save::CrcStatus;

    #[test]
    fn a_new_save_is_sound_and_at_the_start_of_the_story() {
        let save = create().unwrap();
        assert!(matches!(save.crc_status(), CrcStatus::Valid(_)));
        assert_eq!(points::closest(&save), Some(0));
        let risks: Vec<_> = checks::list(&save).unwrap().into_iter().filter(|p| p.level == Level::Risk).collect();
        assert!(risks.is_empty(), "{risks:?}");
        assert!((0..3).all(|who| stats::agree(&save, who) && stats::level_agrees(&save, who)));
        assert_eq!(fields::character_name(&save, 0).unwrap(), "Yuna");
    }

    /// What is the same in all real saves from the save sphere of the bridge that were looked at, and in the two here.
    #[test]
    fn a_new_save_has_what_real_ones_have_there() {
        let new = create().unwrap();
        let same = [0x28..0x2C, 0x40..0x42, 0xE8..0xEC, 0xF8..0xFA, 0x1198..0x119A];
        for real in [fixtures::pc(), fixtures::switch()] {
            for at in same.clone() {
                assert_eq!(new.bytes()[at.clone()], real.bytes()[at.clone()], "{at:x?}");
            }
            assert_eq!(new.bit(0x25F, 2), real.bit(0x25F, 2));
            // The party stands within a few steps of there.
            for (i, n) in POSITION.into_iter().enumerate() {
                let there = f32::from_bits(real.uint(0xDC + 4 * i, 4).unwrap());
                assert!((there - n).abs() < 10.0, "{there}");
            }
            assert_eq!((real.room_again, real.spawn_point_again), (real.room, real.spawn_point));
        }
    }

    #[test]
    fn a_new_game_plus_keeps_what_guides_say_it_keeps() {
        for old in [fixtures::pc(), fixtures::switch()] {
            let mut old = old;
            points::all()[151].apply(&mut old).unwrap();
            stats::set_level(&mut old, 0, 70).unwrap();
            let new = plus(&old).unwrap();
            assert_eq!((points::closest(&new), stats::level(&new, 0)), (Some(0), 2));
            assert!(new.gil == old.gil && new.dresspheres == old.dresspheres && new.scenes_unseen == old.scenes_unseen);
            assert!(new.ability_points[0].commands == old.ability_points[0].commands);
            assert!(new.items == old.items && new.grid_spheres[1..] == old.grid_spheres[1..]);
            let risks = |s: &Save| checks::list(s).unwrap().into_iter().filter(|p| p.level == Level::Risk).count();
            assert!(risks(&new) <= risks(&old), "{:?}", checks::list(&new).unwrap());
        }
    }

    #[test]
    fn new_files_never_replace_one() {
        let dir = fixtures::Folder::new("new-save");
        std::fs::write(dir.join("ffx2_001"), "mine").unwrap();
        let name = free_name(&dir).unwrap();
        assert_eq!(name, "ffx2_002");
        let file = SaveFile::for_pc(create().unwrap());
        write_new(&dir.join(&name), &file).unwrap();
        assert!(SaveFile::open(&dir.join(&name)).unwrap() == file);
        assert!(write_new(&dir.join("ffx2_001"), &file).is_err());
        assert_eq!(std::fs::read(dir.join("ffx2_001")).unwrap(), b"mine");
        assert_eq!(free_name(&dir).unwrap(), "ffx2_003");
    }

    /// A real save from the start of a game on Steam. What the game sets up itself is the same there.
    #[test]
    fn characters_and_abilities_are_as_in_a_real_early_save() {
        let (new, real) = (create().unwrap(), fixtures::pc());
        for i in 0..23 {
            assert_eq!(new.names[i][38..], real.names[i][38..], "{i}");
        }
        assert_eq!(new.names[..13], real.names[..13]);
        for (new, real) in new.guests.iter().zip(&real.guests).skip(6) {
            assert_eq!(
                (new.name_start, new.name_number, new.next_level_exp, new.hp, new.max_hp, new.strength, new.level),
                (
                    real.name_start,
                    real.name_number,
                    real.next_level_exp,
                    real.hp,
                    real.max_hp,
                    real.strength,
                    real.level
                )
            );
        }
        assert!(new.config == real.config && new.rooms_when_saved == real.rooms_when_saved);
    }

    #[test]
    fn copies_get_the_next_free_number() {
        let folder = Folder::new("next");
        for name in ["ffx2_002", "ffx2_003", "ffx2_199", "ffx2_main_001"] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let next = |name| next_name(&folder.join(name));
        assert_eq!(
            ["ffx2_002", "ffx2_001", "ffx2_main_001"].map(next),
            ["ffx2_004", "ffx2_004", "ffx2_main_002"].map(|n| Some(n.into()))
        );
        assert_eq!(["ffx2_199", "mine", "mine2"].map(next), ["ffx2_199", "mine", "mine2"].map(|n| Some(n.into())));
        assert_eq!(next("ffx2_000").unwrap(), "ffx2_001");
        for n in 1..=LAST {
            std::fs::write(folder.join(format!("ffx2_{n:03}")), "").unwrap();
        }
        assert_eq!(next("ffx2_000"), None, "the autosave's own number is never suggested");
    }
}
