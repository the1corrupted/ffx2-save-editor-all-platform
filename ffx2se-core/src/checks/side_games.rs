//! Checks of what has no part in the story: creatures, blitzball, Sphere Break coins, trap pods, the chocobo ranch and the
//! Experiment. How the game takes these is not known, so none of them is a risk.

use super::{count, problem, some, Fix, Level, Place, Problem};
use crate::blitzball::{self, Attribute};
use crate::chocobos;
use crate::coins;
use crate::creatures;
use crate::experiment::{self, Side};
use crate::pods;
use crate::save::Save;

pub fn check(save: &Save, out: &mut Vec<Problem>) {
    (0..creatures::SLOTS).for_each(|slot| creature(save, slot, out));
    blitzball_team(save, out);
    let mut review = |place, text: String, tip: &str, fix, does: &str| {
        out.push(problem(Level::Review, place, text, tip, fix, does));
    };
    let coins = wrong_coins(save).count();
    if coins > 0 {
        let text = format!("{} of Sphere Break can't be as the save has them", count(coins, "coin"));
        let tip = "The party can have 99 of each, and each that it has comes with a number, a price and a mark that it is known.";
        review(Place::Coins, text, tip, Fix::Coins, "Keep the coins, 99 at most, and give them what they lack");
    }
    if !pods_are_sound(save) {
        let tip = "The save counts the trap pods, has them without gaps, and knows four sizes.";
        let text = "The trap pods don't go together with their number".into();
        review(Place::Pods, text, tip, Fix::Pods, "Keep the pods of known sizes and count them");
    }
    let chocobos = wrong_chocobos(save).count();
    if chocobos > 0 {
        let text = format!("The ranch has {} without a nature, or above the best level", count(chocobos, "chocobo"));
        let tip = "Each chocobo comes with one of three natures and with the highest level that it can reach.";
        review(Place::Minigames, text, tip, Fix::Ranch, "Make it Normal, and raise the best level");
    }
    let ahead: Vec<_> = ahead(save).map(Side::label).collect();
    if !ahead.is_empty() {
        let text = format!("The Experiment's level in {} is above its assemblies", some(&ahead));
        let tip = "The game works the levels out from the assemblies when the party comes near the machina, so a higher one is \
                   lost then.";
        review(Place::Minigames, text, tip, Fix::Experiment, "Lower the level to what the assemblies give");
    }
}

fn creature(save: &Save, slot: usize, out: &mut Vec<Problem>) {
    let Some(kind) = creatures::species(save, slot) else { return };
    let who = format!("Creature {}, {}", slot + 1, kind.name);
    let mut review = |text: String, tip: &str, fix, does: &str| {
        out.push(problem(Level::Review, Place::Creature(slot), text, tip, fix, does));
    };
    if !creatures::level_agrees(save, slot) {
        let tip = "Experience and level go together, from 1 to 99.";
        review(
            format!("{who}: the experience doesn't belong to the level"),
            tip,
            Fix::CreatureLevel(slot),
            "Keep the level and correct the experience",
        );
    } else if creatures::grid_is_known(save, slot) && !creatures::agrees(save, slot) {
        let tip = "They come from its kind, level, equipment and what was added for good. Some of the developers' saves have other \
                   numbers too.";
        review(
            format!("{who}: the stats aren't what the game works out"),
            tip,
            Fix::CreatureStats(slot),
            "Store the game's own numbers",
        );
    }
    let ([hp, mp], most) = (creatures::condition(save, slot), creatures::stats(save, slot));
    if hp > most[0] || mp > most[1] {
        let tip = "No save looked at has this.";
        review(
            format!("{who}: more HP or MP than the maximum"),
            tip,
            Fix::CreatureHeal(slot),
            "Set both to the maximum",
        );
    }
    let odd = creatures::odd_gear(save, slot);
    if odd != creatures::gear(save, slot) {
        let tip = "The dresspheres of creatures are those that the girls can wear outside of battle, and a creature wears what the \
                   party has. Whether the game minds something else is not known.";
        let text = format!("{who}: wears something that the game isn't known to allow");
        review(text, tip, Fix::CreatureGear(slot), "Take off that dressphere, or go back to First Steps");
    }
    let unknown = creatures::unknown_choices(save, slot).count();
    if unknown > 0 {
        let tip = "A creature can only use what it has learned.";
        let text = format!("{who}: uses {} it doesn't know", if unknown == 1 { "an ability" } else { "abilities" });
        review(text, tip, Fix::CreatureChoices(slot), "Empty those places");
    }
}

fn blitzball_team(save: &Save, out: &mut Vec<Problem>) {
    if !blitzball::is_set_up(save) {
        return;
    }
    let mut review = |text: String, tip: &str, fix, does: &str| {
        out.push(problem(Level::Review, Place::Blitzball, text, tip, fix, does));
    };
    if !blitzball::wins_agree(save) {
        let tip = "The game goes by the wins for the scout level and for the most command points.";
        let text = "Blitzball: the scout level or the command points don't go with the wins".into();
        review(text, tip, Fix::BlitzballWins, "Keep the wins and correct the others");
    }
    let over: Vec<_> = above_limit(save).filter_map(|(id, _)| blitzball::name(id)).collect();
    if !over.is_empty() {
        let mut names = over;
        names.dedup();
        let text = format!("Blitzball: {} above what training can reach", some(&names));
        let tip = "Each player has a limit for each attribute, and intensive training doubles it.";
        review(text, tip, Fix::BlitzballLimits, "Lower the attributes to the limits");
    }
}

pub fn above_limit(save: &Save) -> impl Iterator<Item = (u8, Attribute)> + '_ {
    let all = blitzball::gullwings(save).iter().flat_map(|&id| Attribute::ALL.map(|a| (id, a)));
    all.filter(|&(id, a)| blitzball::attribute(save, id, a) > blitzball::most(save, id, a))
}

pub fn wrong_coins(save: &Save) -> impl Iterator<Item = usize> + '_ {
    (0..coins::COUNT).filter(|&i| !coins::is_sound(save, i))
}

fn pods_are_sound(save: &Save) -> bool {
    let list = pods::list(save);
    let known = list.iter().all(|p| pods::SIZES.iter().any(|s| s.0 == *p));
    known && usize::from(save.trap_pod_count) == list.len() && save.trap_pods[..list.len()] == list[..]
}

pub fn wrong_chocobos(save: &Save) -> impl Iterator<Item = usize> + '_ {
    let wrong = |c: &chocobos::Chocobo| c.nature.is_none() || c.level == 0 || c.level > c.max_level;
    chocobos::list(save).into_iter().enumerate().filter(move |(_, c)| wrong(c)).map(|(i, _)| i)
}

pub fn ahead(save: &Save) -> impl Iterator<Item = Side> + '_ {
    Side::ALL.into_iter().filter(|&s| experiment::level(save, s) > experiment::earned(save, s))
}
