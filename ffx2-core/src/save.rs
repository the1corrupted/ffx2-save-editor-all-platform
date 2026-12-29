//! The 91,808 bytes of save data and typed access to them. Every offset counts from the start of the save data.
//!
//! The first 0x40 bytes are a header with what the load screen shows, and the rest is a copy of the game's own
//! `SaveData` structure. So an offset in Fahrenheit's `savedata.cs` plus 0x40 is the offset here.

use crate::crc::ffx2_crc16;
use crate::layout::SaveData;
use std::fmt;
use std::ops::{Deref, DerefMut};
use zerocopy::{FromZeros, IntoBytes};

pub const SAVE_LEN: usize = size_of::<SaveData>();

/// Result of checking the two stored checksums against a fresh one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrcStatus {
    Valid(u16),
    Mismatch { stored: (u16, u16), computed: u16 },
}

/// The data as a struct, `layout::SaveData`. The code of this crate uses its parts directly, as in `save.dresspheres[6]`.
/// The rest of the program can't: a value with a copy elsewhere must be written by the function that knows of the copy.
///
/// The functions below take an address instead, for tables such as `fields` and for values without a name.
#[derive(Clone)]
pub struct Save {
    data: Box<SaveData>,
}

impl PartialEq for Save {
    fn eq(&self, other: &Save) -> bool {
        self.bytes() == other.bytes()
    }
}

impl Eq for Save {}

impl fmt::Debug for Save {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Save({:?})", self.crc_status())
    }
}

impl Deref for Save {
    type Target = SaveData;

    fn deref(&self) -> &SaveData {
        &self.data
    }
}

impl DerefMut for Save {
    fn deref_mut(&mut self) -> &mut SaveData {
        &mut self.data
    }
}

impl Save {
    pub fn from_bytes(b: &[u8]) -> Result<Save, String> {
        if b.len() != SAVE_LEN {
            return Err(format!("save data must be {SAVE_LEN} bytes, got {}", b.len()));
        }
        let mut data = SaveData::new_box_zeroed().map_err(|_| "out of memory")?;
        data.as_mut_bytes().copy_from_slice(b);
        Ok(Save { data })
    }

    pub fn bytes(&self) -> &[u8] {
        self.data.as_bytes()
    }

    fn check(&self, off: usize, len: usize) -> Result<(), String> {
        if off.checked_add(len).is_none_or(|end| end > SAVE_LEN) {
            return Err(format!("range {off:#x}+{len} is outside the save ({} bytes)", SAVE_LEN));
        }
        Ok(())
    }

    pub fn get(&self, off: usize, len: usize) -> Result<&[u8], String> {
        self.check(off, len)?;
        Ok(&self.bytes()[off..off + len])
    }

    pub fn set(&mut self, off: usize, data: &[u8]) -> Result<(), String> {
        self.check(off, data.len())?;
        self.data.as_mut_bytes()[off..off + data.len()].copy_from_slice(data);
        Ok(())
    }

    pub fn u8(&self, off: usize) -> Result<u8, String> {
        Ok(self.get(off, 1)?[0])
    }

    /// Little-endian unsigned integer of 1..=4 bytes.
    pub fn uint(&self, off: usize, size: usize) -> Result<u32, String> {
        if !(1..=4).contains(&size) {
            return Err("size must be 1..=4".into());
        }
        Ok(self.get(off, size)?.iter().rev().fold(0, |a, &b| a << 8 | b as u32))
    }

    /// Write a little-endian unsigned integer of 1..=4 bytes. Refuses a value that doesn't fit.
    pub fn set_uint(&mut self, off: usize, size: usize, v: u32) -> Result<(), String> {
        if !(1..=4).contains(&size) {
            return Err("size must be 1..=4".into());
        }
        if size < 4 && v >> (8 * size) != 0 {
            return Err(format!("{v} doesn't fit in {size} byte(s)"));
        }
        self.set(off, &v.to_le_bytes()[..size])
    }

    /// Bit access; `bit` may exceed 7 and spills into the following bytes.
    pub fn bit(&self, off: usize, bit: usize) -> Result<bool, String> {
        Ok(self.u8(off + bit / 8)? >> (bit % 8) & 1 == 1)
    }

    pub fn set_bit(&mut self, off: usize, bit: usize, on: bool) -> Result<(), String> {
        let at = off + bit / 8;
        let mask = 1u8 << (bit % 8);
        let v = self.u8(at)?;
        self.set(at, &[if on { v | mask } else { v & !mask }])
    }

    pub fn stored_crc(&self) -> (u16, u16) {
        (self.shown_checksum.get(), self.checksum.get())
    }

    pub fn crc_status(&self) -> CrcStatus {
        let (stored, computed) = (self.stored_crc(), ffx2_crc16(self.bytes()));
        if stored == (computed, computed) {
            CrcStatus::Valid(computed)
        } else {
            CrcStatus::Mismatch { stored, computed }
        }
    }

    /// Store a fresh checksum in both places. `SaveFile::to_bytes` does this for every file it writes.
    pub fn update_crc(&mut self) {
        let crc = ffx2_crc16(self.bytes());
        self.shown_checksum.set(crc);
        self.checksum.set(crc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::pc;

    #[test]
    fn numbers_and_bits() {
        let mut s = pc();
        s.set_uint(0x200, 3, 0x01_0203).unwrap();
        assert_eq!((s.uint(0x200, 3).unwrap(), s.u8(0x200).unwrap()), (0x01_0203, 3));
        assert!(s.set_uint(0x200, 1, 256).is_err());
        s.set_uint(0x200, 4, 0).unwrap();
        s.set_bit(0x200, 9, true).unwrap();
        assert!(s.bit(0x200, 9).unwrap() && s.u8(0x201).unwrap() == 2);
        assert!(s.get(SAVE_LEN - 1, 2).is_err() && s.get(usize::MAX, 2).is_err());
    }

    #[test]
    fn an_edit_breaks_the_checksum_until_it_is_updated() {
        let mut s = pc();
        assert_eq!(s.crc_status(), CrcStatus::Valid(0xB736));
        s.set_uint(0x7818, 4, 5).unwrap();
        assert!(matches!(s.crc_status(), CrcStatus::Mismatch { .. }));
        s.update_crc();
        assert!(matches!(s.crc_status(), CrcStatus::Valid(_)));
    }

    /// The struct is the bytes, so undo can keep the changed bytes instead of a copy of the save.
    #[test]
    fn a_log_of_changed_bytes_undoes_edits_of_the_struct() {
        let old = pc();
        let mut s = old.clone();
        s.gil.set(5);
        s.party[1].level = 42;
        s.dresspheres[6] = 1;
        let new = s.clone();
        let changed = |i: &usize| old.bytes()[*i] != new.bytes()[*i];
        let log: Vec<_> = (0..SAVE_LEN).filter(changed).map(|i| (i, old.bytes()[i], new.bytes()[i])).collect();
        assert_eq!(log.len(), 6);
        for &(at, before, _) in &log {
            s.set(at, &[before]).unwrap();
        }
        assert!(s == old && s.gil.get() == 999_999_999);
        for &(at, _, after) in &log {
            s.set(at, &[after]).unwrap();
        }
        assert!(s == new && s.party[1].level == 42);
    }
}
