use super::*;
use crate::compare::compare;
use crate::copying::What;
use crate::fixtures::{pc, switch};

/// A save as the game's scripts set it up on the first visit.
pub fn started() -> Save {
    let mut s = switch();
    s.blitzball_is_set_up = 1;
    s.blitzball_team_sizes = [8; 8];
    s.blitzball_teams = [[NOBODY; ROOM]; 8];
    for id in 1..NOBODY {
        if let Some((team, place)) = home(id) {
            s.blitzball_teams[team][place] = id;
        }
    }
    s.blitzball_teams[GULLWINGS][..8].copy_from_slice(&[94, 97, 98, 93, 92, 95, 99, 96]);
    for id in 1..NOBODY {
        s.blitzball_players[usize::from(id)].attributes = [1; 8];
    }
    set_wins(&mut s, 0).unwrap();
    s.blitzball_points.set(30);
    set_opponent(&mut s, Extra::Aurochs, Opponent::Hidden).unwrap();
    set_opponent(&mut s, Extra::Abes, Opponent::Hidden).unwrap();
    s
}

#[test]
fn nothing_can_be_edited_before_the_game_has_set_it_up() {
    for mut s in [pc(), switch()] {
        let old = s.clone();
        assert!(!is_set_up(&s));
        assert!(set_points(&mut s, 5).is_err() && set_wins(&mut s, 5).is_err() && sign(&mut s, 50).is_err());
        assert!(set_attribute(&mut s, 92, Attribute::Shooting, 5).is_err() && perfect_teamwork(&mut s).is_err());
        assert!(s == old);
    }
}

#[test]
fn wins_bring_levels_and_command_points() {
    let mut s = started();
    assert_eq!((most_points(&s), scout_level(&s)), (100, 1));
    for (wins, level, scout, most) in [(7, 4, 1, 160), (8, 5, 2, 180), (38, 20, 4, 480), (58, 30, 5, 680)] {
        set_wins(&mut s, wins).unwrap();
        assert_eq!((team_level(wins), scout_level(&s), most_points(&s)), (level, scout, most));
    }
    assert_eq!(s.blitzball_out_of_reach[..4], [[0; 2]; 4]);
    set_points(&mut s, 5000).unwrap();
    assert_eq!(points(&s), 680);
    set_wins(&mut s, 0).unwrap();
    assert_eq!((points(&s), s.blitzball_out_of_reach[0]), (100, [56, 62]));
    set_wins(&mut s, u16::MAX).unwrap();
    assert_eq!((wins(&s), most_points(&s)), (TOP_WINS, 99_999));
}

#[test]
fn attributes_stop_at_the_limit_of_the_player() {
    let mut s = started();
    set_attribute(&mut s, 92, Attribute::Endurance, 200).unwrap();
    assert_eq!(attribute(&s, 92, Attribute::Endurance), 41);
    set_raised(&mut s, 92, Attribute::Endurance, true).unwrap();
    set_attribute(&mut s, 92, Attribute::Endurance, 200).unwrap();
    assert_eq!(attribute(&s, 92, Attribute::Endurance), 82);
    set_raised(&mut s, 92, Attribute::Endurance, false).unwrap();
    assert_eq!(attribute(&s, 92, Attribute::Endurance), 41);
    // 84 and 119 doubled are more than the game's scripts allow.
    for (which, top) in [(Attribute::Passing, 99), (Attribute::Range, 238), (Attribute::Receiving, 255)] {
        set_raised(&mut s, 92, which, true).unwrap();
        assert_eq!(most(&s, 92, which), top);
    }
    assert!(set_attribute(&mut s, 100, Attribute::Range, 1).is_err());
    assert!(set_attribute(&mut s, 0, Attribute::Range, 1).is_err());
}

