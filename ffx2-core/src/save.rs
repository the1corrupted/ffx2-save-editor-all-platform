//! The 91,808 bytes of save data and typed access to them. Every offset counts from the start of the save data.
//!
//! The first 0x40 bytes are a header with what the load screen shows, and the rest is a copy of the game's own
//! `SaveData` structure. So an offset in Fahrenheit's `savedata.cs` plus 0x40 is the offset here.

use crate::crc::{ffx2_crc16, SLOTS};

pub const SAVE_LEN: usize = 91808;

/// Result of checking the two stored checksums against a fresh one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrcStatus {
    Valid(u16),
    Mismatch { stored: (u16, u16), computed: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Save {
    buf: Vec<u8>,
}

impl Save {
    pub fn from_bytes(b: &[u8]) -> Result<Save, String> {
        if b.len() != SAVE_LEN {
            return Err(format!("save data must be {SAVE_LEN} bytes, got {}", b.len()));
        }
        Ok(Save { buf: b.to_vec() })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buf
    }

    fn check(&self, off: usize, len: usize) -> Result<(), String> {
        if off.checked_add(len).is_none_or(|end| end > self.buf.len()) {
            return Err(format!("range {off:#x}+{len} is outside the save ({} bytes)", self.buf.len()));
        }
        Ok(())
    }

    pub fn get(&self, off: usize, len: usize) -> Result<&[u8], String> {
        self.check(off, len)?;
        Ok(&self.buf[off..off + len])
    }

    pub fn set(&mut self, off: usize, data: &[u8]) -> Result<(), String> {
        self.check(off, data.len())?;
        self.buf[off..off + data.len()].copy_from_slice(data);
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
        let r = |o: usize| u16::from_le_bytes([self.buf[o], self.buf[o + 1]]);
        (r(SLOTS[0]), r(SLOTS[1]))
    }

    pub fn crc_status(&self) -> CrcStatus {
        let (stored, computed) = (self.stored_crc(), ffx2_crc16(&self.buf));
        if stored == (computed, computed) {
            CrcStatus::Valid(computed)
        } else {
            CrcStatus::Mismatch { stored, computed }
        }
    }

    /// Store a fresh checksum in both places. `SaveFile::to_bytes` does this for every file it writes.
    pub fn update_crc(&mut self) {
        let crc = ffx2_crc16(&self.buf).to_le_bytes();
        for o in SLOTS {
            self.buf[o..o + 2].copy_from_slice(&crc);
        }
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
}
