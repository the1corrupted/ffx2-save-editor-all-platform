//! Named numbers in the save: gil, play time, party stats, minigame points and so on.
//!
//! `layout` lists them. The offsets come from ffxx2-save-tool. Where Fahrenheit's structure has the same value, the two
//! agree.

pub use crate::layout::Kind;
use crate::layout::{self, span, Entry};
use crate::save::Save;
use crate::text;
use std::fmt;
use std::sync::LazyLock;

pub const CHARACTERS: [&str; 3] = ["Yuna", "Rikku", "Paine"];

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
    /// What the game itself can store: lowest and highest. See `layout::Notes`.
    pub valid: (i64, i64),
    /// What a normal game stays within.
    pub usual: (i64, i64),
    reset: Option<i64>,
    /// How these limits are known.
    pub why: &'static str,
    signed: bool,
}

impl Field {
    /// The fields in a row of the layout: one, or one for each value.
    fn of(e: &Entry) -> impl Iterator<Item = Field> + '_ {
        let size = e.kind.size();
        let fits = if size < 4 { (1 << (8 * size)) - 1 } else { u32::MAX };
        let highest = if e.notes.signed { i64::from(i32::MAX) } else { i64::from(e.notes.max.unwrap_or(fits)) };
        let valid = e.notes.valid.unwrap_or((0, highest));
        (0..e.count).map(move |i| Field {
            name: if e.count == 1 { e.name.clone() } else { format!("{}_{i}", e.name) },
            offset: e.offset + i * size,
            kind: e.kind,
            max: e.notes.max.unwrap_or(fits),
            header_copy: e.notes.copy,
            note: e.notes.note,
            valid,
            usual: e.notes.usual.unwrap_or(valid),
            reset: e.notes.reset,
            why: match e.notes.why {
                "" if e.notes.signed => {
                    "The game reads this as a signed number, so more than 2,147,483,647 is negative."
                }
                "" if e.notes.max.is_some() => "The game's own limit.",
                why => why,
            },
            signed: e.notes.signed,
        })
    }

    /// The name for people: "Yuna Max HP" for `yuna_max_hp`.
    pub fn label(&self) -> String {
        let word = |w: &str| match w {
            "hp" | "mp" | "atb" | "sl" => w.to_uppercase(),
            "ch2" => "(Chapter 2)".into(),
            "ch5" => "(Chapter 5)".into(),
            "oaka" => "O'aka".into(),
            "miihen" => "Mi'ihen".into(),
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

    /// The number as the game reads it, without a fraction.
    pub fn as_game_reads(&self, save: &Save) -> Result<i64, String> {
        Ok(match self.read(save)? {
            Value::Int(v) if self.signed => i64::from(v.cast_signed()),
            Value::Int(v) => v.into(),
            // One that is no number counts as out of every range.
            Value::Float(v) if v.is_nan() => i64::MAX,
            Value::Float(v) => v as i64,
        })
    }

    /// What puts a value outside of this range right.
    pub fn right_value(&self, now: i64, (low, high): (i64, i64)) -> i64 {
        self.reset.unwrap_or_else(|| now.clamp(low, high))
    }

    /// Store a number that `as_game_reads` gives back.
    pub fn write_as_game_reads(&self, save: &mut Save, value: i64) -> Result<(), String> {
        let fits = if self.signed { i32::try_from(value).map(i32::cast_unsigned) } else { u32::try_from(value) };
        let value = match self.kind {
            Kind::F32 => Value::Float(value as f32),
            _ => Value::Int(fits.map_err(|_| format!("{} can't be {value}", self.name))?),
        };
        self.write(save, value)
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
        let copy_was_right = self.header_copy_agrees(save)?;
        save.set_uint(self.offset, self.kind.size(), raw)?;
        if copy_was_right {
            self.update_header_copy(save)?;
        }
        Ok(())
    }

    /// How many bytes the copy has. The load screen has room for the low byte of a dressphere only.
    pub(crate) fn copied(&self) -> usize {
        if self.header_copy.is_some_and(|at| span!(shown_dressphere).contains(&at)) {
            1
        } else {
            self.kind.size()
        }
    }

    /// Whether the header has the same, if it has a copy at all.
    pub fn header_copy_agrees(&self, save: &Save) -> Result<bool, String> {
        let Some(copy) = self.header_copy else { return Ok(true) };
        Ok(save.get(copy, self.copied())? == save.get(self.offset, self.copied())?)
    }

    pub fn update_header_copy(&self, save: &mut Save) -> Result<(), String> {
        let Some(copy) = self.header_copy else { return Ok(()) };
        let new = save.get(self.offset, self.copied())?.to_vec();
        save.set(copy, &new)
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
    let name = save.names.get(index).ok_or_else(|| format!("no character {index}"))?;
    Ok(text::decode(name, 0))
}

static FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    let mut fields: Vec<_> = layout::entries().iter().filter(|e| e.field).collect();
    fields.sort_by_key(|e| e.notes.rank);
    fields.into_iter().flat_map(Field::of).collect()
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

    /// The game's scripts declare one byte for the rides and two for the score. What follows belongs to other values.
    #[test]
    fn small_counters_leave_their_neighbours_alone() {
        let mut s = switch();
        s.set(0x4C1, &[10, 1, 1, 0]).unwrap();
        s.set(0x3B0, &[0x9A, 0x0B, 0x85, 0x26]).unwrap();
        assert_eq!((int(&s, "hover_rides"), int(&s, "gunner_points")), (10, 2970));
        find("hover_rides").unwrap().write(&mut s, Value::Int(3)).unwrap();
        find("gunner_points").unwrap().write(&mut s, Value::Int(500)).unwrap();
        assert_eq!(s.get(0x4C1, 4).unwrap(), [3, 1, 1, 0]);
        assert_eq!(s.get(0x3B0, 4).unwrap(), [0xF4, 0x01, 0x85, 0x26]);
    }

    #[test]
    fn the_header_has_the_same_values() {
        for save in [pc(), switch()] {
            for f in all() {
                if let Some(copy) = f.header_copy {
                    let len = f.copied();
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
}
