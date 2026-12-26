//! Named numbers in the save: gil, play time, party stats, minigame points and so on.
//!
//! The offsets come from ffxx2-save-tool. Where Fahrenheit's structure has the same value, the two agree.

use crate::save::Save;
use crate::text;
use std::fmt;
use std::sync::LazyLock;

pub const CHARACTERS: [&str; 3] = ["Yuna", "Rikku", "Paine"];
const CHARACTER: usize = 0x81F0;
const CHARACTER_LEN: usize = 0x80;
pub(crate) const NAMES: usize = 0xCB2C;
pub(crate) const NAME_LEN: usize = 40;
pub(crate) const NAME_COUNT: usize = 23;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    U8,
    U16,
    U32,
    F32,
}

impl Kind {
    pub fn size(self) -> usize {
        match self {
            Kind::U8 => 1,
            Kind::U16 => 2,
            Kind::U32 | Kind::F32 => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Int(u32),
    Float(f32),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Int(v) => v.fmt(f),
            Value::Float(v) => v.fmt(f),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub offset: usize,
    pub kind: Kind,
    /// The highest number `write` accepts.
    pub max: u32,
    /// The copy of this value in the header, which the load screen shows.
    pub header_copy: Option<usize>,
    pub note: &'static str,
}

impl Field {
    fn new(name: impl Into<String>, offset: usize, kind: Kind) -> Field {
        let max = if kind.size() < 4 { (1 << (8 * kind.size())) - 1 } else { u32::MAX };
        Field { name: name.into(), offset, kind, max, header_copy: None, note: "" }
    }

    fn max(self, max: u32) -> Field {
        Field { max, ..self }
    }

    fn copy_at(self, offset: usize) -> Field {
        Field { header_copy: Some(offset), ..self }
    }

    fn note(self, note: &'static str) -> Field {
        Field { note, ..self }
    }

    /// The name for people: "Yuna Max HP" for `yuna_max_hp`.
    pub fn label(&self) -> String {
        let word = |w: &str| match w {
            "hp" | "mp" | "atb" | "sl" => w.to_uppercase(),
            "ch2" => "(Chapter 2)".into(),
            "ch5" => "(Chapter 5)".into(),
            "oaka" => "O'aka".into(),
            "exp" => "EXP".into(),
            "seconds" => "(Seconds)".into(),
            _ => w[..1].to_uppercase() + &w[1..],
        };
        self.name.split('_').map(word).collect::<Vec<_>>().join(" ")
    }

    pub fn read(&self, save: &Save) -> Result<Value, String> {
        let raw = save.uint(self.offset, self.kind.size())?;
        Ok(if self.kind == Kind::F32 { Value::Float(f32::from_bits(raw)) } else { Value::Int(raw) })
    }

    /// Change the value. The copy in the header follows if it held the same value before.
    pub fn write(&self, save: &mut Save, value: Value) -> Result<(), String> {
        let raw = match (self.kind, value) {
            (Kind::F32, Value::Float(v)) if v.is_finite() => v.to_bits(),
            (Kind::F32, _) => return Err(format!("{} takes a decimal number", self.name)),
            (_, Value::Int(v)) if v <= self.max => v,
            (_, Value::Int(v)) => return Err(format!("{} can be at most {}, not {v}", self.name, self.max)),
            _ => return Err(format!("{} takes a whole number", self.name)),
        };
        let size = self.kind.size();
        if let Some(copy) = self.header_copy {
            // The header has room for the low byte of a dressphere only.
            let len = if self.kind == Kind::U16 { 1 } else { size };
            if save.get(copy, len)? == save.get(self.offset, len)? {
                save.set(copy, &raw.to_le_bytes()[..len])?;
            }
        }
        save.set_uint(self.offset, size, raw)
    }

    /// Read what a person typed: decimal, `0x` hexadecimal, or a decimal fraction for a float.
    pub fn parse(&self, s: &str) -> Result<Value, String> {
        let bad = |_| format!("'{s}' is no valid value for {}", self.name);
        if self.kind == Kind::F32 {
            return s.parse().map(Value::Float).map_err(|_| format!("'{s}' is no valid value for {}", self.name));
        }
        match s.strip_prefix("0x") {
            Some(hex) => u32::from_str_radix(hex, 16),
            None => s.parse(),
        }
        .map(Value::Int)
        .map_err(bad)
    }
}

/// Every known field.
pub fn all() -> &'static [Field] {
    &FIELDS
}

pub fn find(name: &str) -> Result<&'static Field, String> {
    FIELDS.iter().find(|f| f.name == name).ok_or_else(|| format!("no field is called '{name}'"))
}

