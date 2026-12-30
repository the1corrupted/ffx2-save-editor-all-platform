//! The values in a save that no other part of the editor covers, for experiments. What the editor covers comes from
//! `compare`, so a value that gets a field leaves this list by itself.

use crate::layout::{self, Kind};
use crate::save::Save;
use crate::{compare, new_save};
use std::sync::LazyLock;

/// A value of 1, 2 or 4 bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value {
    pub offset: usize,
    pub size: usize,
    /// What it might be. Empty if nobody knows.
    pub name: String,
    /// Stored as a decimal number.
    pub float: bool,
    /// The bits that have a field elsewhere. Only the others can be changed here.
    pub covered: u32,
    /// Index into `GROUPS`.
    pub group: usize,
}

/// Parts of the save by where they start.
pub const GROUPS: [(&str, usize); 8] = [
    ("Load screen", 0),
    ("Place and engine", 0x40),
    ("Story and places", 0x22C),
    ("Garment grids", 0x622C),
    ("Party and items", 0x7010),
    ("Characters", 0x81F0),
    ("Captured monsters", 0xD5B0),
    ("The rest", 0x14770),
];

impl Value {
    pub fn read(&self, save: &Save) -> u32 {
        save.uint(self.offset, self.size).unwrap_or_default()
    }

    /// Bits that have a field elsewhere keep what they have.
    pub fn write(&self, save: &mut Save, value: u32) -> Result<(), String> {
        save.set_uint(self.offset, self.size, (value & !self.covered) | (self.read(save) & self.covered))
    }

    /// The highest number that fits.
    pub fn max(&self) -> u32 {
        u32::MAX >> (32 - 8 * self.size)
    }

    /// Whether it fits a search: part of its name, or an address inside it, as 0x2B9 or 697.
    pub fn matches(&self, search: &str) -> bool {
        let q = search.trim().to_lowercase();
        let address = q.strip_prefix("0x").map_or_else(|| q.parse().ok(), |h| usize::from_str_radix(h, 16).ok());
        match address {
            Some(at) => (self.offset..self.offset + self.size).contains(&at),
            None => self.name.to_lowercase().contains(&q),
        }
    }
}

/// All of them, in order of address.
pub fn values() -> &'static [Value] {
    static ALL: LazyLock<Vec<Value>> = LazyLock::new(|| {
        // In a new save, every copy of a value agrees with it, so the copies count as covered.
        let covered = new_save::create().and_then(|s| compare::covered(&s)).unwrap_or_default();
        list(&covered)
    });
    &ALL
}

/// The values of a group: those with a name, and those without.
pub fn in_group(group: usize) -> &'static [Vec<&'static Value>; 2] {
    static ALL: LazyLock<Vec<[Vec<&Value>; 2]>> = LazyLock::new(|| {
        let of = |g, named| values().iter().filter(|v| v.group == g && v.name.is_empty() != named).collect();
        (0..GROUPS.len()).map(|g| [of(g, true), of(g, false)]).collect()
    });
    &ALL[group]
}

fn list(covered: &[u8]) -> Vec<Value> {
    let mut out = Vec::new();
    for e in layout::entries() {
        // Numbers of 8 bytes show as two.
        let size = e.kind.size().min(4);
        for offset in (e.offset..e.offset + e.kind.size() * e.count).step_by(size) {
            let Some(bits) = covered.get(offset..offset + size) else { continue };
            if bits.iter().any(|&b| b != 0xFF) {
                out.push(Value {
                    offset,
                    size,
                    name: layout::place(offset).name,
                    float: e.kind == Kind::F32,
                    covered: bits.iter().rev().fold(0, |n, &b| n << 8 | u32::from(b)),
                    group: GROUPS.iter().rposition(|g| g.1 <= offset).unwrap_or_default(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields;
    use crate::fixtures::pc;
    use crate::save::SAVE_LEN;

    fn at(offset: usize) -> Option<&'static Value> {
        values().iter().find(|v| (v.offset..v.offset + v.size).contains(&offset))
    }

    #[test]
    fn what_has_a_field_is_left_out() {
        let people = |f: &&fields::Field| f.name.starts_with("people_met") || f.name.starts_with("tales_complete");
        assert!(fields::all().iter().filter(|f| !people(f)).all(|f| at(f.offset).is_none()));
        // Gil on the load screen, the first item, and the checksum.
        assert!([0x14, 0x7980, 0x16268].into_iter().all(|o| at(o).is_none()));
        let grouped: usize = (0..GROUPS.len()).flat_map(in_group).map(Vec::len).sum();
        assert_eq!(grouped, values().len());
        assert_eq!((at(0x1C).unwrap().name.as_str(), at(0x68).unwrap().name.as_str()), ("", "Under water"));
        assert!(values().last().unwrap().offset < SAVE_LEN);
        assert!((0..GROUPS.len()).all(|g| values().iter().any(|v| v.group == g)));
    }

    #[test]
    fn covered_bits_stay() {
        let v = at(0x7810).unwrap();
        let mut save = pc();
        let old = v.read(&save);
        assert_ne!(v.covered, 0);
        v.write(&mut save, !old & v.max()).unwrap();
        assert_eq!(v.read(&save) ^ old, !v.covered & v.max());
    }

    #[test]
    fn search_takes_names_and_addresses() {
        let v = at(0x68).unwrap();
        assert!(v.matches("0x68") && v.matches("104") && v.matches("WATER") && v.matches(""));
        assert!(!v.matches("0x69") && !v.matches("fire"));
    }
}
