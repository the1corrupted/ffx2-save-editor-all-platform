//! What the party owns: items, accessories, dresspheres, garment grids, key items and Al Bhed primers.

use crate::layout::{bit, set_bit, span};
use crate::names;
use crate::save::Save;

/// A free slot in a list of items or accessories.
const EMPTY: u32 = 0x00FF;
const MAX_COUNT: u8 = 99;

/// A list of (number, count) pairs: the numbers as u16 in one array, the counts as u8 in another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bag {
    ids: usize,
    counts: usize,
    pub(crate) slots: usize,
    /// What the game adds to the index of a name.
    first_id: u16,
    pub names: &'static [&'static str],
}

pub const ITEMS: Bag = Bag {
    ids: span!(items).start,
    counts: span!(item_counts).start,
    slots: span!(item_counts).end - span!(item_counts).start,
    first_id: 0x2000,
    names: &names::ITEMS,
};
pub const ACCESSORIES: Bag = Bag {
    ids: span!(accessories).start,
    counts: span!(accessory_counts).start,
    slots: span!(accessory_counts).end - span!(accessory_counts).start,
    first_id: 0x9000,
    names: &names::ACCESSORIES,
};

impl Bag {
    fn id(&self, save: &Save, slot: usize) -> Result<u32, String> {
        save.uint(self.ids + 2 * slot, 2)
    }

    fn put(&self, save: &mut Save, slot: usize, id: u32, count: u8) -> Result<(), String> {
        save.set_uint(self.ids + 2 * slot, 2, id)?;
        save.set(self.counts + slot, &[count])
    }

    /// (index in `names`, count) of every filled slot, in the order the player sees.
    pub fn list(&self, save: &Save) -> Result<Vec<(usize, u8)>, String> {
        let mut out = Vec::new();
        for slot in 0..self.slots {
            let index = (self.id(save, slot)? as usize).wrapping_sub(self.first_id as usize);
            if index < self.names.len() {
                out.push((index, save.u8(self.counts + slot)?));
            }
        }
        Ok(out)
    }

    /// Whether `list` tells everything about this slot: it has a known thing in it, or it is empty.
    pub(crate) fn slot_is_known(&self, save: &Save, slot: usize) -> Result<bool, String> {
        let id = self.id(save, slot)?;
        let index = (id as usize).wrapping_sub(self.first_id as usize);
        Ok(index < self.names.len() || (id == EMPTY && save.u8(self.counts + slot)? == 0))
    }

    /// Where the number and the count of a slot are, as (offset, length).
    pub(crate) fn slot_bytes(&self, slot: usize) -> [(usize, usize); 2] {
        [(self.ids + 2 * slot, 2), (self.counts + slot, 1)]
    }

    /// Take everything out.
    pub fn clear(&self, save: &mut Save) -> Result<(), String> {
        (0..self.slots).try_for_each(|slot| self.put(save, slot, EMPTY, 0))
    }

    /// Put the entries in the order of the game's own list, or backwards, without gaps. Slots with something unknown stay
    /// where they are.
    pub fn sort(&self, save: &mut Save, backwards: bool) -> Result<(), String> {
        let mut slots = Vec::new();
        for slot in 0..self.slots {
            if self.slot_is_known(save, slot)? {
                slots.push((slot, self.id(save, slot)?, save.u8(self.counts + slot)?));
            }
        }
        let mut entries: Vec<_> = slots.iter().map(|&(_, id, count)| (id, count)).collect();
        // The free ones have a low number, but come last either way.
        entries.sort_by_key(|&(id, _)| (id == EMPTY, if backwards { u32::MAX - id } else { id }));
        slots.iter().zip(entries).try_for_each(|(&(slot, ..), (id, count))| self.put(save, slot, id, count))
    }

    /// Set how many the party has. A new entry goes into the first free slot, and 0 frees the slot.
    pub fn set(&self, save: &mut Save, index: usize, count: u8) -> Result<(), String> {
        if index >= self.names.len() {
            return Err(format!("no entry {index}"));
        }
        if count > MAX_COUNT {
            return Err(format!("the game holds at most {MAX_COUNT} of one kind, not {count}"));
        }
        let id = self.first_id as u32 + index as u32;
        let find = |id: u32| (0..self.slots).find(|&slot| self.id(save, slot) == Ok(id));
        match (find(id), count) {
            (None, 0) => Ok(()),
            (Some(slot), 0) => self.put(save, slot, EMPTY, 0),
            (Some(slot), _) => self.put(save, slot, id, count),
            (None, _) => {
                let slot = find(EMPTY).ok_or("no free slot")?;
                self.put(save, slot, id, count)
            }
        }
    }
}

