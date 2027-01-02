use super::*;
use crate::compare::compare;
use crate::copying::What;
use crate::fixtures::{pc, switch};
use crate::inventory::ACCESSORIES;

const COYOTE: usize = 9;
const FLAME_DRAGON: usize = 0x7A;

fn with(id: usize, level: u32) -> (Save, usize) {
    let mut s = switch();
    let slot = add(&mut s, id, level).unwrap();
    (s, slot)
}

#[test]
fn new_creatures_are_like_the_ones_the_game_makes() {
    // As in saves that ship with the game.
    let (s, slot) = with(COYOTE, 3);
    assert_eq!(super::stats(&s, slot), [219, 16, 24, 33, 40, 23, 48, 105, 12, 13]);
    assert_eq!((record(&s, slot).next_level_exp.get(), name(&s, slot).as_str()), (36, "Coyote"));
    assert_eq!(chosen(&s, slot, false), [Some(0x302D), Some(0x41DB), None, None]);
    assert_eq!(abilities(&s, slot), [0x302D, 0x41DB]);
    let (s, slot) = with(FLAME_DRAGON, 38);
    assert_eq!(super::stats(&s, slot), [6401, 180, 146, 82, 124, 81, 182, 115, 5, 16]);
    assert_eq!(record(&s, slot).next_level_exp.get(), 67723);
    assert_eq!(chosen(&s, slot, true), [Some(0x809F), Some(0x802D), None, None]);
    assert_eq!(record(&s, slot).affinities.map(|a| a.get())[..3], [240, 80, 160]);
}

#[test]
fn explanations_end_at_the_stats() {
    for (id, level) in [(COYOTE, 3), (FLAME_DRAGON, 99)] {
        let (mut s, slot) = with(id, level);
        for dressphere in [0, 1, 9] {
            for (accessories, grid) in [([None, None], 0), ([Some(48), Some(124)], 1)] {
                let c = record_mut(&mut s, slot);
                c.dressphere.set(0x5000 + dressphere);
                c.garment_grid.set(grid);
                c.accessory_1.set(accessories[0].map_or(0, |a| 0x9000 + a));
                c.accessory_2.set(accessories[1].map_or(0, |a| 0x9000 + a));
                for (i, n) in totals(&s, slot).unwrap().into_iter().enumerate() {
                    match recipe(&s, slot, i) {
                        Some(r) => assert_eq!(r.explain(i).1, i64::from(n), "{}", r.explain(i).0),
                        None => assert!(!grid_is_known(&s, slot)),
                    }
                }
            }
        }
    }
    let (s, slot) = with(COYOTE, 3);
    assert!(explain(&s, slot, 0).unwrap().starts_with("Level 3 as Coyote: 3 × "));
}

#[test]
fn there_is_room_for_eight_who_stand_behind_the_party() {
    let mut s = switch();
    let before = (0..SLOTS).filter(|&i| taken(&s, i)).count();
    for _ in before..SLOTS {
        add(&mut s, COYOTE, 10).unwrap();
    }
    let old = s.clone();
    assert!(add(&mut s, COYOTE, 10).is_err() && s == old);
    let order: Vec<_> = s.extended_party.iter().copied().filter(|&c| c != NOBODY).collect();
    assert!((15..23).all(|c| order.iter().filter(|&&o| o == c).count() == 1), "{order:?}");
}

#[test]
fn every_kind_can_be_added_and_levelled() {
    let mut count = 0;
    for kind in to_add() {
        let (mut s, slot) = with(kind.id, 1);
        assert!(agrees(&s, slot) && species(&s, slot).unwrap().name == kind.name && name(&s, slot) == kind.name);
        learn_all(&mut s, slot).unwrap();
        for level in [2, 50, 99] {
            set_level(&mut s, slot, level).unwrap();
            assert!(agrees(&s, slot) && u32::from(record(&s, slot).level) == level, "{}", kind.name);
        }
        let known = abilities(&s, slot);
        assert!(!known.is_empty(), "{}", kind.name);
        assert!(known.iter().all(|&id| !ability_name(id).starts_with("An ability")), "{}", kind.name);
        count += 1;
    }
    assert_eq!(count, 127 + 64, "those on the list of the airship, and the hidden ones");
    assert!(NAMES.is_sorted_by_key(|n| n.0) && SPECIES.is_sorted_by_key(|s| s.id));
}

