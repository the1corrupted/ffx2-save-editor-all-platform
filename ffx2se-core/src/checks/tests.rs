use super::*;
use crate::fields::{find, Value};
use crate::fixtures::{pc, switch};
use crate::layout::{set_bit, span};
use crate::save::SAVE_LEN;
use crate::story::data::{BESAID_COMPLETE, GARIK_BEATEN, MACALANIA_CONCLUDED};

fn texts(save: &Save) -> Vec<String> {
    list(save).unwrap().into_iter().map(|p| p.text).collect()
}

/// Fix whatever is first until nothing is left.
fn fix_all(save: &mut Save) {
    for _ in 0..200 {
        let Some(p) = list(save).unwrap().into_iter().next() else { return };
        p.fix.apply(save).unwrap_or_else(|e| panic!("{p:?}: {e}"));
        assert!(!list(save).unwrap().contains(&p), "still there after its fix: {p:?}");
    }
    panic!("the fixes go round in circles: {:?}", texts(save));
}

#[test]
fn a_new_game_has_no_problems() {
    assert_eq!(texts(&switch()), Vec::<String>::new());
}

/// This save was edited before it was shared, but nothing in it is dangerous.
#[test]
fn an_edited_save_has_only_reviews() {
    let mut s = pc();
    let problems = list(&s).unwrap();
    assert!(!problems.is_empty() && problems.iter().all(|p| p.level == Level::Review), "{problems:#?}");
    fix_all(&mut s);
}

/// Let Yuna learn something of this dressphere that isn't known from the start.
fn teach(s: &mut Save, sphere: usize) {
    let lesson = abilities::LESSONS[sphere].iter().find(|l| !l.start && l.needs.is_empty()).unwrap();
    abilities::set_points(s, 0, lesson.ability, 1).unwrap();
}

fn one_chocobo(s: &mut Save, then: fn(&mut Save)) {
    if crate::chocobos::list(s).is_empty() {
        crate::chocobos::add(s).unwrap();
    }
    then(s);
}

fn one_creature(s: &mut Save, then: fn(&mut crate::layout::Character)) {
    let first = creatures::to_add().next().unwrap().id;
    assert_eq!(creatures::add(s, first, 20), Ok(0));
    then(&mut s.guests[12]);
}

/// Blitzball as it is after the first visit, as far as this needs it.
fn team(s: &mut Save) {
    s.blitzball_is_set_up = 1;
    s.blitzball_team_sizes[5] = 1;
    s.blitzball_teams[5][0] = 94;
    blitzball::set_wins(s, 0).unwrap();
}