/// What is wrong with a list of items or accessories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BagFault {
    /// The same thing in two slots.
    Repeated,
    /// A number that is no item.
    Unknown,
    /// An item with a count of 0 or over 99, or a count without an item.
    Count,
}

impl Bag {
    /// The slots with this fault.
    pub fn faulty(&self, save: &Save, fault: BagFault) -> Result<Vec<usize>, String> {
        let mut out = Vec::new();
        for slot in 0..self.slots {
            let (id, count) = (self.id(save, slot)?, save.u8(self.counts + slot)?);
            let known = (id as usize).wrapping_sub(self.first_id as usize) < self.names.len();
            let bad = match fault {
                BagFault::Repeated => known && (0..slot).any(|s| self.id(save, s) == Ok(id)),
                BagFault::Unknown => !known && id != EMPTY,
                BagFault::Count if known => !(1..=MAX_COUNT).contains(&count),
                BagFault::Count => id == EMPTY && count != 0,
            };
            if bad {
                out.push(slot);
            }
        }
        Ok(out)
    }

    /// Put this fault right: join repeated entries, empty the slots of unknown ones, and correct the counts.
    pub fn fix(&self, save: &mut Save, fault: BagFault) -> Result<(), String> {
        for slot in self.faulty(save, fault)? {
            let (id, count) = (self.id(save, slot)?, save.u8(self.counts + slot)?);
            match fault {
                BagFault::Repeated => {
                    if let Some(first) = (0..slot).find(|&s| self.id(save, s) == Ok(id)) {
                        let sum = save.u8(self.counts + first)?.saturating_add(count).min(MAX_COUNT);
                        self.put(save, first, id, sum)?;
                    }
                    self.put(save, slot, EMPTY, 0)?;
                }
                BagFault::Count if count > MAX_COUNT && id != EMPTY => self.put(save, slot, id, MAX_COUNT)?,
                _ => self.put(save, slot, EMPTY, 0)?,
            }
        }
        Ok(())
    }

    /// What is in a slot, for people.
    pub fn slot_name(&self, save: &Save, slot: usize) -> String {
        let id = self.id(save, slot).unwrap_or(EMPTY);
        let name = (id as usize).checked_sub(self.first_id as usize).and_then(|i| self.names.get(i));
        name.map_or_else(|| format!("{id:#06X}"), |n| n.to_string())
    }
}

/// How many of a dressphere the party has, by its index in `names::DRESSPHERES`.
pub fn dressphere(save: &Save, index: usize) -> Result<u8, String> {
    known(index, &names::DRESSPHERES)?;
    Ok(save.dresspheres[index])
}

pub fn set_dressphere(save: &mut Save, index: usize, count: u8) -> Result<(), String> {
    known(index, &names::DRESSPHERES)?;
    if index == 0 {
        return Err("dressphere 0 means none".into());
    }
    save.dresspheres[index] = count;
    Ok(())
}

pub fn garment_grid(save: &Save, index: usize) -> Result<bool, String> {
    known(index, &names::GARMENT_GRIDS)?;
    Ok(bit(&save.garment_grids, index))
}

pub fn set_garment_grid(save: &mut Save, index: usize, owned: bool) -> Result<(), String> {
    known(index, &names::GARMENT_GRIDS)?;
    set_bit(&mut save.garment_grids, index, owned);
    Ok(())
}

/// The key items that are Al Bhed primers.
const PRIMERS: std::ops::Range<usize> = 10..36;

pub fn key_item(save: &Save, index: usize) -> Result<bool, String> {
    known(index, &names::KEY_ITEMS)?;
    Ok(bit(&save.key_items, index))
}

/// The primers among the key items, one bit each from bit 0.
fn primers(save: &Save) -> u32 {
    PRIMERS.map(|i| (bit(&save.key_items, i) as u32) << (i - PRIMERS.start)).sum()
}

/// The key items that let the party ride hovers for less or for free, and their bits in `hover_passes`. The game's script only
/// looks at the bits, so the key item alone does nothing.
const HOVER_PASSES: [(usize, usize); 2] = [(68, 0), (69, 1)];
pub(crate) const HOVER_PASS_BITS: u8 = 0b11;

