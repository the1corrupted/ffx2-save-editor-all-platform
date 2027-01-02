//! The chocobos of the ranch in the Calm Lands.
//!
//! The first four are runners, which can be sent out, and the rest wait in reserve.

use crate::save::Save;

/// How many the ranch has room for.
pub const ROOM: usize = 14;
pub const RUNNERS: usize = 4;
pub const TOP_LEVEL: u8 = 5;
pub const TOP_HEART: u8 = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature {
    Bold = 1,
    Normal,
    Timid,
}

impl Nature {
    pub const ALL: [Nature; 3] = [Nature::Bold, Nature::Normal, Nature::Timid];

    pub fn label(self) -> &'static str {
        match self {
            Nature::Bold => "Bold",
            Nature::Normal => "Normal",
            Nature::Timid => "Timid",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chocobo {
    pub level: u8,
    /// The highest level that it can get to.
    pub max_level: u8,
    /// None if the save has a number that the game doesn't use.
    pub nature: Option<Nature>,
    pub heart: u8,
}

impl Chocobo {
    /// The best one that the party can catch, at level 1 as the game has it.
    pub const NEW: Chocobo = Chocobo { level: 1, max_level: TOP_LEVEL, nature: Some(Nature::Bold), heart: TOP_HEART };
}

pub fn list(save: &Save) -> Vec<Chocobo> {
    let one = |i: usize| Chocobo {
        level: save.chocobo_levels[i],
        max_level: save.chocobo_max_levels[i],
        nature: Nature::ALL.into_iter().find(|&n| n as u8 == save.chocobo_natures[i]),
        heart: save.chocobo_hearts[i],
    };
    (0..count(save)).map(one).collect()
}

fn count(save: &Save) -> usize {
    usize::from(save.ranch_chocobos).min(ROOM)
}

/// Whether a runner is out on a trip.
pub fn is_away(save: &Save, i: usize) -> bool {
    save.chocobo_trips.get(i).is_some_and(|&t| t != 0)
}

/// Change one. The greens it was fed count toward the next level, so they go when the level changes.
pub fn set(save: &mut Save, i: usize, to: Chocobo) -> Result<(), String> {
    if i >= count(save) {
        return Err(format!("the ranch has no chocobo {}", i + 1));
    }
    if to.level != save.chocobo_levels[i] {
        save.chocobo_greens[i].set(0);
    }
    save.chocobo_levels[i] = to.level.clamp(1, TOP_LEVEL);
    save.chocobo_max_levels[i] = to.max_level.clamp(save.chocobo_levels[i], TOP_LEVEL);
    if let Some(n) = to.nature {
        save.chocobo_natures[i] = n as u8;
    }
    save.chocobo_hearts[i] = to.heart.min(TOP_HEART);
    Ok(())
}

pub fn add(save: &mut Save) -> Result<(), String> {
    let i = count(save);
    if i == ROOM {
        return Err(format!("the ranch has room for {ROOM} chocobos"));
    }
    save.ranch_chocobos = i as u8 + 1;
    save.chocobo_greens[i].set(0);
    set(save, i, Chocobo::NEW)
}

/// Let one go. The last one takes its place, as in the game.
pub fn remove(save: &mut Save, i: usize) -> Result<(), String> {
    let last = count(save).checked_sub(1).filter(|&last| i <= last).ok_or("the ranch has no such chocobo")?;
    if is_away(save, i) || is_away(save, last) {
        return Err("a chocobo on a trip can't be let go".into());
    }
    save.chocobo_greens.swap(i, last);
    save.chocobo_greens[last].set(0);
    let take = |all: &mut [u8; ROOM]| all[i] = std::mem::take(&mut all[last]);
    take(&mut save.chocobo_levels);
    take(&mut save.chocobo_max_levels);
    take(&mut save.chocobo_natures);
    take(&mut save.chocobo_hearts);
    save.ranch_chocobos = last as u8;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn chocobos_come_and_go() {
        let mut s = switch();
        while !list(&s).is_empty() {
            s.chocobo_trips = [0; RUNNERS];
            remove(&mut s, 0).unwrap();
        }
        assert!(remove(&mut s, 0).is_err() && set(&mut s, 0, Chocobo::NEW).is_err());
        for _ in 0..ROOM {
            add(&mut s).unwrap();
        }
        assert!(add(&mut s).is_err());
        assert_eq!(list(&s), [Chocobo::NEW; ROOM]);

        let best = Chocobo { level: 5, max_level: 2, nature: Some(Nature::Timid), heart: 200 };
        s.chocobo_greens[13].set(8);
        set(&mut s, 13, best).unwrap();
        let kept = Chocobo { max_level: 5, heart: 100, ..best };
        assert_eq!((list(&s)[13], s.chocobo_greens[13].get()), (kept, 0));

        // The last one takes the place of the one that leaves.
        remove(&mut s, 5).unwrap();
        assert_eq!((list(&s).len(), list(&s)[5], s.chocobo_levels[13]), (13, kept, 0));

        s.chocobo_trips[1] = 2;
        assert!(is_away(&s, 1) && remove(&mut s, 1).is_err());
        assert_eq!(s.ranch_chocobos, 13);
    }
}
