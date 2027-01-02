//! Blitzball: the party's team, its players and what it has won.
//!
//! What each value does is read from the game's scripts. They set everything up when the party first looks at the menu
//! in the stadium, so before that there is nothing to edit.

mod data;

use crate::layout::span;
use crate::save::Save;
use data::{Player, PLAYERS};
use std::cmp::Ordering;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attribute {
    Range,
    Endurance,
    Attack,
    Passing,
    Shooting,
    Blocking,
    Catching,
    Receiving,
}

impl Attribute {
    /// In the order of the save.
    pub const ALL: [Attribute; 8] = [
        Attribute::Range,
        Attribute::Endurance,
        Attribute::Attack,
        Attribute::Passing,
        Attribute::Shooting,
        Attribute::Blocking,
        Attribute::Catching,
        Attribute::Receiving,
    ];
    /// In the order of the game's screens.
    pub const SHOWN: [Attribute; 8] = [
        Attribute::Endurance,
        Attribute::Attack,
        Attribute::Passing,
        Attribute::Shooting,
        Attribute::Blocking,
        Attribute::Catching,
        Attribute::Range,
        Attribute::Receiving,
    ];

    /// What the game's screens call it.
    pub fn label(self) -> &'static str {
        ["RNG", "END", "ATK", "PAS", "SHT", "BLK", "CAT", "REC"][self as usize]
    }

    pub fn tip(self) -> &'static str {
        match self {
            Attribute::Range => "Range of shots and passes",
            Attribute::Endurance => "Endurance: withstands tackles",
            Attribute::Attack => "Attack strength of tackles",
            Attribute::Passing => "Accuracy of passes",
            Attribute::Shooting => "Skill at shooting",
            Attribute::Blocking => "Skill at blocking shots and passes",
            Attribute::Catching => "The goalkeeper's skill at catching shots",
            Attribute::Receiving => "Skill at receiving passes",
        }
    }

    /// The highest number the game's scripts let it be, whoever has it.
    fn top(self) -> u8 {
        match self {
            Attribute::Range | Attribute::Receiving => u8::MAX,
            _ => 99,
        }
    }
}

/// The special shots, by their bit in the save.
pub const SHOTS: [&str; 2] = ["Overhead volley", "Corkscrew shot"];

pub const TEAMS: [&str; 8] = [
    "Luca Goers",
    "Kilika Beasts",
    "Al Bhed Psyches",
    "Ronso Fangs",
    "Guado Glories",
    "Gullwings",
    "Besaid Aurochs",
    "Zanarkand Abes",
];

/// The commands that the prizes add to the training menu, in the order they come.
pub const EXTRA_TRAINING: [&str; 5] = ["Scrimmage", "Hot Springs", "Defender", "Midfielder", "Forward"];

/// The party's team.
const GULLWINGS: usize = 5;
/// The game wants eight players for a match, and a team has room for twelve.
pub const FEWEST: usize = 8;
pub const ROOM: usize = 12;
/// An empty place in a team.
const NOBODY: u8 = 100;

pub const TOP_FATIGUE: u8 = 99;
pub const TOP_CONTRACT: u8 = 99;
const NEW_CONTRACT: u8 = 10;
const BEST_TEAMWORK: u8 = 99;
const NEW_PROGRESS: u8 = 4;
/// The scripts stop counting at 65,000.
pub const TOP_WINS: u16 = 64_999;

/// The team levels that raise the scout level by one.
const SCOUT_STEPS: [u32; 4] = [5, 10, 20, 30];
/// Which players can't be scouted before these steps, and before the two extra opponents are beaten.
const OUT_OF_REACH: [[u8; 2]; 6] = [[56, 62], [63, 69], [70, 76], [77, 83], [84, 91], [41, 48]];

/// The two teams that prizes add to the opponents.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    Aurochs,
    Abes,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Opponent {
    Hidden,
    Open,
    /// The party can also trade players with them.
    Beaten,
}

impl Opponent {
    pub const ALL: [Opponent; 3] = [Opponent::Hidden, Opponent::Open, Opponent::Beaten];

    pub fn label(self) -> &'static str {
        match self {
            Opponent::Hidden => "Not unlocked",
            Opponent::Open => "Unlocked",
            Opponent::Beaten => "Beaten",
        }
    }
}

fn player(id: u8) -> Option<&'static Player> {
    PLAYERS.get(usize::from(id).checked_sub(1)?)
}