/// Give or take a key item, with everything the game keeps about it elsewhere. An Al Bhed primer is stored in three more
/// places: a bit for the translation, the count, and whether all are found. A hover pass has a bit that the rides go by.
pub fn set_key_item(save: &mut Save, index: usize, owned: bool) -> Result<(), String> {
    known(index, &names::KEY_ITEMS)?;
    set_bit(&mut save.key_items, index, owned);
    if PRIMERS.contains(&index) {
        sync_primers(save);
    }
    if let Some(&(_, bit)) = HOVER_PASSES.iter().find(|p| p.0 == index) {
        set_bit(&mut save.hover_passes, bit, owned);
    }
    Ok(())
}

/// The hover passes whose key item and bit don't agree.
pub fn wrong_passes(save: &Save) -> Vec<usize> {
    let differ = |&&(item, b): &&(usize, usize)| bit(&save.key_items, item) != bit(&save.hover_passes, b);
    HOVER_PASSES.iter().filter(differ).map(|p| p.0).collect()
}

/// Whether the four records of the primers say the same.
pub fn primers_agree(save: &Save) -> bool {
    let bits = primers(save);
    save.primers.get() == bits
        && u32::from(save.primer_count) == bits.count_ones()
        && save.al_bhed_master == u8::from(bits.count_ones() as usize == PRIMERS.len())
}

/// Make the other records follow the key items.
pub fn sync_primers(save: &mut Save) {
    let bits = primers(save);
    save.primers.set(bits);
    save.primer_count = bits.count_ones() as u8;
    save.al_bhed_master = u8::from(bits.count_ones() as usize == PRIMERS.len());
}

/// The order in which the game gives the primers, counted from 0. Wherever one is found, 88 places in the scripts all
/// give the one that comes next by the number the party has. So any other set gives some twice and others never.
const PRIMER_ORDER: [u8; 26] =
    [20, 18, 2, 16, 21, 3, 15, 22, 8, 14, 0, 13, 10, 1, 6, 25, 7, 24, 4, 17, 11, 9, 5, 23, 12, 19];

/// The first primers in the game's order, as many as the party has.
fn primers_in_order(save: &Save) -> u32 {
    PRIMER_ORDER.iter().take(primers(save).count_ones() as usize).map(|&p| 1 << p).sum()
}

pub fn primers_are_in_order(save: &Save) -> bool {
    primers(save) == primers_in_order(save)
}

/// Exchange the primers for as many of those that the game would have given.
pub fn put_primers_in_order(save: &mut Save) {
    let bits = primers_in_order(save);
    for i in PRIMERS {
        set_bit(&mut save.key_items, i, bits >> (i - PRIMERS.start) & 1 == 1);
    }
    sync_primers(save);
}

/// The dresspheres the party has under a number that the game never gives: a part of a special one, or Rikku's or Paine's
/// version of one.
pub fn wrong_dresspheres(save: &Save) -> Vec<usize> {
    (1..names::DRESSPHERES.len()).filter(|&i| save.dresspheres[i] > 0 && names::party_number(i) != i).collect()
}

/// Exchange those for the dressphere they belong to.
pub fn fix_wrong_dresspheres(save: &mut Save) {
    for i in wrong_dresspheres(save) {
        let main = names::party_number(i);
        save.dresspheres[main] = save.dresspheres[main].max(1);
        save.dresspheres[i] = 0;
    }
}

/// The highest number of a dressphere before the game, which counts them in a signed byte, reads it as negative.
pub const MAX_DRESSPHERES: u8 = 127;

/// Every byte this module writes.
pub(crate) const RANGES: [std::ops::Range<usize>; 10] = [
    span!(items),
    span!(item_counts),
    span!(accessories),
    span!(accessory_counts),
    span!(dresspheres),
    span!(garment_grids),
    span!(key_items).start..span!(key_items).start + names::KEY_ITEMS.len().div_ceil(8),
    span!(primers),
    span!(primer_count),
    span!(hover_passes),
];

