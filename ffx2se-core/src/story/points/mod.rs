//! The story points a save can be moved to, forward or back: one playthrough of the developers from the prologue to the
//! last battle, in 152 steps. It sides with New Yevon in chapter 2.
//!
//! `Point::apply` sets the story and the place, and nothing that belongs to the player: levels, gil, items, abilities,
//! scores, credits and greens stay. That a save moved like this plays on as it should is untested.

mod data;

use super::chains::CHAINS;
use super::chests::CHESTS;
use super::{percent, SCENES};
use crate::fields::{self, Value};
use crate::names::SAVE_PLACES;
use crate::received;
use crate::save::Save;
use data::{FIELDS, FLAGS, NUMBERS, POINTS, SEEN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// From 1. The number of the developers' save.
    pub number: u8,
    pub chapter: u8,
    pub progress: u16,
    /// An index into `SAVE_PLACES`.
    place: u16,
    /// The same for the load screen, where the first save of a chapter has a title instead.
    shown_place: u16,
    room: u16,
    last_room: u16,
    map: u16,
    last_map: u16,
    spawn_point: u8,
    last_spawn_point: u8,
    scene_group: u8,
    /// The name of the place gives something away.
    pub spoiler: bool,
}

/// All points, in the order of the story.
pub fn all() -> &'static [Point] {
    POINTS
}

/// The numbers of the points at which a value changes, each with the value from then on.
pub(crate) type Changes<T> = &'static [(u8, T)];

/// What a value is at a point: the last change up to there. None if nothing has changed it yet.
pub(crate) fn at<T: Copy>(changes: &[(u8, T)], point: u8) -> Option<T> {
    changes.iter().take_while(|c| c.0 <= point).last().map(|c| c.1)
}

/// Chapter and progress, to tell which of two saves is further. A finished save is further than all points.
fn how_far(save: &Save) -> (u8, u16) {
    match (save.chapter, save.story_progress.get()) {
        (5, 0) => (5, u16::MAX),
        far => far,
    }
}

impl Point {
    /// A place such as "Mushroom Rock", or a title such as "Start of Chapter 2".
    pub fn place(&self) -> &'static str {
        SAVE_PLACES.get(self.shown_place as usize).copied().unwrap_or("?")
    }

    /// Move the story of the save here.
    ///
    /// Scenes that were seen stay seen. Going forward, what the party did apart from this playthrough stays done, and a
    /// result that is recorded follows the choices of the save. Treasure chests stay as they are. Going back, or coming from the Youth League, that is
    /// cleared, since it can't have happened yet. Then the party gets what the game remembers to have given.
    pub fn apply(&self, save: &mut Save) -> Result<(), String> {
        let mut new = save.clone();
        let forward = how_far(save) <= (self.chapter, self.progress) && save.faction != 1;
        for &(offset, changes) in FLAGS {
            let used = changes.iter().fold(0, |all, c| all | c.1);
            let kept = if forward { save.u8(offset)? & !used } else { 0 };
            new.set(offset, &[at(changes, self.number).unwrap_or(0) | kept])?;
        }
        // What is in a chest can still be taken. Going back, those of later chapters can't have been opened.
        for c in CHESTS.iter().filter(|c| !received::is_flag(c.offset, c.bit)) {
            c.set_opened(&mut new, c.opened(save)? && (forward || (1..=self.chapter).contains(&c.chapter)))?;
        }
        for &(offset, size, changes) in NUMBERS {
            match at(changes, self.number) {
                Some(n) => new.set_uint(offset, size, n)?,
                None if forward => {}
                None => new.set_uint(offset, size, 0)?,
            }
        }
        for &(name, changes) in FIELDS {
            let n = match at(changes, self.number) {
                Some(n) => n,
                None if forward => continue,
                None => 0,
            };
            fields::find(name)?.write(&mut new, Value::Int(n))?;
        }
        if !forward {
            for e in super::EVENTS.iter().filter(|e| !FLAGS.iter().any(|f| f.0 == e.offset)) {
                e.set_happened(&mut new, false)?;
            }
        }
        for (scene, &seen) in SCENES.iter().zip(&SEEN) {
            if (1..=self.number).contains(&seen) {
                scene.set_seen(&mut new, true)?;
            }
        }
        new.chapter = self.chapter;
        new.story_progress.set(self.progress);
        new.room.set(self.room);
        new.last_room.set(self.last_room);
        new.event_jump_map_number[0].set(self.map);
        new.event_jump_map_number[1].set(self.last_map);
        // The save has these again, always the same.
        new.rooms_when_saved = [self.room, self.last_room, self.map, self.last_map].map(Into::into);
        new.item_map_room.set(self.room);
        new.shown_chapter = self.chapter.max(1);
        new.spawn_point = self.spawn_point;
        new.last_spawn_point = self.last_spawn_point;
        new.room_again.set(self.room);
        (new.spawn_point_again, new.last_spawn_point_again) = (self.spawn_point, self.last_spawn_point);
        new.battle_scene_group = self.scene_group;
        new.save_place.set(self.place);
        new.shown_place.set(self.shown_place);
        for c in CHAINS {
            c.follow_steps(&mut new)?;
        }
        for thing in received::missing(&new)? {
            thing.give(&mut new)?;
        }
        let done = percent(&new)?;
        new.completion.set(done.into());
        *save = new;
        Ok(())
    }

    /// How many bytes of flags are as they are at this point, and whether the room is.
    fn likeness(&self, save: &Save) -> (usize, bool) {
        let flags = FLAGS.iter().filter(|(offset, c)| save.u8(*offset) == Ok(at(c, self.number).unwrap_or(0))).count();
        (flags, save.room.get() == self.room)
    }
}