#[test]
fn players_can_be_signed_and_released() {
    let mut s = started();
    assert_eq!(free_agents(&s).count(), 35);
    assert!(release(&mut s, 92).is_err(), "eight are needed");
    assert!(sign(&mut s, 1).is_err(), "plays for another team");
    for id in 49..53 {
        sign(&mut s, id).unwrap();
        assert_eq!(condition(&s, id).contract, 10);
    }
    assert!(sign(&mut s, 53).is_err(), "no room");
    assert_eq!(s.blitzball_training[8].sweet_spots[..8], PLAYERS[48].sweet_spots);
    perfect_teamwork(&mut s).unwrap();
    // The second player and those after move up, with their training and teamwork.
    s.blitzball_teamwork[2][5] = 7;
    s.blitzball_teamwork[5][2] = 7;
    s.blitzball_training[2].progress[0] = 6;
    release(&mut s, 97).unwrap();
    assert_eq!(gullwings(&s), [94, 98, 93, 92, 95, 99, 96, 49, 50, 51, 52]);
    assert_eq!((teamwork(&s, 1, 4), teamwork(&s, 4, 1), teamwork(&s, 11, 0)), (7, 7, 0));
    assert_eq!((s.blitzball_training[1].progress[0], s.blitzball_teams[GULLWINGS][11]), (6, NOBODY));
    assert!(free_agents(&s).any(|id| id == 97) && release(&mut s, 97).is_err());
}

#[test]
fn a_released_player_goes_home() {
    let mut s = started();
    sign(&mut s, 60).unwrap();
    // Two trades: 50 went to the Goers for 1, who is a Gullwing now, and 9 to the Goers for 2.
    s.blitzball_teams[GULLWINGS][8] = 1;
    s.blitzball_teams[0][0] = 9;
    s.blitzball_teams[1][0] = 50;
    release(&mut s, 1).unwrap();
    assert_eq!((team(&s, 0)[0], team(&s, 1)[0]), (1, 9));
    assert!(free_agents(&s).any(|id| id == 50));
}

#[test]
fn homes_and_names_fit() {
    assert_eq!(
        [1, 8, 9, 40, 41, 48, 84, 91].map(home).map(Option::unwrap),
        [(0, 0), (0, 7), (1, 0), (4, 7), (6, 0), (6, 7), (7, 0), (7, 7)]
    );
    assert_eq!((home(49), home(92), name(92), name(100), name(0)), (None, None, Some("Yuna"), None, None));
    assert_eq!((name(24), name(42), name(97)), (Some("Nimrook"), Some("Wakka"), Some("Brother")));
}

#[test]
fn every_edit_is_named_and_can_be_copied() {
    let old = started();
    let mut new = old.clone();
    set_points(&mut new, 90).unwrap();
    set_wins(&mut new, 10).unwrap();
    set_extra_training(&mut new, 9).unwrap();
    set_opponent(&mut new, Extra::Aurochs, Opponent::Beaten).unwrap();
    set_opponent(&mut new, Extra::Abes, Opponent::Open).unwrap();
    set_raised(&mut new, 92, Attribute::Shooting, true).unwrap();
    set_attribute(&mut new, 92, Attribute::Shooting, 60).unwrap();
    set_condition(&mut new, 93, Condition { fatigue: 5, matches_out: 3, contract: 20, shots: [true, false] }).unwrap();
    perfect_teamwork(&mut new).unwrap();
    let words: Vec<_> = lines(&old, &new).into_iter().map(|l| l.1).collect();
    assert_eq!(
        words,
        [
            "Command points: 30 to 90",
            "Wins: 0 to 10",
            "Extra training commands: 0 to 5",
            "Besaid Aurochs: Not unlocked to Beaten",
            "Zanarkand Abes: Not unlocked to Unlocked",
            "Yuna: SHT 1 to 60, with intensive training in SHT",
            "Rikku: fatigue 0 to 5, matches out 0 to 3, contract 0 to 20, with the overhead volley",
            "Teamwork of 36 pairs",
        ]
    );
    let c = compare(&old, &new).unwrap();
    assert!(c.unmapped.is_empty(), "{}", c.text());
    assert_eq!(crate::changes::between(&old, &new), ["8 changes in blitzball"]);
    let mut copied = old.clone();
    What::Blitzball.copy(&new, &mut copied).unwrap();
    assert!(copied == new);
}

#[test]
fn a_copy_never_takes_command_points_away() {
    let (mut from, mut to) = (started(), pc());
    from.blitzball_visit.set(u32::MAX);
    copy(&from, &mut to).unwrap();
    assert_eq!(to.blitzball_visit.get(), to.play_time_seconds.get() / 10);
    let c = compare(&from, &to).unwrap();
    assert!(!c.known.iter().any(|g| g.title == "Blitzball"));
}