/// Each of the additions on every kind, and back.
#[test]
fn every_kind_can_be_renamed_dressed_and_released() {
    for kind in to_add() {
        let old = switch();
        let (mut s, slot) = with(kind.id, 20);
        rename(&mut s, slot, " Kitty 2 ").unwrap();
        assert_eq!((name(&s, slot), original_name(&s, slot)), ("Kitty 2".into(), kind.name.into()));
        restore_name(&mut s, slot);
        assert_eq!(name(&s, slot), kind.name);
        ACCESSORIES.set(&mut s, 7, 1).unwrap();
        let bag = ACCESSORIES.list(&s).unwrap();
        let to = Gear { dressphere: 11, garment_grid: 61, accessories: [Some(7), None] };
        set_gear(&mut s, slot, to).unwrap();
        assert!(gear(&s, slot) == to && agrees(&s, slot), "{}", kind.name);
        assert_eq!(ACCESSORIES.list(&s).unwrap().len(), bag.len() - 1, "it is taken out of the bag");
        release(&mut s, slot).unwrap();
        assert!(!taken(&s, slot) && s.extended_party == old.extended_party);
        assert_eq!(ACCESSORIES.list(&s).unwrap(), bag);
        assert_eq!(add(&mut s, kind.id, 20), Ok(slot), "the place is free again");
    }
}

/// As the two saves from the start of a game have them, apart from a placeholder for the name in the one for Steam.
#[test]
fn a_place_that_was_released_is_like_one_never_used() {
    for old in [pc(), switch()] {
        let mut s = old.clone();
        let slot = add(&mut s, COYOTE, 30).unwrap();
        release(&mut s, slot).unwrap();
        let names = parts(slot)[1].clone();
        for r in parts(slot).into_iter().filter(|r| *r != names || old == switch()) {
            let differ: Vec<_> = r.filter(|&i| s.bytes()[i] != old.bytes()[i]).collect();
            let deaths = span!(guests).start + (FIRST + slot) * size_of::<Character>() + offset_of!(Character, deaths);
            assert!(differ.iter().all(|i| (deaths..deaths + 4).contains(i)), "{differ:#x?}");
        }
    }
}

#[test]
fn what_the_game_cant_have_is_refused() {
    let (mut s, slot) = with(COYOTE, 3);
    let old = s.clone();
    for name in ["", "   ", "Seventeen letters", "Жук"] {
        assert!(rename(&mut s, slot, name).is_err(), "{name}");
    }
    let now = gear(&s, slot);
    assert!(set_gear(&mut s, slot, Gear { dressphere: 15, ..now }).is_err(), "a special one");
    assert!(set_gear(&mut s, slot, Gear { garment_grid: 64, ..now }).is_err());
    ACCESSORIES.set(&mut s, 9, 0).unwrap();
    assert!(set_gear(&mut s, slot, Gear { accessories: [None, Some(9)], ..now }).is_err(), "none to spare");
    assert!(release(&mut s, slot + 1).is_err() && s == old);
    assert!(SPECIES.iter().all(|k| k.name.chars().count() <= LONGEST_NAME));
    let people: Vec<_> = to_add().filter(|k| k.is_story_character()).map(|k| k.name).collect();
    assert!(people.len() == 15 && people.contains(&"Kimahri") && !people.contains(&"Coyote"), "{people:?}");
}

#[test]
fn names_agree_with_the_bestiary() {
    for m in bestiary::MONSTERS {
        if let Some(s) = SPECIES.iter().find(|s| s.id == m.id) {
            assert_eq!(s.name, m.name);
        }
    }
}

