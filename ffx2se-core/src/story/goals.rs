//! Counts that give something once they are high enough: best scores, points and things to collect.
//!
//! The numbers and prizes come from the game's event scripts, and agree with the guides unless DEVELOPMENT.md says otherwise.

use super::data::*;
use super::Event;
use crate::bestiary::{self, Known};
use crate::fields;
use crate::save::Save;
use crate::tales;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Measure {
    /// A number in the save.
    Field(&'static str),
    /// How many of the lightning towers have a best run of at least this.
    Towers(i64),
    Oversouls,
    /// Fiend tales.
    Tales,
    /// How many places ended with Episode Complete.
    Complete,
    Completion,
}

/// How the save remembers what was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Taken {
    /// It does not, or not for all of them.
    Unknown,
    /// A field counts the prizes, which come one after the other.
    InOrder(&'static str),
    /// One event for all of them.
    AtOnce(Event),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Tier {
    pub need: i64,
    pub reward: &'static str,
    /// The event for this one alone.
    taken: Option<Event>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Goal {
    pub name: &'static str,
    pub place: &'static str,
    /// The last chapter in which it can be raised, or 0 if it always can.
    pub until: u8,
    measure: Measure,
    taken: Taken,
    /// From the lowest to the highest.
    pub tiers: &'static [Tier],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierState {
    Open,
    /// The count is high enough.
    Reached,
    /// The save says that the prize was given.
    Given,
}

/// The places that count for the Mascot dressphere.
pub const PLACES: [Event; 15] = [
    BESAID_COMPLETE,
    KILIKA_COMPLETE,
    LUCA_COMPLETE,
    MIIHEN_COMPLETE,
    MUSHROOM_ROCK_COMPLETE,
    DJOSE_COMPLETE,
    MOONFLOW_COMPLETE,
    GUADOSALAM_COMPLETE,
    THUNDER_PLAINS_COMPLETE,
    MACALANIA_COMPLETE,
    BIKANEL_COMPLETE,
    BEVELLE_COMPLETE,
    CALM_LANDS_COMPLETE,
    GAGAZET_COMPLETE,
    ZANARKAND_COMPLETE,
];

fn read(save: &Save, field: &str) -> Result<i64, String> {
    fields::find(field)?.as_game_reads(save)
}

fn count(all: impl Iterator<Item = Result<bool, String>>) -> Result<i64, String> {
    all.map(|r| r.map(i64::from)).sum()
}

impl Goal {
    pub fn now(&self, save: &Save) -> Result<i64, String> {
        match self.measure {
            Measure::Field(f) => read(save, f),
            Measure::Towers(run) => count((0..10).map(|i| Ok(read(save, &format!("tower_runs_{i}"))? >= run))),
            Measure::Oversouls => Ok(bestiary::count(save, Known::Oversoul)? as i64),
            Measure::Tales => Ok(tales::count(save)? as i64),
            Measure::Complete => count(PLACES.iter().map(|e| e.happened(save))),
            Measure::Completion => Ok(super::percent(save)?.into()),
        }
    }

    /// The highest number that makes a difference.
    pub fn top(&self) -> i64 {
        self.tiers.last().map_or(0, |t| t.need)
    }

    /// The field behind the count, if it is one that can be changed by itself.
    pub fn field(&self) -> Option<&'static str> {
        match self.measure {
            Measure::Field(f) => Some(f),
            _ => None,
        }
    }

    /// Whether it is a minigame or sidequest with other numbers of its own, so that all of them are on the Misc tab.
    pub fn is_minigame(&self) -> bool {
        const FIELDS: [&str; 6] =
            ["gunner_best", "open_air_points", "argent_points", "marriage_points", "successful_digs", "hover_rides"];
        self.field().is_some_and(|f| FIELDS.contains(&f))
    }

    /// What else there is to know about the count.
    pub fn about(&self) -> &'static str {
        match self.field() {
            Some("gunner_best") => "The prizes go by the best score, not by Gunner Points.",
            Some("successful_digs") => "These only count while there are more of them than of failed digs.",
            _ => "",
        }
    }

    /// Whether the prizes of all tiers were given, or the only one that can be taken.
    pub fn finished(&self, save: &Save) -> Result<bool, String> {
        match self.taken {
            Taken::AtOnce(e) => e.happened(save),
            _ => Ok(self.states(save)?.iter().all(|&s| s != TierState::Open)),
        }
    }

    /// One for each tier.
    pub fn states(&self, save: &Save) -> Result<Vec<TierState>, String> {
        let now = self.now(save)?;
        let prizes = match self.taken {
            Taken::InOrder(f) => read(save, f)?,
            // With several tiers the save doesn't say which of the prizes was taken.
            Taken::AtOnce(e) if self.tiers.len() == 1 => e.happened(save)?.into(),
            _ => 0,
        };
        let state = |(i, t): (i64, &Tier)| {
            let given = i < prizes || t.taken.map_or(Ok(false), |e| e.happened(save))?;
            Ok(match given {
                true => TierState::Given,
                false if now >= t.need => TierState::Reached,
                false => TierState::Open,
            })
        };
        (0..).zip(self.tiers).map(state).collect()
    }
}

pub const GOALS: &[Goal] = &[
    Goal {
        name: "Gunner's Gauntlet: Best Score",
        place: "Besaid",
        until: 0,
        measure: Measure::Field("gunner_best"),
        taken: Taken::InOrder("gunner_prizes"),
        tiers: &[
            Tier { need: 500, reward: "Enigma Plate", taken: None },
            Tier { need: 750, reward: "Power Wrist", taken: None },
            Tier { need: 900, reward: "Silver Bracer", taken: None },
            Tier { need: 1000, reward: "Titanium Bangle", taken: None },
            Tier { need: 1150, reward: "Mortal Coil", taken: None },
            Tier { need: 1300, reward: "Beaded Brooch", taken: None },
            Tier { need: 1400, reward: "Diamond Gloves", taken: None },
            Tier { need: 2000, reward: "Faerie Earrings", taken: None },
            Tier { need: 2800, reward: "Adamantite", taken: None },
        ],
    },
    Goal {
        name: "Machina Beaten in the Mission",
        place: "Mi'ihen",
        until: 3,
        measure: Measure::Field("miihen_machina_own"),
        taken: Taken::AtOnce(UNDYING_STORM),
        tiers: &[Tier { need: 7, reward: "Undying Storm garment grid", taken: None }],
    },
    Goal {
        name: "Monkeys Caught",
        place: "Kilika",
        until: 0,
        measure: Measure::Field("kilika_monkeys"),
        taken: Taken::AtOnce(CHAOS_MAELSTROM),
        tiers: &[Tier { need: 13, reward: "Chaos Maelstrom garment grid", taken: None }],
    },
    Goal {
        name: "Hover Rides",
        place: "Mi'ihen",
        until: 0,
        measure: Measure::Field("hover_rides"),
        taken: Taken::Unknown,
        tiers: &[Tier { need: 10, reward: "Calm Lands Discount Pass", taken: None }],
    },
    Goal {
        name: "Open Air Points",
        place: "Calm Lands",
        until: 0,
        measure: Measure::Field("open_air_points"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 60, reward: "Publicity level 2", taken: None },
            Tier { need: 140, reward: "Publicity level 3", taken: None },
            Tier { need: 260, reward: "Publicity level 4", taken: None },
            Tier { need: 400, reward: "Publicity level 5, and Episode Complete", taken: None },
        ],
    },
    Goal {
        name: "Argent Points",
        place: "Calm Lands",
        until: 0,
        measure: Measure::Field("argent_points"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 60, reward: "Publicity level 2", taken: None },
            Tier { need: 140, reward: "Publicity level 3", taken: None },
            Tier { need: 260, reward: "Publicity level 4", taken: None },
            Tier { need: 400, reward: "Publicity level 5, and Episode Complete", taken: None },
        ],
    },
    Goal {
        name: "Matchmaking Points",
        place: "Calm Lands",
        until: 0,
        measure: Measure::Field("marriage_points"),
        taken: Taken::Unknown,
        tiers: &[Tier { need: 30, reward: "Speed Bracer instead of an Elixir", taken: None }],
    },
    Goal {
        name: "Successful Digs",
        place: "Bikanel",
        until: 0,
        measure: Measure::Field("successful_digs"),
        taken: Taken::InOrder("digger_rank"),
        tiers: &[
            Tier { need: 15, reward: "Digger rank 1", taken: None },
            Tier { need: 30, reward: "Digger rank 2", taken: None },
            Tier { need: 60, reward: "Digger rank 3", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 1: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_0"),
        taken: Taken::AtOnce(TOWER_1),
        tiers: &[
            Tier { need: 5, reward: "2x Ether", taken: None },
            Tier { need: 15, reward: "Turbo Ether", taken: None },
            Tier { need: 25, reward: "2x Turbo Ether", taken: None },
            Tier { need: 30, reward: "Elixir", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 2: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_1"),
        taken: Taken::AtOnce(TOWER_2),
        tiers: &[
            Tier { need: 5, reward: "2x Mega-Potion", taken: None },
            Tier { need: 15, reward: "Elixir", taken: None },
            Tier { need: 25, reward: "Elixir", taken: None },
            Tier { need: 30, reward: "Megalixir", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 3: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_2"),
        taken: Taken::AtOnce(TOWER_3),
        tiers: &[
            Tier { need: 5, reward: "Mega Phoenix", taken: None },
            Tier { need: 15, reward: "Elixir", taken: None },
            Tier { need: 25, reward: "Elixir", taken: None },
            Tier { need: 30, reward: "Megalixir", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 4: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_3"),
        taken: Taken::AtOnce(TOWER_4),
        tiers: &[
            Tier { need: 5, reward: "Black Belt", taken: None },
            Tier { need: 15, reward: "Hyper Wrist", taken: None },
            Tier { need: 25, reward: "Power Gloves", taken: None },
            Tier { need: 30, reward: "Champion Belt", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 5: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_4"),
        taken: Taken::AtOnce(TOWER_5),
        tiers: &[
            Tier { need: 5, reward: "Hypno Crown", taken: None },
            Tier { need: 15, reward: "Talisman", taken: None },
            Tier { need: 25, reward: "Pixie Dust", taken: None },
            Tier { need: 30, reward: "Regal Crown", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 6: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_5"),
        taken: Taken::AtOnce(TOWER_6),
        tiers: &[
            Tier { need: 5, reward: "Lightning Gleam", taken: None },
            Tier { need: 15, reward: "NulShock Ring", taken: None },
            Tier { need: 25, reward: "Ochre Ring", taken: None },
            Tier { need: 30, reward: "Electrocutioner", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 7: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_6"),
        taken: Taken::AtOnce(TOWER_7),
        tiers: &[
            Tier { need: 5, reward: "Watery Gleam", taken: None },
            Tier { need: 15, reward: "NulTide Ring", taken: None },
            Tier { need: 25, reward: "Cerulean Ring", taken: None },
            Tier { need: 30, reward: "Short Circuit", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 8: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_7"),
        taken: Taken::AtOnce(TOWER_8),
        tiers: &[
            Tier { need: 5, reward: "Fiery Gleam", taken: None },
            Tier { need: 15, reward: "Nulblaze Ring", taken: None },
            Tier { need: 25, reward: "Crimson Ring", taken: None },
            Tier { need: 30, reward: "Freezerburn", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 9: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_8"),
        taken: Taken::AtOnce(TOWER_9),
        tiers: &[
            Tier { need: 5, reward: "Icy Gleam", taken: None },
            Tier { need: 15, reward: "NulFrost Ring", taken: None },
            Tier { need: 25, reward: "Snow Ring", taken: None },
            Tier { need: 30, reward: "Sublimator", taken: None },
        ],
    },
    Goal {
        name: "Lightning Tower 10: Best Run",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Field("tower_runs_9"),
        taken: Taken::AtOnce(TOWER_10),
        tiers: &[
            Tier { need: 5, reward: "Tetra Gloves", taken: None },
            Tier { need: 15, reward: "Tetra Guard", taken: None },
            Tier { need: 25, reward: "Tetra Bracelet", taken: None },
            Tier { need: 30, reward: "Ribbon", taken: None },
        ],
    },
    Goal {
        name: "Lightning towers with 30 dodged",
        place: "Thunder Plains",
        until: 3,
        measure: Measure::Towers(30),
        taken: Taken::AtOnce(TOWERS_PRIZE),
        tiers: &[Tier { need: 5, reward: "Samurai's Honor garment grid", taken: None }],
    },
    Goal {
        name: "Monsters Defeated in Oversoul",
        place: "Airship",
        until: 0,
        measure: Measure::Oversouls,
        taken: Taken::AtOnce(MONSTERS_PRIZE),
        tiers: &[Tier { need: 131, reward: "The End garment grid", taken: None }],
    },
    Goal {
        name: "Places With Episode Complete",
        place: "Airship",
        until: 0,
        measure: Measure::Complete,
        taken: Taken::Unknown,
        tiers: &[Tier { need: 15, reward: "Mascot dressphere", taken: None }],
    },
    Goal {
        name: "Story Completion in Percent",
        place: "Airship",
        until: 0,
        measure: Measure::Completion,
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 70, reward: "A scene on the airship", taken: Some(AIRSHIP_70) },
            Tier { need: 80, reward: "Another scene", taken: Some(AIRSHIP_80) },
            Tier { need: 95, reward: "A third scene, after the other two", taken: Some(AIRSHIP_95) },
        ],
    },
    Goal {
        name: "Fiend Tales Told",
        place: "Creature Creator",
        until: 0,
        measure: Measure::Tales,
        taken: Taken::Unknown,
        tiers: &[Tier { need: 184, reward: "The last ending of the Creature Creator", taken: None }],
    },
    Goal {
        name: "Standard Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_0"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Psychic dressphere", taken: None },
            Tier { need: 2, reward: "4x X-Potion", taken: None },
            Tier { need: 3, reward: "Intrepid garment grid, and the Standard Hard Cup opens", taken: None },
            Tier { need: 4, reward: "4x X-Potion", taken: None },
            Tier { need: 5, reward: "8x Ether", taken: None },
            Tier { need: 6, reward: "Titanium Bangle", taken: None },
            Tier { need: 7, reward: "Silver Bracer", taken: None },
        ],
    },
    Goal {
        name: "Standard Hard Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_1"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Power Wrist, and the Grand Cup opens", taken: None },
            Tier { need: 2, reward: "Tarot Card", taken: None },
            Tier { need: 3, reward: "Defense Veil", taken: None },
            Tier { need: 4, reward: "Mythril Gloves", taken: None },
            Tier { need: 5, reward: "Mythril Bangle", taken: None },
            Tier { need: 6, reward: "Gold Bracer", taken: None },
            Tier { need: 7, reward: "Hyper Wrist", taken: None },
            Tier { need: 8, reward: "Talisman", taken: None },
        ],
    },
    Goal {
        name: "Grand Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_2"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Festivalist dressphere", taken: None },
            Tier { need: 2, reward: "4x Mega-Potion", taken: None },
            Tier { need: 3, reward: "4x Mega Phoenix, and the Grand Hard Cup opens", taken: None },
            Tier { need: 4, reward: "2x Elixir", taken: None },
            Tier { need: 5, reward: "30x Remedy", taken: None },
        ],
    },
    Goal {
        name: "Grand Hard Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_3"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Abominable garment grid, and the Chocobo Cup opens", taken: None },
            Tier { need: 2, reward: "Crimson Ring", taken: None },
            Tier { need: 3, reward: "Snow Ring", taken: None },
            Tier { need: 4, reward: "Ochre Ring", taken: None },
            Tier { need: 5, reward: "Cerulean Ring", taken: None },
            Tier { need: 6, reward: "Black Ring, and the Youth League Tournament opens", taken: None },
            Tier { need: 7, reward: "Tetra Guard", taken: None },
            Tier { need: 8, reward: "Tetra Gloves", taken: None },
            Tier { need: 9, reward: "Megalixir", taken: None },
        ],
    },
    Goal {
        name: "Chocobo Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_4"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Regal Crown", taken: None },
            Tier { need: 2, reward: "Champion Belt", taken: None },
            Tier { need: 3, reward: "Rabite's Foot", taken: None },
            Tier { need: 4, reward: "Minerva's Plate", taken: None },
        ],
    },
    Goal {
        name: "Cactuar Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_5"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Power Gloves", taken: None },
            Tier { need: 2, reward: "Crystal Gloves", taken: None },
            Tier { need: 3, reward: "Pixie Dust", taken: None },
            Tier { need: 4, reward: "Oath Veil", taken: None },
        ],
    },
    Goal {
        name: "Youth League Tournament: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_6"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Mascot dressphere", taken: None },
            Tier { need: 2, reward: "Tetra Bracelet", taken: None },
            Tier { need: 3, reward: "Defense Bracer", taken: None },
            Tier { need: 4, reward: "Speed Bracer", taken: None },
            Tier { need: 5, reward: "Shmooth Shailing", taken: None },
        ],
    },
    Goal {
        name: "Aeon Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_7"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Kaiser Knuckles", taken: None },
            Tier { need: 2, reward: "Crystal Ball", taken: None },
            Tier { need: 3, reward: "Peerless garment grid", taken: None },
            Tier { need: 4, reward: "Rune Bracer", taken: None },
            Tier { need: 5, reward: "Rune Bracer", taken: None },
        ],
    },
    Goal {
        name: "Demon Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_8"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "AP Egg", taken: None },
            Tier { need: 2, reward: "Gold Hairpin", taken: None },
            Tier { need: 3, reward: "Soul of Thamasa", taken: None },
            Tier { need: 4, reward: "Adamantite", taken: None },
        ],
    },
    Goal {
        name: "Farplane Cup: Wins",
        place: "Fiend Arena",
        until: 0,
        measure: Measure::Field("arena_wins_9"),
        taken: Taken::Unknown,
        tiers: &[
            Tier { need: 1, reward: "Ragnarok", taken: None },
            Tier { need: 2, reward: "Key to Success", taken: None },
            Tier { need: 3, reward: "Force of Nature", taken: None },
            Tier { need: 4, reward: "Iron Duke", taken: None },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::Value;
    use crate::fixtures::switch;

    fn goal(name: &str) -> &'static Goal {
        GOALS.iter().find(|g| g.name == name).unwrap()
    }

    fn set(s: &mut Save, field: &str, n: u32) {
        fields::find(field).unwrap().write(s, Value::Int(n)).unwrap();
    }

    #[test]
    fn every_goal_can_be_read_and_reached() {
        for g in GOALS {
            assert!(g.tiers.windows(2).all(|t| t[0].need < t[1].need), "{}", g.name);
            let mut s = switch();
            assert_eq!(g.states(&s).unwrap().len(), g.tiers.len());
            if let Some(f) = g.field() {
                for t in g.tiers {
                    set(&mut s, f, t.need as u32);
                    assert_eq!(g.now(&s), Ok(t.need));
                }
                assert!(g.states(&s).unwrap().iter().all(|&t| t != TierState::Open), "{}", g.name);
                set(&mut s, f, 0);
                assert!(!g.finished(&s).unwrap(), "{}", g.name);
            }
        }
    }

    #[test]
    fn prizes_in_order_are_given_from_the_first() {
        let g = goal("Gunner's Gauntlet: Best Score");
        let mut s = switch();
        set(&mut s, "gunner_best", 900);
        set(&mut s, "gunner_prizes", 2);
        use TierState::*;
        assert_eq!(g.states(&s).unwrap()[..4], [Given, Given, Reached, Open]);
    }

    #[test]
    fn five_towers_with_a_full_run_count() {
        let g = goal("Lightning towers with 30 dodged");
        let mut s = switch();
        for i in 0..5 {
            assert_eq!(g.now(&s), Ok(i));
            set(&mut s, &format!("tower_runs_{i}"), 30);
        }
        assert_eq!(g.states(&s), Ok(vec![TierState::Reached]));
        TOWERS_PRIZE.set_happened(&mut s, true).unwrap();
        assert_eq!((g.states(&s), g.finished(&s)), (Ok(vec![TierState::Given]), Ok(true)));
    }

    #[test]
    fn the_mascot_needs_every_place() {
        let g = goal("Places With Episode Complete");
        let mut s = switch();
        for e in PLACES {
            assert!(!g.finished(&s).unwrap());
            e.set_happened(&mut s, true).unwrap();
        }
        assert_eq!((g.now(&s), g.finished(&s)), (Ok(15), Ok(true)));
    }
}
