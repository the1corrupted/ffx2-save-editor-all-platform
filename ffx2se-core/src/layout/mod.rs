//! The save as a struct. `data` lists every part of it once: its address, type, name and limits. That list is both the
//! struct that the code reads and writes, and the table that the fields, the comparison and the unmapped values use.
//!
//! The compiler refuses a list in which an address and the sizes before it disagree, so two parts can't overlap and
//! none can slip. The bytes nobody knows are parts too, named `gap_` and their address.

mod data;

pub use data::{AbilityPoints, Character, Creature, SaveData, GRID_ROOM};

use std::sync::LazyLock;
use zerocopy::little_endian::{F32, U16, U32, U64};
use zerocopy::{FromBytes, Immutable, IntoBytes};

/// How the bytes of a number are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    U8,
    U16,
    U32,
    U64,
    F32,
}

impl Kind {
    pub fn size(self) -> usize {
        match self {
            Kind::U8 => 1,
            Kind::U16 => 2,
            Kind::U32 | Kind::F32 => 4,
            Kind::U64 => 8,
        }
    }
}

/// What a row of the list says apart from the address, name and type.
#[derive(Debug, Clone, Copy)]
pub struct Notes {
    /// The highest value the editor accepts, if that is less than fits.
    pub max: Option<u32>,
    /// What the game itself can store here: lowest and highest. Anything else is likely to break something. Without it,
    /// that is 0 to `max`.
    pub valid: Option<(i64, i64)>,
    /// What a normal game stays within, if that is less than what is valid.
    pub usual: Option<(i64, i64)>,
    /// What to put right a value outside of them with, if the nearest one inside isn't a good choice.
    pub reset: Option<i64>,
    /// How the limits are known, for the warning about a value outside of them.
    pub why: &'static str,
    /// The game reads the number as signed, so the highest bit makes it negative.
    pub signed: bool,
    /// Where the header has a copy of the value. Copies for Yuna, Rikku and Paine are next to each other.
    pub copy: Option<usize>,
    pub note: &'static str,
    /// Lists of fields begin with those of the lowest rank. The rest follow in order of address.
    pub rank: u8,
    /// What to call the part when two saves are compared. A part with this is no number to edit as such: it is a lead,
    /// a copy, or something with its own functions, such as the items.
    pub place: &'static str,
    /// What to add to `place` for one value in a row of them. Without it, they are numbered.
    pub each: Option<fn(usize) -> String>,
    /// What the names of the fields in a row of structs start with.
    pub owners: &'static [&'static str],
    /// Each bit is a switch of its own. Otherwise the bits belong together as a number.
    pub bits: bool,
}

impl Notes {
    const NONE: Notes = Notes {
        max: None,
        valid: None,
        usual: None,
        reset: None,
        why: "",
        signed: false,
        copy: None,
        note: "",
        rank: u8::MAX,
        place: "",
        each: None,
        owners: &[],
        bits: false,
    };
}

/// One row of the list.
#[derive(Debug)]
pub struct Row {
    pub name: &'static str,
    pub offset: usize,
    size: usize,
    count: usize,
    /// None for a struct, whose rows are in `rows`.
    kind: Option<Kind>,
    rows: &'static [Row],
    gap: bool,
    notes: Notes,
}

/// What can be a part of the save: a number, a struct, or an array of either.
pub trait Part {
    const KIND: Option<Kind>;
    const COUNT: usize = 1;
    const ROWS: &'static [Row] = &[];
}

macro_rules! numbers {
    ($($ty:ident $kind:ident),*) => { $(impl Part for $ty { const KIND: Option<Kind> = Some(Kind::$kind); })* };
}
numbers!(u8 U8, U16 U16, U32 U32, U64 U64, F32 F32);

impl<T: Part, const N: usize> Part for [T; N] {
    const KIND: Option<Kind> = T::KIND;
    const COUNT: usize = N * T::COUNT;
    const ROWS: &'static [Row] = T::ROWS;
}

/// The length of the gap at `offset`: up to the next row.
const fn gap_len(offsets: &[usize], offset: usize) -> usize {
    let mut i = 0;
    while offsets[i] <= offset {
        i += 1;
    }
    offsets[i] - offset
}