#[test]
fn level_and_experience_go_together() {
    let (mut s, slot) = with(COYOTE, 3);
    set_experience(&mut s, slot, 0).unwrap();
    assert_eq!(record(&s, slot).level, 1);
    set_experience(&mut s, slot, 36).unwrap();
    assert_eq!(record(&s, slot).level, 4);
    set_level(&mut s, slot, 99).unwrap();
    assert_eq!(record(&s, slot).next_level_exp.get(), 0);
    set_experience(&mut s, slot, u32::MAX).unwrap();
    assert_eq!((record(&s, slot).level, record(&s, slot).experience.get()), (99, u32::MAX));
    assert!(set_level(&mut s, slot, 100).is_err() && set_level(&mut s, slot, 0).is_err());
    let empty = (0..SLOTS).find(|&i| !taken(&s, i)).unwrap();
    assert!(set_level(&mut s, empty, 5).is_err() && learn(&mut s, empty, 0x302D, true).is_err());
}

#[test]
fn hp_stops_at_9999_without_break_hp_limit() {
    let (mut s, slot) = with(FLAME_DRAGON, 40);
    set_bonus(&mut s, slot, 0, 20_000).unwrap();
    assert_eq!(record(&s, slot).max_hp.get(), 9999);
    learn(&mut s, slot, BREAK_HP[0], true).unwrap();
    assert!(record(&s, slot).max_hp.get() > 20_000 && record(&s, slot).hp == record(&s, slot).max_hp);
    learn(&mut s, slot, BREAK_HP[0], false).unwrap();
    assert_eq!((record(&s, slot).max_hp.get(), record(&s, slot).hp.get()), (9999, 9999));
    assert!(set_bonus(&mut s, slot, 2, 256).is_err());
}

#[test]
fn stats_someone_changed_by_hand_stay() {
    let (mut s, slot) = with(COYOTE, 3);
    record_mut(&mut s, slot).strength = 200;
    set_level(&mut s, slot, 50).unwrap();
    assert_eq!((record(&s, slot).strength, record(&s, slot).level), (200, 50));
}

#[test]
fn chosen_abilities_are_known_and_different() {
    let (mut s, slot) = with(COYOTE, 3);
    let list = |s: &Save| chosen(s, slot, false);
    assert!(set_chosen(&mut s, slot, 2, 0x40C1).is_err());
    learn(&mut s, slot, 0x40C1, true).unwrap();
    assert_eq!(list(&s), [Some(0x302D), Some(0x41DB), Some(0x40C1), None]);
    set_chosen(&mut s, slot, 0, 0x40C1).unwrap();
    assert_eq!(list(&s), [Some(0x40C1), Some(0x41DB), Some(0x302D), None]);
    set_chosen(&mut s, slot, 3, 0x40C1).unwrap();
    assert_eq!(list(&s), [None, Some(0x41DB), Some(0x302D), Some(0x40C1)]);
    learn(&mut s, slot, 0x40C1, false).unwrap();
    clear_chosen(&mut s, slot, false, 1);
    assert_eq!(list(&s), [None, None, Some(0x302D), None]);
    assert!(learn(&mut s, slot, 0x9000, true).is_err() && learn(&mut s, slot, 0x3250, true).is_err());
}

#[test]
fn every_edit_has_a_line_and_can_be_copied() {
    let (old, slot) = with(COYOTE, 3);
    let mut new = old.clone();
    set_level(&mut new, slot, 20).unwrap();
    set_bonus(&mut new, slot, 6, 9).unwrap();
    learn_all(&mut new, slot).unwrap();
    let c = compare(&old, &new).unwrap();
    assert!(c.unmapped.is_empty() && c.known.iter().all(|g| g.title == "Creatures"), "{}", c.text());
    assert!(!crate::changes::between(&old, &new).iter().any(|l| l.contains("other byte")));
    let mut to = old.clone();
    What::Creature(slot).copy(&new, &mut to).unwrap();
    assert!(to == new);

    // A creature that only one of them has.
    for (from, mut to) in [(new.clone(), pc()), (pc(), new.clone())] {
        assert!(!crate::changes::between(&to, &from).is_empty());
        (0..SLOTS).for_each(|i| What::Creature(i).copy(&from, &mut to).unwrap());
        assert!((0..SLOTS).all(|i| parts(i).into_iter().all(|r| from.bytes()[r.clone()] == to.bytes()[r])));
        assert_eq!(
            (0..SLOTS).map(|i| taken(&to, i)).collect::<Vec<_>>(),
            (0..SLOTS).map(|i| taken(&from, i)).collect::<Vec<_>>()
        );
    }
}