/// Whether the save is from before the first point, such as the autosave after the opening.
pub fn is_before_first(save: &Save) -> bool {
    how_far(save) < (POINTS[0].chapter, POINTS[0].progress)
}

/// The point that a save is at, or the closest one before it, as an index into `all`. One from before the first point counts as
/// being at it. None for a finished save.
pub fn closest(save: &Save) -> Option<usize> {
    let far = how_far(save);
    if far.1 == u16::MAX {
        return None;
    }
    let reached = POINTS.iter().map(|p| (p.chapter, p.progress)).filter(|&p| p <= far).max();
    let reached = reached.unwrap_or((POINTS[0].chapter, POINTS[0].progress));
    let same = POINTS.iter().enumerate().filter(|(_, p)| (p.chapter, p.progress) == reached);
    // Of points that are alike, the first.
    same.rev().max_by_key(|(_, p)| p.likeness(save)).map(|(i, _)| i)
}

/// Mark all 525 scenes as not seen. In an empty save, they would all count as seen.
pub fn forget_scenes(save: &mut Save) -> Result<(), String> {
    SCENES.iter().try_for_each(|s| s.set_seen(save, false))
}

/// Start over at the first point, with what a New Game Plus keeps: scenes, levels, gil, items, dresspheres, garment grids
/// and scores. This is what guides say stays. No save shows how the game itself does it.
pub fn new_game_plus(save: &mut Save) -> Result<(), String> {
    POINTS[0].apply(save)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};
    use crate::story::{self, chains};
    use crate::{checks, received};

    #[test]
    fn the_points_are_in_order() {
        assert_eq!(all().len(), 152);
        for (i, p) in all().iter().enumerate() {
            assert_eq!(p.number as usize, i + 1);
            assert!(i == 0 || (all()[i - 1].chapter, all()[i - 1].progress) <= (p.chapter, p.progress));
            assert_ne!(p.place(), "?");
        }
        let orderly = |c: &mut dyn Iterator<Item = u8>| c.collect::<Vec<_>>().is_sorted_by(|a, b| a < b);
        assert!(FLAGS.iter().all(|f| orderly(&mut f.1.iter().map(|c| c.0))));
        assert!(NUMBERS.iter().all(|f| orderly(&mut f.2.iter().map(|c| c.0))));
    }

    /// What the layout has a name for goes by its name, so that no address is given twice.
    #[test]
    fn rows_by_address_are_only_for_unnamed_values() {
        for f in fields::all() {
            let bytes = f.offset..f.offset + f.kind.size();
            let taken = |o: usize, size: usize| o < bytes.end && bytes.start < o + size;
            assert!(!FLAGS.iter().any(|r| taken(r.0, 1)) && !NUMBERS.iter().any(|r| taken(r.0, r.1)), "{}", f.name);
        }
    }

    #[test]
    fn every_point_gives_a_sound_save() {
        for mut s in [pc(), switch()] {
            let before = checks::list(&s).unwrap().len();
            for (i, p) in all().iter().enumerate() {
                p.apply(&mut s).unwrap();
                assert_eq!(closest(&s).map(|c| (all()[c].chapter, all()[c].progress)), Some((p.chapter, p.progress)));
                assert!(received::missing(&s).unwrap().is_empty());
                assert!(checks::list(&s).unwrap().len() <= before, "point {}: {:#?}", i + 1, checks::list(&s));
            }
        }
    }

    #[test]
    fn going_there_twice_changes_nothing_more() {
        let mut s = switch();
        all()[60].apply(&mut s).unwrap();
        let once = s.clone();
        all()[60].apply(&mut s).unwrap();
        assert!(s == once);
        assert_eq!(closest(&s), Some(60));
    }

    #[test]
    fn what_is_the_players_stays() {
        let mut s = switch();
        fields::find("gysahl_greens").unwrap().write(&mut s, Value::Int(12)).unwrap();
        crate::inventory::set_dressphere(&mut s, 7, 3).unwrap();
        let seen = story::seen_count(&s).unwrap();
        for i in [151, 0] {
            all()[i].apply(&mut s).unwrap();
            assert_eq!(fields::find("gysahl_greens").unwrap().read(&s), Ok(Value::Int(12)));
            assert_eq!(crate::inventory::dressphere(&s, 7), Ok(3));
            assert!(story::seen_count(&s).unwrap() > seen + 300);
        }
    }

    #[test]
    fn chests_stay_closed_going_forward_and_close_going_back() {
        let mut s = switch();
        let mine = || CHESTS.iter().filter(|c| !received::is_flag(c.offset, c.bit));
        let opened = |s: &Save| mine().filter(|c| c.opened(s) == Ok(true)).count();
        let before = opened(&s);
        all()[151].apply(&mut s).unwrap();
        assert_eq!(opened(&s), before);
        mine().for_each(|c| c.set_opened(&mut s, true).unwrap());
        all()[151].apply(&mut s).unwrap();
        assert_eq!(opened(&s), mine().count());
        all().iter().find(|p| p.chapter == 2).unwrap().apply(&mut s).unwrap();
        assert!(mine().all(|c| c.opened(&s) == Ok(c.chapter == 1 || c.chapter == 2)));
        new_game_plus(&mut s).unwrap();
        assert_eq!(opened(&s), 0);
    }

    /// A choice made before a skip decides the result, not the one of the playthrough.
    #[test]
    fn own_choices_count_going_forward() {
        let mut s = switch();
        let moonflow = chains::CHAINS.iter().find(|c| c.name == "Moonflow").unwrap();
        let end = all().len() - 1;
        let mut without = s.clone();
        all()[end].apply(&mut without).unwrap();
        assert_ne!(moonflow.outcome(&without), Ok(chains::Outcome::Good));
        for i in 0..3 {
            moonflow.set_step(&mut s, i, true).unwrap();
        }
        all()[end].apply(&mut s).unwrap();
        assert_eq!(moonflow.outcome(&s), Ok(chains::Outcome::Good));
    }

    #[test]
    fn a_save_from_before_the_first_point_counts_as_at_it() {
        let mut s = pc();
        assert!(!is_before_first(&s));
        s.story_progress.set(554);
        assert!(is_before_first(&s) && closest(&s) == Some(0));
        crate::inventory::ITEMS.clear(&mut s).unwrap();
        assert!(!crate::supplies::lacking(&s).unwrap().is_empty(), "there is something to suggest");
        all()[0].apply(&mut s).unwrap();
        assert!(!is_before_first(&s) && closest(&s) == Some(0));
        s.chapter = 5;
        s.story_progress.set(0);
        assert!(!is_before_first(&s), "a finished save isn't an early one");
    }

    #[test]
    fn a_skip_sets_every_copy_of_the_place() {
        let mut s = switch();
        all()[2].apply(&mut s).unwrap();
        assert_eq!((s.room_again.get(), s.spawn_point_again, s.last_spawn_point_again), (179, 4, 0));
        fields::find("spawn_point").unwrap().write(&mut s, Value::Int(7)).unwrap();
        assert_eq!((s.spawn_point, s.spawn_point_again), (7, 7));
    }

    #[test]
    fn a_finished_save_is_at_no_point() {
        let mut s = switch();
        s.chapter = 5;
        s.story_progress.set(0);
        assert_eq!(closest(&s), None);
        new_game_plus(&mut s).unwrap();
        assert_eq!(closest(&s), Some(0));
    }
}
