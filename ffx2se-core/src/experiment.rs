//! The Experiment, the machina at Djose Temple that gets stronger with the assemblies dug up in the desert.
//!
//! The game counts the assemblies, and works out the three levels from them when the party comes near the machina. So a
//! level that is changed by itself would not last.

use crate::fields::Field;
use crate::layout::span;
use crate::save::Save;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Attack,
    Defense,
    Special,
}

/// The three kinds of assemblies for each side.
pub const KINDS: [&str; 3] = ["A", "S", "Z"];

/// What one of each kind counts.
const WORTH: [u32; 3] = [1, 3, 5];

/// What the levels 1 to 4 need. The game shows them as 2 to 5.
const LEVELS: [u32; 4] = [4, 10, 20, 38];

pub const TOP: u32 = LEVELS.len() as u32;

impl Side {
    pub const ALL: [Side; 3] = [Side::Attack, Side::Defense, Side::Special];

    /// The side whose level is in a field.
    pub(crate) fn of(field: &str) -> Option<Side> {
        match field {
            "experiment_attack" => Some(Side::Attack),
            "experiment_defense" => Some(Side::Defense),
            "experiment_special" => Some(Side::Special),
            _ => None,
        }
    }

    /// The side that a level or a count of assemblies belongs to.
    pub(crate) fn of_field(f: &Field) -> Option<Side> {
        let parts = span!(machina_parts);
        let part =
            parts.contains(&f.offset).then(|| Side::ALL[(f.offset - parts.start) * Side::ALL.len() / parts.len()]);
        part.or_else(|| Side::of(&f.name))
    }

    pub fn label(self) -> &'static str {
        match self {
            Side::Attack => "Attack",
            Side::Defense => "Defense",
            Side::Special => "Special",
        }
    }
}

/// How many of each kind were found.
pub fn parts(save: &Save, side: Side) -> [u16; 3] {
    let from = side as usize * 3;
    std::array::from_fn(|i| save.machina_parts[from + i].get())
}

fn points(parts: [u16; 3]) -> u32 {
    parts.iter().zip(WORTH).map(|(&n, w)| u32::from(n) * w).sum()
}

fn level_of(parts: [u16; 3]) -> u32 {
    LEVELS.iter().filter(|&&need| points(parts) >= need).count() as u32
}

/// The level from 0 to 4, as the save has it.
pub fn level(save: &Save, side: Side) -> u32 {
    match side {
        Side::Attack => save.experiment_attack.get(),
        Side::Defense => save.experiment_defense.get(),
        Side::Special => save.experiment_special.get(),
    }
}

/// The level that the assemblies give.
pub fn earned(save: &Save, side: Side) -> u32 {
    level_of(parts(save, side))
}

/// Make one side the same in `to`. Its level can be behind its assemblies.
pub(crate) fn copy(from: &Save, to: &mut Save, side: Side) {
    set_parts(to, side, parts(from, side));
    store_level(to, side, level(from, side));
}

/// Set how many assemblies of each kind were found, and the level that comes from them.
pub fn set_parts(save: &mut Save, side: Side, parts: [u16; 3]) {
    let from = side as usize * 3;
    for (to, n) in save.machina_parts[from..].iter_mut().zip(parts) {
        to.set(n);
    }
    store_level(save, side, level_of(parts));
}

fn store_level(save: &mut Save, side: Side, level: u32) {
    match side {
        Side::Attack => save.experiment_attack.set(level),
        Side::Defense => save.experiment_defense.set(level),
        Side::Special => save.experiment_special.set(level),
    }
}

/// Add or take away as few assemblies as the level needs.
pub fn set_level(save: &mut Save, side: Side, level: u32) -> Result<(), String> {
    if level > TOP {
        return Err(format!("the Experiment has no level {}", level + 1));
    }
    let need = |l: u32| l.checked_sub(1).map_or(0, |i| LEVELS[i as usize]);
    let mut p = parts(save, side);
    while points(p) < need(level) {
        p[2] += 1;
    }
    while level < TOP && points(p) >= need(level + 1) {
        match p.iter_mut().find(|n| **n > 0) {
            Some(n) => *n -= 1,
            None => break,
        }
    }
    // The last one taken away can have been worth too much.
    while points(p) < need(level) {
        p[0] += 1;
    }
    set_parts(save, side, p);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn levels_come_from_the_parts() {
        let mut s = switch();
        for (parts, level_now) in [([3, 0, 0], 0), ([1, 1, 0], 1), ([0, 0, 2], 2), ([5, 5, 0], 3), ([9, 8, 1], 4)] {
            set_parts(&mut s, Side::Defense, parts);
            assert_eq!((super::parts(&s, Side::Defense), level(&s, Side::Defense)), (parts, level_now));
        }
    }

    #[test]
    fn a_level_brings_its_parts() {
        let mut s = switch();
        for side in Side::ALL {
            for start in [[0, 0, 0], [40, 0, 0], [0, 0, 9], [1, 12, 1]] {
                for to in [4, 0, 3, 1, 2, 4, 2] {
                    set_parts(&mut s, side, start);
                    set_level(&mut s, side, to).unwrap();
                    assert_eq!((level(&s, side), level_of(parts(&s, side))), (to, to), "{side:?} {start:?}");
                }
            }
        }
        assert!(set_level(&mut s, Side::Attack, 5).is_err());
    }
}