fn known(id: u8) -> Result<&'static Player, String> {
    player(id).ok_or_else(|| format!("there is no blitzball player {id}"))
}

pub fn name(id: u8) -> Option<&'static str> {
    player(id).map(|p| p.name)
}

pub fn price(id: u8) -> u8 {
    player(id).map_or(0, |p| p.price)
}

/// Whether the game has set blitzball up in this save.
pub fn is_set_up(save: &Save) -> bool {
    save.blitzball_is_set_up != 0
}

fn check_set_up(save: &Save) -> Result<(), String> {
    is_set_up(save).then_some(()).ok_or_else(|| "the game hasn't set blitzball up yet".into())
}

/// The players of a team, in the order of the game's lists.
pub fn team(save: &Save, team: usize) -> &[u8] {
    let size = usize::from(save.blitzball_team_sizes[team]).min(ROOM);
    &save.blitzball_teams[team][..size]
}

/// The party's own players.
pub fn gullwings(save: &Save) -> &[u8] {
    team(save, GULLWINGS)
}

fn team_of(save: &Save, id: u8) -> Option<usize> {
    (0..TEAMS.len()).find(|&t| team(save, t).contains(&id))
}

/// Everyone who plays for no team.
pub fn free_agents(save: &Save) -> impl Iterator<Item = u8> + '_ {
    (1..NOBODY).filter(|&id| team_of(save, id).is_none())
}

pub fn points(save: &Save) -> u32 {
    save.blitzball_points.get()
}

pub fn most_points(save: &Save) -> u32 {
    save.blitzball_most_points.get()
}

pub fn set_points(save: &mut Save, points: u32) -> Result<(), String> {
    check_set_up(save)?;
    let most = most_points(save);
    save.blitzball_points.set(points.min(most));
    Ok(())
}

pub fn wins(save: &Save) -> u16 {
    save.blitzball_wins.get()
}

pub fn team_level(wins: u16) -> u32 {
    u32::from(wins) / 2 + 1
}

pub fn scout_level(save: &Save) -> u8 {
    save.blitzball_scout_level
}

/// What the game makes of a number of wins: the scout level, and the most command points.
fn made_of(wins: u16) -> (u8, u32) {
    let level = team_level(wins);
    let scout = 1 + SCOUT_STEPS.iter().filter(|&&s| level >= s).count() as u8;
    (scout, (80 + 20 * level).min(99_999))
}

/// Whether the scout level and the command points are what the game makes of the wins.
pub fn wins_agree(save: &Save) -> bool {
    made_of(wins(save)) == (scout_level(save), most_points(save)) && points(save) <= most_points(save)
}

/// Set the wins, with all that the game goes by them. At a higher scout level, better players can be found.
pub fn set_wins(save: &mut Save, wins: u16) -> Result<(), String> {
    check_set_up(save)?;
    let wins = wins.min(TOP_WINS);
    let (scout, most) = made_of(wins);
    save.blitzball_wins.set(wins);
    save.blitzball_scout_level = scout;
    save.blitzball_most_points.set(most);
    let points = points(save).min(most);
    save.blitzball_points.set(points);
    for (i, reach) in OUT_OF_REACH.iter().enumerate().take(SCOUT_STEPS.len()) {
        save.blitzball_out_of_reach[i] = if usize::from(scout) > i + 1 { [0; 2] } else { *reach };
    }
    Ok(())
}

pub fn extra_training(save: &Save) -> usize {
    usize::from(save.blitzball_extra_training).min(EXTRA_TRAINING.len())
}

pub fn set_extra_training(save: &mut Save, count: usize) -> Result<(), String> {
    check_set_up(save)?;
    save.blitzball_extra_training = count.min(EXTRA_TRAINING.len()) as u8;
    Ok(())
}

pub fn opponent(save: &Save, which: Extra) -> Opponent {
    let (open, beaten) = match which {
        Extra::Aurochs => (save.blitzball_aurochs_open, save.blitzball_aurochs_beaten),
        Extra::Abes => (save.blitzball_abes_open, save.blitzball_abes_beaten),
    };
    match (open, beaten) {
        (0, _) => Opponent::Hidden,
        (_, 0) => Opponent::Open,
        _ => Opponent::Beaten,
    }
}