/// Makes the struct, its table of rows, and the check that every address is right.
macro_rules! layout {
    ($(#[$doc:meta])* struct $Name:ident, $len:literal bytes {
        $($offset:literal $field:ident $(: $ty:ty)? $({ $($key:ident: $value:expr),* $(,)? })?,)*
    }) => {
        $(#[$doc])*
        #[derive(Clone, zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::Immutable, zerocopy::KnownLayout, zerocopy::Unaligned)]
        #[repr(C)]
        pub struct $Name { $(pub(crate) $field: layout!(@type $Name $offset $($ty)?),)* }

        impl $Name {
            #[allow(dead_code)] // A struct without gaps has no use for it.
            const OFFSETS: &'static [usize] = &[$($offset,)* $len];
        }

        impl $crate::layout::Part for $Name {
            const KIND: Option<$crate::layout::Kind> = None;
            const ROWS: &'static [$crate::layout::Row] = &[$($crate::layout::Row {
                name: stringify!($field),
                offset: $offset,
                size: size_of::<layout!(@type $Name $offset $($ty)?)>(),
                count: <layout!(@type $Name $offset $($ty)?) as $crate::layout::Part>::COUNT,
                kind: <layout!(@type $Name $offset $($ty)?) as $crate::layout::Part>::KIND,
                rows: <layout!(@type $Name $offset $($ty)?) as $crate::layout::Part>::ROWS,
                gap: layout!(@gap $($ty)?),
                notes: $crate::layout::Notes { $($($key: $value,)*)? ..$crate::layout::Notes::NONE },
            },)*];
        }

        const _: () = {
            $(assert!(
                std::mem::offset_of!($Name, $field) == $offset,
                concat!(stringify!($Name), ".", stringify!($field), " isn't at ", stringify!($offset),
                    ": the rows before it are too long or too short")
            );)*
            assert!(size_of::<$Name>() == $len, concat!(stringify!($Name), " isn't ", stringify!($len), " bytes long"));
        };
    };
    (@type $Name:ident $offset:literal $ty:ty) => { $ty };
    (@type $Name:ident $offset:literal) => { [u8; $crate::layout::gap_len($Name::OFFSETS, $offset)] };
    (@gap $ty:ty) => { false };
    (@gap) => { true };
}
use layout;

/// Where a part of the save is, by its name in the struct.
macro_rules! span {
    ($($path:tt)+) => {{
        const START: usize = std::mem::offset_of!($crate::layout::SaveData, $($path)+);
        const LEN: usize = $crate::layout::size_of_part(|s| &s.$($path)+);
        START..START + LEN
    }};
}
pub(crate) use span;

/// For `span`: the size of what the function returns, which is never called.
pub(crate) const fn size_of_part<T>(_: fn(&SaveData) -> &T) -> usize {
    size_of::<T>()
}

/// One bit of a part, counted through all of its bytes.
pub(crate) fn bit(part: &(impl IntoBytes + Immutable), bit: usize) -> bool {
    part.as_bytes()[bit / 8] >> (bit % 8) & 1 == 1
}

pub(crate) fn set_bit(part: &mut (impl IntoBytes + FromBytes), bit: usize, on: bool) {
    let byte = &mut part.as_mut_bytes()[bit / 8];
    let mask = 1 << (bit % 8);
    *byte = if on { *byte | mask } else { *byte & !mask };
}

/// A number, or a row of equal numbers, somewhere in the save. Structs are resolved into these.
#[derive(Debug)]
pub struct Entry {
    /// `yuna_level` for the level in the first of `party`.
    pub name: String,
    pub offset: usize,
    pub kind: Kind,
    pub count: usize,
    /// Nobody knows what these bytes are.
    pub gap: bool,
    /// Whether this is a plain number to show and edit.
    pub field: bool,
    pub notes: Notes,
    /// The struct this is in, if it is in one: its place name and where it starts.
    parent: Option<(String, usize)>,
}

impl Entry {
    fn end(&self) -> usize {
        self.offset + self.kind.size() * self.count
    }

