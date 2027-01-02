//! In-game text encoding of the English version: one byte per character, zero terminated.
//!
//! The game keeps its characters in a table (`ffx2_encoding/ffx2sjistbl_us.bin`), and a byte is a position in it,
//! counted from 0x30. The table is known from Fahrenheit (`core/fh/sjistbl.cs`, MIT). The game's English texts and the
//! letters of its name screen (`battle/kernel/menu_txt.bin`) were read with it as a check.
//!
//! Two things differ from the game's table, so that names can be typed on a keyboard: the quotes and the backtick
//! between the ASCII characters are the plain ones, and 0xA7 is a capital Ç, which its place between Ä and È calls for.

/// The byte of the first character in `CHARS`. The ones below are commands, such as a new line.
const FIRST: u8 = 0x30;

const CHARS: &str = concat!(
    "0123456789",
    " !\"#$%&'()*+,-./:;<=>?",
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~",
    "·【】♪♥ “”— ¡↑↓←→¨«º »¿",
    "ÀÁÂÄÇÈÉÊËÌÍÎÏÑÒÓÔÖÙÚÛÜßàáâäçèéêëìíîïñòóôöùúûü",
    ",ƒ„…'’•-~™ ›§©ª®±²³¼½¾×÷‹… ǎ★☆■∞",
);

/// The byte of '?', which stands for characters the game doesn't have.
const UNKNOWN: u8 = 0x4F;

/// Decode a zero-terminated string starting at `off`.
pub fn decode(buf: &[u8], off: usize) -> String {
    let chars: Vec<char> = CHARS.chars().collect();
    let text = buf.iter().skip(off).take_while(|&&b| b != 0);
    text.map(|b| b.checked_sub(FIRST).and_then(|i| chars.get(i as usize)).copied().unwrap_or('?')).collect()
}

/// Whether the game has this letter.
pub fn has(letter: char) -> bool {
    CHARS.contains(letter)
}

/// Encode `s` for the game (no terminator). A character that the table has twice gets its first byte.
pub fn encode(s: &str) -> Vec<u8> {
    let byte = |c| CHARS.chars().zip(FIRST..).find(|&(x, _)| x == c).map_or(UNKNOWN, |(_, b)| b);
    s.chars().map(byte).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes() {
        assert_eq!(encode("Yuna"), [0x68, 0x84, 0x7D, 0x70]);
        assert_eq!(decode(&encode("Right Pistil ~09"), 0), "Right Pistil ~09");
    }

    #[test]
    fn the_runs_start_where_the_game_has_them() {
        for (byte, c) in [(0x30, "0"), (0x3A, " "), (0x50, "A"), (0x70, "a"), (0x8D, "~"), (0xA3, "À"), (0xB9, "ß")] {
            assert_eq!((encode(c), decode(&[byte], 0)), (vec![byte], c.to_string()));
        }
        assert_eq!(decode(&[0xEF], 0), "∞", "the last one");
        assert_eq!(CHARS.chars().count(), 0xF0 - 0x30);
    }

    #[test]
    fn unknown_characters_become_question_marks() {
        assert_eq!(encode("Ж"), [UNKNOWN]);
        assert_eq!(decode(&[0x10, UNKNOWN, 0xF0, 0, 0x50], 0), "???");
        assert_eq!(decode(&[], 5), "");
    }

    #[test]
    fn every_printable_ascii_character_but_the_at_sign_survives() {
        let all: String = (' '..='~').filter(|&c| c != '@').collect();
        assert_eq!(decode(&encode(&all), 0), all);
    }
}
