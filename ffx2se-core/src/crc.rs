//! CRC-16 used by the PC and Switch saves.
//!
//! The same checksum as FFX, over another range: CRC-16/CCITT (poly 0x1021), init 0xFFFF, final XOR 0xFFFF, with a
//! table that has one quirk: **entry 255 is 0**, not the standard 0x1EF0. The game itself has that gap, so do not
//! "fix" it. It covers 0x40..0x1626C. The second of its two copies lies inside that range and counts as zero.
//!
//! The quirk also makes this a weak checksum. Saves end in about 36 KB of zeros early in the game, and those bring one
//! state in 15 to 0. So a stored checksum of 0xFFFF is common and no sign of a fault.

use crate::layout::span;
use std::ops::Range;

/// The checksummed bytes, counted from the start of the save data. The 64-byte header before it isn't covered.
pub const RANGE: Range<usize> = 0x40..0x1626C;
/// Where the checksum is stored, twice, as a little-endian u16.
pub const SLOTS: [usize; 2] = [span!(shown_checksum).start, span!(checksum).start];

const fn make_table() -> [u16; 256] {
    let mut t = [0u16; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = (i as u16) << 8;
        let mut j = 0;
        while j < 8 {
            c = if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 };
            j += 1;
        }
        t[i] = c;
        i += 1;
    }
    t[255] = 0; // the game's quirk, see module docs
    t
}

static TABLE: [u16; 256] = make_table();

/// Compute the checksum of the save data in `buf`, which must reach at least the end of `RANGE`.
pub fn ffx2_crc16(buf: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for (i, &stored) in buf[RANGE].iter().enumerate() {
        let at = RANGE.start + i;
        let b = if at == SLOTS[1] || at == SLOTS[1] + 1 { 0 } else { stored };
        crc = (crc << 8) ^ TABLE[(((crc >> 8) as u8) ^ b) as usize];
    }
    crc ^ 0xFFFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{PC, SWITCH};

    #[test]
    fn reproduces_the_checksums_the_game_stored() {
        assert_eq!(ffx2_crc16(PC), 0xB736);
        assert_eq!(ffx2_crc16(&SWITCH[8..]), 0x3F0E);
    }

    #[test]
    fn the_quirk_is_needed() {
        assert_eq!((TABLE[1], TABLE[254], TABLE[255]), (0x1021, 0x0ED1, 0));
    }
}