/// The name of character 0 to 22 as the save has it. The first three are Yuna, Rikku and Paine.
pub fn character_name(save: &Save, index: usize) -> Result<String, String> {
    if index >= NAME_COUNT {
        return Err(format!("no character {index}"));
    }
    Ok(text::decode(save.get(NAMES + index * NAME_LEN, NAME_LEN)?, 0))
}

/// Where the ability points of Yuna, Rikku or Paine (0 to 2) for a command (`0x3000..0x3250`) or an automatic ability
/// (`0x8000..0x8100`) are stored, as a u16.
pub fn ability_points_offset(character: usize, ability: u16) -> Option<usize> {
    let base = 0x8D70 + 0x6A0 * character;
    match ability {
        _ if character >= CHARACTERS.len() => None,
        0x3000..=0x324F => Some(base + 2 * (ability as usize - 0x3000)),
        0x8000..=0x80FF => Some(base + 0x4A0 + 2 * (ability as usize - 0x8000)),
        _ => None,
    }
}

static FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    use Kind::*;
    let f = |name: &str, offset, kind| Field::new(name, offset, kind);
    let mut all = vec![
        f("gil", 0x7818, U32).max(999_999_999).copy_at(0x14),
        f("play_time_seconds", 0xFC, U32).copy_at(0x10),
        f("battles", 0x7824, U32),
        f("room", 0x40, U16),
        f("last_room", 0x42, U16),
        f("spawn_point", 0x4C, U8),
        f("last_spawn_point", 0x4D, U8),
        f("story_progress", 0xC2C, U16),
        f("chapter", 0x118C, U8).note("0 in both sample saves, which are in chapter 1"),
        f("party_1", 0x7828, U8).note("0 Yuna, 1 Rikku, 2 Paine"),
        f("party_2", 0x7829, U8),
        f("party_3", 0x782A, U8),
        f("atb_speed", 0x782B, U8).max(2).note("0 slow, 1 normal, 2 fast"),
        f("config", 0x7810, U32).note("settings, one bit each"),
        f("faction", 0xC55, U8).note("Youth League or New Yevon"),
        f("oaka_debt", 0x1194, F32),
        f("al_bhed_master", 0x11A7, U8),
        f("open_air_credits", 0x2EC, U32),
        f("argent_credits", 0x2F0, U32),
        f("open_air_points", 0xDE4, U32),
        f("argent_points", 0xDE8, U32),
        f("marriage_points", 0xDEC, U32),
        f("sl_credits", 0xDF0, U32),
        f("sl_credits_ch5", 0x4B4, U32),
        f("successful_digs", 0x340, U32),
        f("failed_digs", 0x344, U32),
        f("gunner_points", 0x3B0, U32),
        f("hover_rides", 0x4C1, U32),
        f("pahsana_greens", 0xD0C, U32),
        f("mimett_greens", 0xD10, U32),
        f("sylkis_greens", 0xD14, U32),
        f("gysahl_greens", 0xD18, U32),
        f("kimahri_self_esteem_ch2", 0xDB8, U32),
        f("kimahri_self_esteem", 0xDBC, U32),
    ];
    for i in 0..5 {
        all.push(Field::new(format!("chocobo_success_{i}"), 0x4C7 + i, U8));
    }
    for (i, who) in CHARACTERS.iter().enumerate() {
        let base = CHARACTER + CHARACTER_LEN * i;
        let c = |name: &str, offset, kind| Field::new(format!("{}_{name}", who.to_lowercase()), base + offset, kind);
        all.extend([
            c("level", 0x35, U8).max(99).copy_at(0x08 + i),
            c("experience", 0x14, U32),
            c("next_level_exp", 0x18, U32),
            c("hp", 0x1C, U32),
            c("mp", 0x20, U32),
            c("max_hp", 0x24, U32),
            c("max_mp", 0x28, U32),
            c("strength", 0x2D, U8),
            c("defense", 0x2E, U8),
            c("magic", 0x2F, U8),
            c("magic_defense", 0x30, U8),
            c("agility", 0x31, U8),
            c("accuracy", 0x32, U8),
            c("evasion", 0x33, U8),
            c("luck", 0x34, U8),
            c("hp_bonus", 0x04, U32),
            c("mp_bonus", 0x08, U32),
            c("strength_bonus", 0x0C, U8),
            c("defense_bonus", 0x0D, U8),
            c("magic_bonus", 0x0E, U8),
            c("magic_defense_bonus", 0x0F, U8),
            c("agility_bonus", 0x10, U8),
            c("luck_bonus", 0x11, U8),
            c("evasion_bonus", 0x12, U8),
            c("accuracy_bonus", 0x13, U8),
            c("dressphere", 0x36, U16).copy_at(0x0D + i).note("0x5000 + its number, see `dresspheres`"),
            c("garment_grid", 0x38, U16),
            c("accessory_1", 0x3A, U16),
            c("accessory_2", 0x3C, U16),
            c("escapes", 0x40, U32),
            c("kills", 0x44, U32),
            c("deaths", 0x48, U32),
        ]);
    }
    all
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};
    use crate::save::SAVE_LEN;
    use std::collections::HashSet;

    fn int(save: &Save, name: &str) -> u32 {
        match find(name).unwrap().read(save).unwrap() {
            Value::Int(v) => v,
            v => panic!("{v:?}"),
        }
    }

    #[test]
    fn reads_the_sample_saves() {
        let (p, s) = (pc(), switch());
        assert_eq!((int(&p, "gil"), int(&s, "gil")), (999_999_999, 1140));
        assert_eq!((int(&p, "play_time_seconds"), int(&s, "play_time_seconds")), (1475, 786));
        assert_eq!((int(&p, "battles"), int(&s, "battles")), (10, 5));
        assert_eq!(["yuna_level", "rikku_level", "paine_level"].map(|n| int(&s, n)), [2, 3, 2]);
        // The dresspheres the three start with: Songstress, Thief and Warrior.
        assert_eq!(
            ["yuna_dressphere", "rikku_dressphere", "paine_dressphere"].map(|n| int(&s, n)),
            [0x5008, 0x500B, 0x5004]
        );
        assert_eq!(["yuna_hp", "rikku_hp", "paine_hp"].map(|n| int(&s, n)), [114, 201, 195]);
        assert_eq!([0, 1, 2, 3].map(|i| character_name(&s, i).unwrap()), ["Yuna", "Rikku", "Paine", "Right Pistil"]);
    }

    #[test]
    fn the_header_has_the_same_values() {
        for save in [pc(), switch()] {
            for f in all() {
                if let Some(copy) = f.header_copy {
                    let len = if f.kind == Kind::U16 { 1 } else { f.kind.size() };
                    assert_eq!(save.get(copy, len), save.get(f.offset, len), "{}", f.name);
                }
            }
        }
    }

    #[test]
    fn a_write_changes_only_the_field_and_its_header_copy() {
        for f in all() {
            let old = pc();
            let mut new = old.clone();
            let value = match f.read(&old).unwrap() {
                Value::Int(v) => Value::Int(if v == 1 { 2 } else { 1 }),
                Value::Float(v) => Value::Float(v + 1.5),
            };
            f.write(&mut new, value).unwrap();
            assert_eq!(f.read(&new).unwrap(), value, "{}", f.name);
            let size = f.kind.size();
            for i in (0..SAVE_LEN).filter(|&i| new.bytes()[i] != old.bytes()[i]) {
                let near = |start: usize| (start..start + size).contains(&i);
                assert!(near(f.offset) || f.header_copy.is_some_and(near), "{} changed {i:#x}", f.name);
            }
            f.write(&mut new, f.read(&old).unwrap()).unwrap();
            assert!(new == old, "{}", f.name);
        }
    }

    #[test]
    fn a_different_header_copy_is_left_alone() {
        let mut s = pc();
        s.set_uint(0x14, 4, 77).unwrap();
        find("gil").unwrap().write(&mut s, Value::Int(5)).unwrap();
        assert_eq!((s.uint(0x14, 4).unwrap(), int(&s, "gil")), (77, 5));
    }

    #[test]
    fn values_out_of_range_are_refused() {
        let mut s = pc();
        let old = s.clone();
        let (gil, level, debt) = (find("gil").unwrap(), find("yuna_level").unwrap(), find("oaka_debt").unwrap());
        assert!(gil.write(&mut s, Value::Int(1_000_000_000)).is_err());
        assert!(level.write(&mut s, Value::Int(100)).is_err());
        assert!(level.write(&mut s, Value::Float(1.0)).is_err());
        assert!(debt.write(&mut s, Value::Float(f32::NAN)).is_err());
        assert!(gil.parse("-1").is_err() && gil.parse("lots").is_err());
        assert_eq!(gil.parse("0x10"), Ok(Value::Int(16)));
        assert!(s == old);
    }

    #[test]
    fn names_are_unique_and_fields_do_not_overlap() {
        let (mut names, mut bytes) = (HashSet::new(), HashSet::new());
        for f in all() {
            assert!(names.insert(&f.name), "{}", f.name);
            for i in f.offset..f.offset + f.kind.size() {
                assert!(bytes.insert(i), "{} overlaps at {i:#x}", f.name);
            }
        }
    }

    #[test]
    fn ability_points() {
        assert_eq!(ability_points_offset(0, 0x3000), Some(0x8D70));
        assert_eq!(ability_points_offset(1, 0x8000), Some(0x98B0));
        assert_eq!(
            [(3, 0x3000), (0, 0x3250), (0, 0x8100), (0, 0)].map(|(c, a)| ability_points_offset(c, a)),
            [None; 4]
        );
    }
}