    /// The name of the value that byte `at` belongs to, for people. Empty if nobody knows.
    fn place(&self, at: usize) -> String {
        let n = (at - self.offset) / self.kind.size();
        let own = match (self.notes.place, self.notes.each) {
            ("", _) => String::new(),
            (place, Some(each)) => place.to_string() + &each(n),
            (place, None) if self.count > 1 && self.kind != Kind::U8 => format!("{place} {}", n + 1),
            (place, None) => place.into(),
        };
        match &self.parent {
            Some((parent, start)) if self.gap => format!("{parent}, +{:#04X}", at - start),
            Some((parent, _)) if own.is_empty() => format!("{parent}, {}", self.name.replace('_', " ")),
            Some((parent, _)) => format!("{parent}, {own}"),
            None => own,
        }
    }
}

/// The whole save, without a hole, in order of address.
pub fn entries() -> &'static [Entry] {
    static ALL: LazyLock<Vec<Entry>> = LazyLock::new(|| {
        let mut all = Vec::new();
        resolve(SaveData::ROWS, 0, None, &mut all);
        all
    });
    &ALL
}

/// One struct of a row of them.
struct Parent {
    place: String,
    index: usize,
    owner: Option<&'static str>,
}

fn resolve(rows: &[Row], base: usize, parent: Option<&Parent>, out: &mut Vec<Entry>) {
    for r in rows {
        let offset = base + r.offset;
        let Some(kind) = r.kind else {
            for index in 0..r.count {
                let place = r.notes.place.to_string() + &r.notes.each.map_or(String::new(), |each| each(index));
                let parent = Parent { place, index, owner: r.notes.owners.get(index).copied() };
                resolve(r.rows, offset + index * (r.size / r.count), Some(&parent), out);
            }
            continue;
        };
        let owner = parent.and_then(|p| p.owner);
        out.push(Entry {
            name: owner.map_or(String::new(), |o| o.to_lowercase() + "_") + r.name,
            offset,
            kind,
            count: r.count,
            gap: r.gap,
            field: !r.gap && r.notes.place.is_empty() && parent.is_some() == owner.is_some(),
            notes: Notes { copy: r.notes.copy.map(|c| c + parent.map_or(0, |p| p.index)), ..r.notes },
            parent: parent.map(|p| (p.place.clone(), base)),
        });
    }
}

/// The value a byte belongs to, with a name if anyone has an idea of what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub offset: usize,
    pub size: usize,
    /// Empty if nobody knows.
    pub name: String,
}

/// The bytes that only make sense together with byte `at`, because they are one number. None if its bits are switches, or if
/// nobody knows what they are.
pub fn number_at(at: usize) -> Option<std::ops::Range<usize>> {
    let all = entries();
    let e = &all[all.partition_point(|e| e.end() <= at)];
    let size = e.kind.size();
    let start = at - (at - e.offset) % size;
    (!e.gap && !e.notes.bits).then_some(start..start + size)
}

/// The value that byte `at` of the save belongs to.
pub fn place(at: usize) -> Place {
    let all = entries();
    let e = &all[all.partition_point(|e| e.end() <= at)];
    let size = e.kind.size();
    Place { offset: at - (at - e.offset) % size, size, name: e.place(at) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::SAVE_LEN;

    #[test]
    fn the_entries_cover_every_byte_once() {
        let mut end = 0;
        for e in entries() {
            assert_eq!(e.offset, end, "{}", e.name);
            end = e.end();
        }
        assert_eq!(end, SAVE_LEN);
    }

    #[test]
    fn values_in_a_row_are_told_apart() {
        let points = place(span!(ability_points).start + 0x6A0 + 2 * 0x12 + 1);
        assert_eq!((points.size, points.name.as_str()), (2, "Ability points: Rikku, ability 0x3012"));
        assert_eq!(points.offset, span!(ability_points).start + 0x6A0 + 2 * 0x12);
        assert_eq!(place(points.offset - 0x24 + 0x6A0 + 0x4A2).name, "Ability points: Paine, ability 0x8001");
        assert_eq!(place(span!(learning).start + 2 * 31).name, "Now learning: Rikku, Gunner");
        assert_eq!(place(span!(party).start + 0xD8).name, "Character record: Rikku, affinity 1");
        assert_eq!(place(span!(guests).start + 0x35).name, "Character record: character 4, level");
        assert_eq!(place(0x78 + 4).name, "Affection 5");
        assert_eq!(place(0x1C).name, "");
    }
}
