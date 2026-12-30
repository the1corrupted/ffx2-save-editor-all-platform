//! Story completion: the 525 scenes the game counts, and events that later scenes depend on.
//!
//! **A scene's bit is set until the scene has been seen.** A new game starts with all 525 set (the game stores that
//! total at 0x178) and clears them one by one. Completion is `(525 - bits set) / 5` percent, and the header stores
//! that number at 0x0C: 511 bits give the PC sample its 2%, and 516 give the Switch sample its 1%.
//!
//! ffxx2-save-tool lists the bits as if set meant seen, and counts the events' offsets from the start of the scenes.
//! They count from the start of the save, as in Meth962/FFX2SaveEditor, where both tools have them from.
//!
//! Three entries of that list were wrong. With these corrections the 525 scenes are exactly the bits a new game sets,
//! judging by both samples:
//!
//! * 0x709 (Tobli, Moonflow) had the mask 0x05, which is no single bit. The bit the game sets is bit 2.
//! * 0xAD6 bit 5 is 0x8D6 bit 5. The game never sets the former, and the latter was missing.
//! * 0x439 bit 0 (the Al Bhed girl) is no scene. It is listed as an event, next to the other one in that byte.

pub mod chains;
pub mod chests;
pub(crate) mod data;
pub mod goals;
pub mod points;

use crate::layout::{bit, set_bit, span};
use crate::save::Save;
pub use data::{EVENTS, SCENES};

pub(crate) const FLAGS: usize = span!(scenes_unseen).start;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scene {
    /// Counts from the start of the scene bits.
    pub offset: usize,
    pub bit: u8,
    pub chapter: u8,
    pub place: &'static str,
    pub text: &'static str,
}

impl Scene {
    pub fn seen(&self, save: &Save) -> Result<bool, String> {
        Ok(!bit(&save.scenes_unseen, 8 * self.offset + self.bit as usize))
    }

    /// Mark the scene as seen or not. The percentage in the header follows if it was right before.
    pub fn set_seen(&self, save: &mut Save, seen: bool) -> Result<(), String> {
        let header_was_right = save.shown_completion == percent(save)?;
        set_bit(&mut save.scenes_unseen, 8 * self.offset + self.bit as usize, !seen);
        if header_was_right {
            save.shown_completion = percent(save)?;
        }
        Ok(())
    }
}

/// Something that happened, which later scenes depend on. Unlike a scene's bit, this one should be set once it has;
/// the developers' own saves have them, but neither sample does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Counts from the start of the save.
    pub offset: usize,
    pub bit: u8,
    pub chapter: u8,
    pub place: &'static str,
    pub text: &'static str,
}

impl Event {
    pub fn happened(&self, save: &Save) -> Result<bool, String> {
        save.bit(self.offset, self.bit as usize)
    }

    pub fn set_happened(&self, save: &mut Save, happened: bool) -> Result<(), String> {
        save.set_bit(self.offset, self.bit as usize, happened)
    }
}

/// Whether a change of this byte is one of a scene, an event or the percentage. Bits in it that have no name count too.
pub(crate) fn uses(i: usize) -> bool {
    span!(shown_completion).contains(&i)
        || EVENTS.iter().any(|e| e.offset == i)
        || SCENES.iter().any(|s| FLAGS + s.offset == i)
}

/// How many of the 525 scenes have been seen.
pub fn seen_count(save: &Save) -> Result<usize, String> {
    let mut n = 0;
    for s in SCENES {
        n += s.seen(save)? as usize;
    }
    Ok(n)
}

/// Story completion in percent, as the game shows it.
pub fn percent(save: &Save) -> Result<u8, String> {
    Ok((seen_count(save)? / 5).min(100) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};
    use std::collections::HashSet;

    #[test]
    fn the_scenes_are_exactly_the_bits_the_game_uses() {
        let known: HashSet<_> = SCENES.iter().map(|s| (s.offset, s.bit)).collect();
        assert_eq!((SCENES.len(), known.len()), (525, 525));
        for save in [pc(), switch()] {
            assert_eq!(save.uint(0x178, 4), Ok(525), "the game's own total");
            for i in 0..save.scenes_unseen.len() {
                for bit in 0..8 {
                    let set = save.bit(FLAGS + i, bit).unwrap();
                    assert!(!set || known.contains(&(i, bit as u8)), "{i:#x} bit {bit}");
                }
            }
        }
    }

    #[test]
    fn completion_matches_the_header() {
        for (save, seen) in [(pc(), 14), (switch(), 9)] {
            assert_eq!(seen_count(&save), Ok(seen));
            assert_eq!(percent(&save), Ok(save.shown_completion));
        }
    }

    #[test]
    fn early_saves_have_only_seen_chapter_1() {
        for save in [pc(), switch()] {
            assert!(SCENES.iter().filter(|s| s.seen(&save).unwrap()).all(|s| s.chapter == 1));
        }
    }

    #[test]
    fn marking_scenes_updates_the_header() {
        let mut s = pc();
        let old = s.clone();
        let unseen: Vec<_> = SCENES.iter().filter(|x| !x.seen(&s).unwrap()).collect();
        for x in &unseen {
            x.set_seen(&mut s, true).unwrap();
        }
        assert_eq!((seen_count(&s), s.shown_completion), (Ok(525), 100));
        for x in &unseen {
            x.set_seen(&mut s, false).unwrap();
        }
        assert!(s == old);
    }

    #[test]
    fn no_two_events_share_a_bit() {
        let bits: HashSet<_> = EVENTS.iter().map(|e| (e.offset, e.bit)).collect();
        assert_eq!(bits.len(), EVENTS.len());
    }

    #[test]
    fn events_can_be_set() {
        let mut s = pc();
        let e = &EVENTS[0];
        assert_eq!((e.offset, e.happened(&s)), (0x268, Ok(false)));
        e.set_happened(&mut s, true).unwrap();
        assert_eq!(s.u8(0x268), Ok(1));
    }
}