pub fn set_opponent(save: &mut Save, which: Extra, to: Opponent) -> Result<(), String> {
    check_set_up(save)?;
    let (open, beaten) = (u8::from(to != Opponent::Hidden), u8::from(to == Opponent::Beaten));
    let at = match which {
        Extra::Aurochs => {
            (save.blitzball_aurochs_open, save.blitzball_aurochs_beaten) = (open, beaten);
            5
        }
        Extra::Abes => {
            (save.blitzball_abes_open, save.blitzball_abes_beaten) = (open, beaten);
            4
        }
    };
    save.blitzball_out_of_reach[at] = if beaten == 1 { [0; 2] } else { OUT_OF_REACH[at] };
    Ok(())
}

pub fn attribute(save: &Save, id: u8, which: Attribute) -> u8 {
    save.blitzball_players[usize::from(id) % 100].attributes[which as usize]
}

/// Whether intensive training has doubled how high this attribute can get.
pub fn is_raised(save: &Save, id: u8, which: Attribute) -> bool {
    save.blitzball_players[usize::from(id) % 100].raised >> which as u8 & 1 == 1
}

/// The highest that training brings this attribute to.
pub fn most(save: &Save, id: u8, which: Attribute) -> u8 {
    let most = player(id).map_or(0, |p| p.most[which as usize]);
    let factor = if is_raised(save, id, which) { 2 } else { 1 };
    most.saturating_mul(factor).min(which.top())
}

pub fn set_attribute(save: &mut Save, id: u8, which: Attribute, to: u8) -> Result<(), String> {
    check_set_up(save)?;
    known(id)?;
    save.blitzball_players[usize::from(id)].attributes[which as usize] = to.min(most(save, id, which));
    Ok(())
}

pub fn set_raised(save: &mut Save, id: u8, which: Attribute, on: bool) -> Result<(), String> {
    check_set_up(save)?;
    known(id)?;
    let bits = &mut save.blitzball_players[usize::from(id)].raised;
    *bits = if on { *bits | 1 << which as u8 } else { *bits & !(1 << which as u8) };
    let now = attribute(save, id, which);
    set_attribute(save, id, which, now)
}

/// What else can be edited about a player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Condition {
    pub fatigue: u8,
    /// Matches until the player has recovered.
    pub matches_out: u8,
    /// Matches left in the contract.
    pub contract: u8,
    pub shots: [bool; 2],
}

pub fn condition(save: &Save, id: u8) -> Condition {
    let p = &save.blitzball_players[usize::from(id) % 100];
    Condition {
        fatigue: p.fatigue,
        matches_out: p.matches_out,
        contract: p.contract,
        shots: [p.shots & 1 == 1, p.shots >> 1 & 1 == 1],
    }
}

pub fn set_condition(save: &mut Save, id: u8, to: Condition) -> Result<(), String> {
    check_set_up(save)?;
    known(id)?;
    let p = &mut save.blitzball_players[usize::from(id)];
    p.fatigue = to.fatigue.min(TOP_FATIGUE);
    // The longest that the game itself gives, for a fatigue of 99.
    p.matches_out = to.matches_out.min(TOP_FATIGUE / 10 + 1);
    p.contract = to.contract.min(TOP_CONTRACT);
    p.shots = p.shots & !3 | u8::from(to.shots[0]) | u8::from(to.shots[1]) << 1;
    Ok(())
}

/// How well two places of the team play together, 0 to 100.
fn teamwork(save: &Save, a: usize, b: usize) -> u8 {
    save.blitzball_teamwork[a][b]
}

/// Everyone in the team plays perfectly with everyone else.
pub fn perfect_teamwork(save: &mut Save) -> Result<(), String> {
    check_set_up(save)?;
    let size = gullwings(save).len();
    for (a, b) in (0..size).flat_map(|a| (0..size).map(move |b| (a, b))) {
        let now = &mut save.blitzball_teamwork[a][b];
        *now = (*now).max(BEST_TEAMWORK);
    }
    Ok(())
}

fn forget_teamwork(save: &mut Save, place: usize) {
    save.blitzball_teamwork[place] = [0; ROOM];
    for row in &mut save.blitzball_teamwork[..ROOM] {
        row[place] = 0;
    }
}