/// One edit each, with the level and the start of the text that it should give, and the only one of that level.
#[test]
fn each_edit_is_noticed_and_fixed() {
    type Edit = fn(&mut Save);
    use Level::{Review, Risk};
    let cases: &[(Edit, Level, &str)] = &[
        (|s| s.party[0].hp.set(9999), Risk, "Yuna has more HP than"),
        (|s| s.party[1].hp.set(0), Risk, "Rikku has 0 HP"),
        (|s| s.party[2].strength = 200, Review, "Paine's stats"),
        (|s| stats::set_bonus(s, 0, 2, 9).unwrap(), Review, "Yuna has a permanent bonus on 1 stat"),
        (|s| s.party[0].experience.set(5_000_000), Review, "Yuna's experience"),
        (|s| s.party[0].level = 0, Risk, "Yuna Level is 0"),
        (|s| s.party[0].level = 150, Risk, "Yuna Level is 150"),
        (|s| s.party[1].garment_grid.set(64), Risk, "Rikku wears a garment grid that doesn't exist"),
        // Yuna's own version of Trainer, a special one, and no dressphere at all.
        (|s| stats::set_dressphere(s, 1, 0x500C).unwrap(), Risk, "Rikku wears a dressphere she can't"),
        (|s| stats::set_dressphere(s, 0, 0x500F).unwrap(), Risk, "Yuna wears a dressphere she can't"),
        (|s| stats::set_dressphere(s, 0, 0).unwrap(), Risk, "Yuna wears a dressphere she can't"),
        (|s| s.party[2].previous_dressphere.set(0x5002), Risk, "Paine's two records"),
        (|s| s.party[2].accessory_2.set(0x9080), Risk, "Paine wears an accessory"),
        (|s| s.garment_grids[0] = 0, Risk, "The party wears"),
        (|s| s.dresspheres[1] = 0, Risk, "Gunner in use, but the party has none"),
        (|s| s.dresspheres[1] = 128, Risk, "The party has more than 127 of Gunner"),
        (|s| s.dresspheres[17] = 1, Review, "The party has 1 dressphere that"),
        (|s| s.dresspheres[24] = 1, Review, "The party has 1 dressphere that"),
        (|s| s.grid_spheres[3][0] = 15, Risk, "Undying Storm can't hold"),
        (|s| s.party_2 = s.party_1, Risk, "The party order"),
        (|s| s.items[60].set(0x2000), Risk, "The item Potion is on more than one line"),
        (|s| s.items[60].set(0x2FFF), Risk, "The item 0x2FFF doesn't exist"),
        (|s| s.item_counts[0] = 100, Risk, "The item Potion has a count"),
        (|s| s.accessories[50].set(0x9001), Risk, "The accessory"),
        (|s| set_bit(&mut s.key_items, 20, true), Risk, "The records of the Al Bhed"),
        (|s| inventory::set_key_item(s, 20, true).unwrap(), Review, "The Al Bhed primers aren't"),
        (|s| set_bit(&mut s.key_items, 69, true), Review, "Calm Lands Free Pass and the hover"),
        (|s| s.chapter = 4, Risk, "Chapter 4 doesn't go with"),
        (|s| s.chapter = 6, Risk, "Chapter is 6"),
        (|s| s.set_bit(0x369, 6, true).unwrap(), Review, "The game has given Samurai dressphere"),
        (|s| BESAID_COMPLETE.set_happened(s, true).unwrap(), Review, "How Besaid ended"),
        (
            |s| [GARIK_BEATEN, MACALANIA_CONCLUDED].iter().for_each(|e| e.set_happened(s, true).unwrap()),
            Review,
            "How Macalania",
        ),
        (|s| s.coins[5] = 3, Review, "1 coin of Sphere Break"),
        (|s| s.trap_pods = [20, 0, 21, 0, 0, 0, 0, 0], Review, "The trap pods"),
        (|s| one_chocobo(s, |s| s.chocobo_natures[0] = 0), Review, "The ranch has 1 chocobo"),
        (|s| one_chocobo(s, |s| s.chocobo_max_levels[0] = 0), Review, "The ranch has 1 chocobo"),
        (|s| s.experiment_special.set(3), Review, "The Experiment's level in Special"),
        (|s| one_creature(s, |c| c.experience.set(0)), Review, "Creature 1, Sallet: the experience"),
        (|s| one_creature(s, |c| c.level = 120), Review, "Creature 1, Sallet: the experience"),
        (|s| one_creature(s, |c| c.strength = 200), Review, "Creature 1, Sallet: the stats"),
        (|s| one_creature(s, |c| c.hp.set(99_999)), Review, "Creature 1, Sallet: more HP"),
        (
            |s| (one_creature(s, |_| ()), s.creatures[0].automatic[2].set(0x8001)).0,
            Review,
            "Creature 1, Sallet: uses an",
        ),
        (|s| one_creature(s, |c| c.garment_grid.set(61)), Review, "Creature 1, Sallet: wears something"),
        (|s| one_creature(s, |c| c.dressphere.set(0x500F)), Review, "Creature 1, Sallet: wears something"),
        (|s| (team(s), s.blitzball_scout_level = 5).0, Review, "Blitzball: the scout level"),
        (|s| (team(s), s.blitzball_players[94].attributes[0] = 255).0, Review, "Blitzball: "),
        (|s| s.shown_gil.set(1), Review, "The load screen"),
        (|s| s.shown_completion = 77, Review, "The load screen"),
        (|s| teach(s, 6), Review, "Yuna has points for 1 ability of dresspheres the party lacks"),
        (|s| teach(s, 18), Review, "Yuna has points for 1 ability that only the others can learn"),
        (|s| s.learning[31].set(0x3FFF), Risk, "Rikku is learning something"),
        (|s| s.faction = 3, Risk, "Faction is 3"),
        (|s| s.open_air_credits.set(0x8000_0000), Risk, "Open Air Credits is -2147483648"),
        (|s| s.gysahl_greens.set(10_000), Review, "Gysahl Greens is 10000"),
        (|s| s.oaka_debt.set(200_000.0), Review, "O'aka Debt is 200000"),
        (|s| s.oaka_debt.set(f32::NAN), Risk, "O'aka Debt is not a number"),
    ];
    for &(edit, level, text) in cases {
        let mut s = switch();
        edit(&mut s);
        let found = list(&s).unwrap();
        assert!(found.iter().any(|p| p.level == level && p.text.starts_with(text)), "{text}: {found:#?}");
        // A review must not come with a risk that nobody asked about.
        assert!(level == Risk || found.iter().all(|p| p.level == Review), "{text}: {found:#?}");
        fix_all(&mut s);
    }
}