fn known(index: usize, names: &[&str]) -> Result<(), String> {
    if index < names.len() {
        Ok(())
    } else {
        Err(format!("no entry {index}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};

    #[test]
    fn sorting_moves_entries_and_loses_nothing() {
        let mut save = pc();
        ITEMS.clear(&mut save).unwrap();
        for (item, count) in [(5, 1), (0, 2), (30, 3), (2, 4)] {
            ITEMS.set(&mut save, item, count).unwrap();
        }
        ITEMS.set(&mut save, 0, 0).unwrap();
        ITEMS.sort(&mut save, false).unwrap();
        assert_eq!(ITEMS.list(&save), Ok(vec![(2, 4), (5, 1), (30, 3)]));
        assert_eq!(ITEMS.slot_is_known(&save, 0), Ok(true));
        assert_eq!(ITEMS.id(&save, 0), Ok(0x2002));
        ITEMS.sort(&mut save, true).unwrap();
        assert_eq!(ITEMS.list(&save), Ok(vec![(30, 3), (5, 1), (2, 4)]));
    }

    fn owned(save: &Save, names: &[&'static str], has: fn(&Save, usize) -> Result<bool, String>) -> Vec<&'static str> {
        (0..names.len()).filter(|&i| has(save, i).unwrap()).map(|i| names[i]).collect()
    }

    #[test]
    fn reads_the_sample_saves() {
        let s = switch();
        let items: Vec<_> = ITEMS.list(&s).unwrap().into_iter().map(|(i, n)| (ITEMS.names[i], n)).collect();
        assert_eq!(items, [("Potion", 14), ("Phoenix Down", 7), ("Hi-Potion", 1)]);
        assert_eq!(ITEMS.list(&pc()).unwrap(), (0..68).map(|i| (i, 99)).collect::<Vec<_>>());
        assert_eq!(ACCESSORIES.list(&s).unwrap(), []);
        assert_eq!(
            owned(&s, &names::DRESSPHERES, |s, i| Ok(dressphere(s, i)? > 0)),
            ["Gunner", "Warrior", "Songstress", "Thief"]
        );
        assert_eq!(owned(&s, &names::GARMENT_GRIDS, garment_grid), ["First Steps"]);
        assert_eq!(owned(&s, &names::KEY_ITEMS, key_item), ["New Beginnings Sphere"]);
    }

    #[test]
    fn the_three_records_of_the_primers_agree() {
        let mut s = pc();
        let had = owned(&s, &names::KEY_ITEMS, key_item);
        assert_eq!(had[..3], ["Al Bhed Primer III", "Al Bhed Primer XIX", "Al Bhed Primer XXI"]);
        for i in PRIMERS {
            assert_eq!(key_item(&s, i), Ok(bit(&s.primers, i - PRIMERS.start)));
        }
        assert_eq!(s.primer_count, 3);

        let old = s.clone();
        set_key_item(&mut s, 10, true).unwrap();
        assert_eq!((s.primer_count, bit(&s.primers, 0)), (4, true));
        set_key_item(&mut s, 10, false).unwrap();
        assert!(s == old);
    }

    #[test]
    fn items_are_added_changed_and_removed() {
        let mut s = switch();
        let old = s.clone();
        ITEMS.set(&mut s, 9, 5).unwrap();
        ITEMS.set(&mut s, 0, 99).unwrap();
        assert_eq!(ITEMS.list(&s).unwrap(), [(0, 99), (6, 7), (1, 1), (9, 5)]);
        ITEMS.set(&mut s, 9, 0).unwrap();
        ITEMS.set(&mut s, 0, 14).unwrap();
        ITEMS.set(&mut s, 20, 0).unwrap();
        assert!(s == old, "a freed slot looks like one the game never used");
        assert!(ITEMS.set(&mut s, 0, 100).is_err() && ITEMS.set(&mut s, 68, 1).is_err());
        for i in 0..ACCESSORIES.names.len() {
            ACCESSORIES.set(&mut s, i, 1).unwrap();
        }
        assert_eq!(ACCESSORIES.list(&s).unwrap().len(), 128);
    }

    #[test]
    fn dresspheres_and_grids() {
        let mut s = pc();
        set_dressphere(&mut s, 6, 1).unwrap();
        set_garment_grid(&mut s, 63, true).unwrap();
        assert!(dressphere(&s, 6) == Ok(1) && garment_grid(&s, 63) == Ok(true));
        assert!(set_dressphere(&mut s, 0, 1).is_err() && set_dressphere(&mut s, 30, 1).is_err());
        assert!(set_garment_grid(&mut s, 64, true).is_err());
    }
}