/// Sign a contract with a player without a team, as scouting does. This takes no command points.
pub fn sign(save: &mut Save, id: u8) -> Result<(), String> {
    check_set_up(save)?;
    let (new, place) = (known(id)?, gullwings(save).len());
    if place == ROOM {
        return Err(format!("the team has room for {ROOM} players"));
    }
    if let Some(t) = team_of(save, id) {
        return Err(format!("{} plays for the {}", new.name, TEAMS[t]));
    }
    save.blitzball_teams[GULLWINGS][place] = id;
    save.blitzball_team_sizes[GULLWINGS] = place as u8 + 1;
    let training = &mut save.blitzball_training[place];
    training.progress = [NEW_PROGRESS; 18];
    training.sweet_spots = [0; 18];
    training.sweet_spots[..8].copy_from_slice(&new.sweet_spots);
    (training.command, training.points) = (0, 0);
    forget_teamwork(save, place);
    let p = &mut save.blitzball_players[usize::from(id)];
    (p.contract, p.matches_out) = (NEW_CONTRACT, 0);
    Ok(())
}

/// The team and the place in it that a player starts in. The Gullwings start with players who have no other team.
fn home(id: u8) -> Option<(usize, usize)> {
    let (team, first) = match id {
        1..=40 => (usize::from(id - 1) / 8, id - (id - 1) % 8),
        41..=48 => (6, 41),
        84..=91 => (7, 84),
        _ => return None,
    };
    Some((team, usize::from(id - first)))
}

/// End the contract with a player. As in the game, a player from another team goes back there, and so does the one who
/// was traded into that place.
pub fn release(save: &mut Save, id: u8) -> Result<(), String> {
    check_set_up(save)?;
    let gone = known(id)?;
    let place = gullwings(save).iter().position(|&p| p == id).ok_or("this player isn't in the team")?;
    let last = gullwings(save).len() - 1;
    if last < FEWEST {
        return Err(format!("the game needs {FEWEST} players for a match"));
    }
    let p = &mut save.blitzball_players[usize::from(id)];
    (p.contract, p.matches_out, p.morale) = (0, 0, gone.morale);
    save.blitzball_teams[GULLWINGS][place..=last].rotate_left(1);
    save.blitzball_teams[GULLWINGS][last] = NOBODY;
    save.blitzball_team_sizes[GULLWINGS] = last as u8;
    save.blitzball_training[place..=last].rotate_left(1);
    save.blitzball_teamwork[place..=last].rotate_left(1);
    for row in &mut save.blitzball_teamwork[..ROOM] {
        row[place..=last].rotate_left(1);
    }
    forget_teamwork(save, last);
    // A partner is a place in the team too.
    for t in &mut save.blitzball_training[..ROOM] {
        (t.command, t.points, t.partner) = (0, 0, 0);
    }
    let mut next = Some(id);
    for _ in 0..PLAYERS.len() {
        let Some((id, (team, place))) = next.and_then(|id| Some((id, home(id)?))) else { break };
        let there = std::mem::replace(&mut save.blitzball_teams[team][place], id);
        save.blitzball_players[usize::from(id)].matches_out = 0;
        next = (there != id).then_some(there);
    }
    Ok(())
}

/// Copy the state of blitzball.
pub fn copy(from: &Save, to: &mut Save) -> Result<(), String> {
    to.set(REGION.start, from.get(REGION.start, REGION.len())?)?;
    // Command points come with time, so a visit in the future would take some away.
    let now = to.play_time_seconds.get() / 10;
    if to.blitzball_visit.get() > now {
        to.blitzball_visit.set(now);
    }
    Ok(())
}

/// Everything about blitzball.
pub(crate) const REGION: Range<usize> = span!(blitzball_points).start..span!(blitzball_goes_on).end;

/// The bytes that `lines` looks at. What the game works out from others only counts if it agrees with them.
pub fn explained(old: &Save, new: &Save) -> Vec<Range<usize>> {
    if is_set_up(old) != is_set_up(new) {
        return vec![REGION];
    }
    let mut out = vec![
        span!(blitzball_points),
        span!(blitzball_wins),
        span!(blitzball_teams),
        span!(blitzball_team_sizes),
        span!(blitzball_extra_training),
        span!(blitzball_aurochs_open),
        span!(blitzball_abes_open),
        span!(blitzball_aurochs_beaten),
        span!(blitzball_abes_beaten),
        span!(blitzball_is_set_up),
    ];
    let work = span!(blitzball_teamwork).start;
    out.push(work..work + ROOM * ROOM);
    let players = span!(blitzball_players);
    for start in players.clone().step_by(players.len() / 100).skip(1) {
        out.extend([start..start + 8, start + 9..start + 10, start + 13..start + 15, start + 16..start + 17]);
    }
    let follows = |s: &Save| {
        let mut right = s.clone();
        let copied = set_wins(&mut right, wins(s)).and_then(|()| {
            set_opponent(&mut right, Extra::Aurochs, opponent(s, Extra::Aurochs))?;
            set_opponent(&mut right, Extra::Abes, opponent(s, Extra::Abes))
        });
        copied.is_ok()
            && right.blitzball_out_of_reach == s.blitzball_out_of_reach
            && (right.blitzball_scout_level, most_points(&right)) == (s.blitzball_scout_level, most_points(s))
    };
    if [old, new].into_iter().all(|s| !is_set_up(s) || follows(s)) {
        out.extend([span!(blitzball_most_points), span!(blitzball_scout_level), span!(blitzball_out_of_reach)]);
    }
    out
}