/// Fixing a single value takes back exactly the edit.
#[test]
fn a_fix_changes_nothing_else() {
    let edits: [fn(&mut Save); 5] = [
        |s| s.party[2].previous_dressphere.set(0x5002),
        |s| s.shown_gil.set(1),
        |s| s.party[2].strength += 1,
        |s| s.garment_grids[0] = 0,
        |s| set_bit(&mut s.hover_passes, 0, true),
    ];
    for edit in edits {
        let mut s = switch();
        edit(&mut s);
        let problems = list(&s).unwrap();
        assert_eq!(problems.len(), 1, "{problems:#?}");
        problems[0].fix.apply(&mut s).unwrap();
        assert!(s == switch());
    }
}

/// The nearest number is right for an amount, but not for a choice in the story.
#[test]
fn a_number_goes_back_to_what_makes_sense() {
    for (name, value, right) in [("faction", 9, 0), ("chapter", 9, 5), ("argent_credits", 0x8000_0000, -1_000_000)] {
        let (f, mut s) = (find(name).unwrap(), switch());
        f.write(&mut s, Value::Int(value)).unwrap();
        let fix = list(&s).unwrap().into_iter().find(|p| matches!(p.fix, Fix::Set(of, _) if of.name == name)).unwrap();
        fix.fix.apply(&mut s).unwrap();
        assert_eq!(f.as_game_reads(&s), Ok(right), "{name}");
    }
}

/// Whatever numbers someone types, the warnings can all be fixed away.
#[test]
fn any_field_can_be_fixed() {
    for f in fields::all() {
        let highest = if f.kind == crate::layout::Kind::F32 { Value::Float(f32::MAX) } else { Value::Int(f.max) };
        let mut s = switch();
        f.write(&mut s, highest).unwrap();
        fix_all(&mut s);
    }
}

#[test]
fn any_garbage_can_be_fixed() {
    let mut seed = 1u32;
    let mut random = || {
        seed = seed.wrapping_mul(0x41C6_4E6D).wrapping_add(0x3039);
        seed >> 16
    };
    let ranges = [
        span!(chapter),
        span!(story_progress),
        span!(primer_count),
        span!(grid_spheres),
        span!(primers),
        span!(garment_grids),
        span!(dresspheres),
        span!(items),
        span!(item_counts),
        span!(accessories),
        span!(accessory_counts),
        span!(key_items),
        span!(party),
        span!(ability_points),
        span!(learning),
        0..SAVE_LEN,
    ];
    for _ in 0..3 {
        for r in &ranges {
            let mut s = switch();
            for _ in 0..r.len().min(400) {
                let at = r.start + (random() as usize | (random() as usize) << 16) % r.len();
                s.set(at, &[random() as u8]).unwrap();
            }
            let clean = (0..20).any(|_| {
                let problems = list(&s).unwrap();
                for p in &problems {
                    p.fix.apply(&mut s).unwrap_or_else(|e| panic!("{p:?}: {e}"));
                }
                problems.is_empty()
            });
            assert!(clean, "{r:X?}: {:?}", texts(&s));
        }
    }
}

#[test]
fn the_limits_in_the_layout_make_sense() {
    for f in fields::all() {
        assert!(f.valid.0 <= f.valid.1 && f.usual.0 <= f.usual.1, "{}", f.name);
        assert!(f.usual.1 <= f.valid.1, "{}", f.name);
        // Whoever gets a warning about a number reads why.
        let all = f.valid == (0, i64::from(f.max)) && f.usual == f.valid;
        assert!(all || !f.why.is_empty(), "{}", f.name);
    }
    assert_eq!(find("argent_credits").unwrap().valid, (-1_000_000, 999_999_999));
}

#[test]
fn names_are_listed_shortly() {
    assert_eq!(some(&["a"]), "a");
    assert_eq!(some(&["a", "b"]), "a and b");
    assert_eq!(some(&["a", "b", "c"]), "a, b and c");
    assert_eq!(some(&["a", "b", "c", "d", "e"]), "a, b, c and 2 more");
}