/// Where the special shots of the players are, in the lowest two bits.
pub fn shot_bytes() -> impl Iterator<Item = usize> {
    let size = span!(blitzball_players).len() / 100;
    (1..100).map(move |id| span!(blitzball_players).start + id * size + 11)
}

/// What differs between two saves, in words.
pub fn lines(old: &Save, new: &Save) -> Vec<(Ordering, String)> {
    let mut out = Vec::new();
    if is_set_up(old) != is_set_up(new) {
        let words = |s| if is_set_up(s) { "set up" } else { "not set up" };
        let text = format!("Blitzball: {} to {}", words(old), words(new));
        return vec![(is_set_up(new).cmp(&is_set_up(old)), text)];
    }
    let mut number = |what: &str, a: u32, b: u32| {
        if a != b {
            out.push((b.cmp(&a), format!("{what}: {a} to {b}")));
        }
    };
    number("Command points", points(old), points(new));
    number("Wins", wins(old).into(), wins(new).into());
    let training = |s: &Save| u32::from(s.blitzball_extra_training);
    number("Extra training commands", training(old), training(new));
    for (which, name) in [(Extra::Aurochs, TEAMS[6]), (Extra::Abes, TEAMS[7])] {
        let (a, b) = (opponent(old, which), opponent(new, which));
        if a != b {
            out.push((Ordering::Equal, format!("{name}: {} to {}", a.label(), b.label())));
        }
    }
    let mut moved = false;
    for p in 1..NOBODY {
        let (a, b) = (team_of(old, p), team_of(new, p));
        let who = name(p).unwrap_or("?");
        if a != b {
            moved = true;
            let team = |t: Option<usize>| t.map_or("no team", |t| TEAMS[t]);
            out.push((Ordering::Equal, format!("{who}: {} to {}", team(a), team(b))));
        }
        let changes = player_changes(old, new, p);
        if !changes.is_empty() {
            out.push((Ordering::Equal, format!("{who}: {}", changes.join(", "))));
        }
    }
    let teams = |s: &Save| (s.blitzball_teams, s.blitzball_team_sizes);
    if !moved && teams(old) != teams(new) {
        out.push((Ordering::Equal, "The same teams in another order".into()));
    }
    let pairs = (0..ROOM).flat_map(|a| (0..=a).map(move |b| (a, b)));
    let differ = |&(a, b): &(usize, usize)| {
        [(a, b), (b, a)].into_iter().any(|(a, b)| teamwork(old, a, b) != teamwork(new, a, b))
    };
    match pairs.filter(differ).count() {
        0 => {}
        1 => out.push((Ordering::Equal, "Teamwork of one pair".into())),
        n => out.push((Ordering::Equal, format!("Teamwork of {n} pairs"))),
    }
    out
}

fn player_changes(old: &Save, new: &Save, id: u8) -> Vec<String> {
    let mut out = Vec::new();
    let mut number = |what: &str, a: u8, b: u8| {
        if a != b {
            out.push(format!("{what} {a} to {b}"));
        }
    };
    for a in Attribute::SHOWN {
        number(a.label(), attribute(old, id, a), attribute(new, id, a));
    }
    let (a, b) = (condition(old, id), condition(new, id));
    number("fatigue", a.fatigue, b.fatigue);
    number("matches out", a.matches_out, b.matches_out);
    number("contract", a.contract, b.contract);
    let with = |on| if on { "with" } else { "without" };
    for a in Attribute::SHOWN {
        let on = is_raised(new, id, a);
        if on != is_raised(old, id, a) {
            out.push(format!("{} intensive training in {}", with(on), a.label()));
        }
    }
    for (i, shot) in SHOTS.iter().enumerate() {
        if a.shots[i] != b.shots[i] {
            out.push(format!("{} the {}", with(b.shots[i]), shot.to_lowercase()));
        }
    }
    out
}

#[cfg(test)]
mod tests;
