//! Choices that decide something later. A chain has the steps that lead to a result, and the chapter each step has to be
//! done by. The steps and results are the events and fields of the save, so this file has no addresses.
//!
//! `Part::Story` is for how the story of a place or the whole game ends. `Part::Side` is for optional content that can be
//! missed, such as a dressphere, and never says that it changes the story.
//!
//! The rules come from the game's event scripts. In all saves looked at, a recorded result agrees with its steps.
//! Whether a changed save plays on as it should is untested.

use super::data::*;
use super::Event;
use crate::experiment;
use crate::fields;
use crate::inventory;
use crate::layout::span;
use crate::save::Save;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Story,
    Side,
}

/// What a step needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Event(Event),
    /// A field with at least this number.
    Count(&'static str, i64),
    /// One of these fields with at least this number.
    Either(&'static [&'static str], i64),
    /// Owning this dressphere.
    Dressphere(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The last chapter in which it can be done.
    pub until: u8,
    pub place: &'static str,
    /// What to do. This is a spoiler, unlike the place and the chapter.
    pub text: &'static str,
    pub need: Need,
    /// Fields that go with it, and what they are once it is done.
    with: &'static [(&'static str, i64)],
}

/// Where the save records how it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    pub good: Event,
    /// None if there is only one way to end.
    pub lesser: Option<Event>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Chain {
    pub part: Part,
    /// No spoiler.
    pub name: &'static str,
    /// What is lost without the steps. A spoiler.
    pub lost: &'static str,
    order: Order,
    pub steps: &'static [Step],
    pub record: Option<Record>,
}

/// How the steps of a chain go together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// All are needed, one after the other.
    Fixed,
    /// All are needed, in any order.
    Any,
    /// Each is for itself.
    Apart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Done,
    Open,
    /// Not done, and its chapter is over.
    Missed,
    /// The ending has cleared this part of the save.
    Cleared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// It has ended, and this well.
    Good,
    Lesser,
    /// It will end like this.
    WillBeGood,
    WillBeLesser,
    Open,
    Cleared,
}

const fn event(until: u8, place: &'static str, text: &'static str, event: Event) -> Step {
    Step { until, place, text, need: Need::Event(event), with: &[] }
}

const fn count(until: u8, place: &'static str, text: &'static str, field: &'static str, n: i64) -> Step {
    Step { until, place, text, need: Need::Count(field, n), with: &[] }
}

const fn ends(good: Event, lesser: Event) -> Option<Record> {
    Some(Record { good, lesser: Some(lesser) })
}

const GARIK: Step = event(3, "Gagazet", "Beat Garik", GARIK_BEATEN);
const CONCLUDED: &str =
    "It ends with Episode Concluded instead of Episode Complete, and the Mascot dressphere needs all complete";

pub const CHAINS: &[Chain] = &[
    Chain {
        part: Part::Story,
        name: "Besaid",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[event(4, "Besaid", "Watch the CommSphere to its last scene and zoom in on Beclem", BECLEM_WATCHED)],
        record: ends(BESAID_COMPLETE, BESAID_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Kilika",
        lost: CONCLUDED,
        order: Order::Fixed,
        steps: &[
            event(4, "Kilika", "Watch Dona on the CommSphere in the port", KILIKA_PORT_WATCHED),
            event(4, "Kilika", "Then watch the CommSphere in the temple", KILIKA_TEMPLE_WATCHED),
        ],
        record: ends(KILIKA_COMPLETE, KILIKA_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Moonflow",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[
            event(1, "Moonflow", "Save all of Tobli's cargo", CARGO_SAVED),
            Step {
                with: &[("tickets_sold", 10)],
                ..event(2, "Moonflow", "Sell all ten of Tobli's tickets", TICKETS_SOLD)
            },
            count(2, "Macalania", "Find the musicians for Tobli", "musicians_found", 1),
        ],
        record: ends(MOONFLOW_COMPLETE, MOONFLOW_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Guadosalam",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[GARIK],
        record: ends(GUADOSALAM_COMPLETE, GUADOSALAM_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Macalania",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[GARIK],
        record: ends(MACALANIA_COMPLETE, MACALANIA_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Bevelle",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[count(4, "Zanarkand", "Turn the CommSphere to the left and zoom in on Isaaru", "isaaru_watched", 1)],
        record: ends(BEVELLE_COMPLETE, BEVELLE_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Mt. Gagazet",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[GARIK, event(3, "Thunder Plains", "Talk to Lian and Ayde, and send them on to Gagazet", RONSO_YOUTHS)],
        record: ends(GAGAZET_COMPLETE, GAGAZET_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "Zanarkand",
        lost: CONCLUDED,
        order: Order::Any,
        steps: &[Step {
            with: &[("monkey_steps", 36), ("monkeys_rewarded", 1)],
            ..count(3, "Zanarkand", "Match all the monkeys (Operation: Monkey!)", "monkeys_matched", 1)
        }],
        record: ends(ZANARKAND_COMPLETE, ZANARKAND_CONCLUDED),
    },
    Chain {
        part: Part::Story,
        name: "The Ending",
        lost: "The Fayth's question at the end, and with it the good and the perfect ending",
        order: Order::Any,
        steps: &[
            event(3, "Guadosalam", "Hear all of Maechen's tale", MAECHEN_TALE),
            event(3, "Farplane", "Press the button until four whistles are heard", WHISTLES),
        ],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Chocobo Ranch",
        lost: "The ranch, and with it the chocobos and the Ruin Depths",
        order: Order::Any,
        steps: &[event(2, "Mushroom Rock", "Let Clasko come along on the airship", CLASKO_INVITED)],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "O'aka's Shop",
        lost: "O'aka's shop on the airship, and his low prices once his debt is paid",
        order: Order::Any,
        steps: &[event(1, "Macalania", "Let O'aka hide on the airship", OAKA_ABOARD)],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Trainer Dressphere",
        lost: "The Trainer dressphere, which Kimahri gives in Chapter 3",
        order: Order::Any,
        steps: &[count(
            2,
            "Gagazet",
            "Give Kimahri good advice (each good answer counts 4)",
            "kimahri_self_esteem_ch2",
            5,
        )],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Berserker Dressphere",
        lost: "The Berserker dressphere",
        order: Order::Any,
        steps: &[event(3, "Macalania", "Win six battles in a row at the lake", BERSERKER_WON)],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Kilika's Cameraman",
        lost: "The Invincible accessory in Chapter 5",
        order: Order::Any,
        steps: &[
            event(1, "Kilika", "Look at the headquarters through his camera", CAMERA_1),
            event(3, "Kilika", "Look through his camera again", CAMERA_3),
        ],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Rest in the Cabin",
        lost: "A scene on the airship in Chapter 5",
        order: Order::Any,
        steps: &[
            event(1, "Airship", "Rest in Chapter 1", CABIN_1),
            event(2, "Airship", "Rest in Chapter 2", CABIN_2),
            event(3, "Airship", "Rest in Chapter 3", CABIN_3),
            event(4, "Airship", "Rest in Chapter 4", CABIN_4),
            event(5, "Airship", "Rest in Chapter 5", CABIN_5),
        ],
        record: Some(Record { good: CABIN_SCENE, lesser: None }),
    },
    Chain {
        part: Part::Side,
        name: "Djose: The Experiment",
        lost: "Episode Complete in Djose. Winning once before all parts are at the top also gives a scene",
        order: Order::Any,
        steps: &[
            event(5, "Djose Temple", "Fight it once at a low level", EXPERIMENT_FOUGHT),
            count(5, "Bikanel", "Dig up parts until its attack is at the top", "experiment_attack", 4),
            count(5, "Bikanel", "The same for its defense", "experiment_defense", 4),
            count(5, "Bikanel", "The same for its special", "experiment_special", 4),
            event(5, "Djose Temple", "Beat it at full strength", EXPERIMENT_BEATEN),
        ],
        record: Some(Record { good: DJOSE_COMPLETE, lesser: None }),
    },
    Chain {
        part: Part::Side,
        name: "Calm Lands: Publicity",
        lost: "Episode Complete in the Calm Lands",
        order: Order::Any,
        steps: &[Step {
            until: 5,
            place: "Everywhere",
            text: "Get 400 publicity points for one of the two companies",
            need: Need::Either(&["open_air_points", "argent_points"], 400),
            with: &[],
        }],
        record: Some(Record { good: CALM_LANDS_COMPLETE, lesser: None }),
    },
    Chain {
        part: Part::Side,
        name: "Maechen in Zanarkand",
        lost: "His last scene in Chapter 5, or the part of it that looks back at the first handshake",
        order: Order::Fixed,
        steps: &[
            event(5, "Mushroom Rock", "Shake his hand on the road, after his tale there", MAECHEN_ROAD),
            event(3, "Guadosalam", "Shake Maechen's hand after his tale", MAECHEN_HAND),
            count(5, "Zanarkand", "Talk to him before leaving", "maechen_seen_in_zanarkand", 1),
        ],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Paine's Special Dressphere",
        lost: "The Full Throttle dressphere",
        order: Order::Any,
        steps: &[Step {
            until: 2,
            place: "Macalania",
            text: "Talk to Tromell in the woods four times",
            need: Need::Dressphere(21),
            with: &[],
        }],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Ruin Depths",
        lost: "The dungeon under the Chocobo Ranch, and in it the Higher Power garment grid",
        order: Order::Any,
        steps: &[
            count(5, "Calm Lands", "Have four chocobos on the ranch", "ranch_chocobos", 4),
            count(5, "Calm Lands", "Successful trips of a level 1 chocobo", "chocobo_success_0", 3),
            count(5, "Calm Lands", "Of a level 2 chocobo", "chocobo_success_1", 3),
            count(5, "Calm Lands", "Of a level 3 chocobo", "chocobo_success_2", 3),
            count(5, "Calm Lands", "Of a level 4 chocobo", "chocobo_success_3", 3),
            count(5, "Calm Lands", "Of a level 5 chocobo", "chocobo_success_4", 3),
        ],
        record: Some(Record { good: RUIN_DEPTHS, lesser: None }),
    },
    Chain {
        part: Part::Side,
        name: "Den of Woe",
        lost: "The Den of Woe, which opens with all ten Crimson Spheres, and in it the Supreme Light garment grid",
        order: Order::Any,
        steps: &[
            event(1, "Mushroom Rock", "Crimson Sphere 9, in the ravine", CRIMSON_9),
            event(2, "Mushroom Rock", "Crimson Sphere 7", CRIMSON_7),
            event(2, "Chateau Leblanc", "Crimson Sphere 10", CRIMSON_10),
            event(3, "Bevelle", "Crimson Sphere 1", CRIMSON_1),
            event(3, "Farplane", "Crimson Spheres 2 and 3", CRIMSON_2_3),
            event(4, "Airship", "Crimson Sphere 5, from Leblanc in the engine room", CRIMSON_5),
            event(5, "Chateau Leblanc", "Crimson Sphere 4, in the hidden passage", CRIMSON_4),
            event(5, "Via Infinito", "Crimson Sphere 6", CRIMSON_6),
            event(5, "Via Infinito", "Crimson Sphere 8, on floor 20", CRIMSON_8),
        ],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Via Infinito",
        lost: "The lift to each twentieth floor, and Trema's prize at the bottom",
        order: Order::Fixed,
        steps: &[
            event(5, "Via Infinito", "Beat the guardian of Cloister 20", INFINITO_20),
            event(5, "Via Infinito", "Beat the guardian of Cloister 40", INFINITO_40),
            event(5, "Via Infinito", "Beat the guardian of Cloister 60", INFINITO_60),
            event(5, "Via Infinito", "Beat the guardian of Cloister 80", INFINITO_80),
            event(5, "Via Infinito", "Beat the last guardian", INFINITO_100),
        ],
        record: None,
    },
    Chain {
        part: Part::Side,
        name: "Garment Grids That Can Be Missed",
        lost: "Each of these garment grids by itself",
        order: Order::Apart,
        steps: &[
            event(1, "Mushroom Rock", "Restless Sleep, a chest in the Youth League headquarters", RESTLESS_SLEEP),
            event(2, "Luca", "Thunder Spawn, a chest at the end of Dock 5", THUNDER_SPAWN),
            event(2, "Luca", "Covetous, for Shelinda's interview", COVETOUS),
            event(2, "Macalania", "Bitter Farewell, from the Hypello after the mission", BITTER_FAREWELL),
            event(3, "Mi'ihen", "Undying Storm, for 7 of the 13 machina", UNDYING_STORM),
            event(3, "Bevelle", "Blood of the Beast, from Pacce, only for New Yevon", BLOOD_OF_THE_BEAST),
        ],
        record: None,
    },
];

/// The part of the save that the ending clears. The story progress starts it.
const CLEARED: std::ops::Range<usize> = span!(story_progress).start..span!(chapter).start;

fn after_the_ending(save: &Save) -> bool {
    save.chapter == 5 && save.story_progress.get() == 0
}

fn read(save: &Save, field: &str) -> Result<i64, String> {
    fields::find(field)?.as_game_reads(save)
}

impl Need {
    fn met(self, save: &Save) -> Result<bool, String> {
        match self {
            Need::Event(e) => e.happened(save),
            Need::Dressphere(d) => Ok(inventory::dressphere(save, d)? > 0),
            Need::Count(..) | Need::Either(..) => Ok(self.progress(save)?.is_some_and(|(now, need)| now >= need)),
        }
    }

    /// How far a count is, and how far it has to get.
    fn progress(self, save: &Save) -> Result<Option<(i64, i64)>, String> {
        Ok(match self {
            Need::Event(_) | Need::Dressphere(_) => None,
            Need::Count(field, need) => Some((read(save, field)?, need)),
            Need::Either(fields, need) => {
                let mut highest = i64::MIN;
                for f in fields {
                    highest = highest.max(read(save, f)?);
                }
                Some((highest, need))
            }
        })
    }

    fn offsets(self) -> Result<Vec<usize>, String> {
        match self {
            Need::Event(e) => Ok(vec![e.offset]),
            Need::Dressphere(_) => Ok(vec![]),
            Need::Count(field, _) => Ok(vec![fields::find(field)?.offset]),
            Need::Either(list, _) => list.iter().map(|f| Ok(fields::find(f)?.offset)).collect(),
        }
    }

    fn set(self, save: &mut Save, on: bool) -> Result<(), String> {
        match self {
            Need::Event(e) => e.set_happened(save, on),
            Need::Dressphere(d) if self.met(save)? == on => {
                inventory::set_dressphere(save, d, inventory::dressphere(save, d)?)
            }
            Need::Dressphere(d) => inventory::set_dressphere(save, d, on.into()),
            Need::Count(field, need) => set_count(save, field, need, on),
            Need::Either(list, need) if on => match list.first() {
                Some(field) if !self.met(save)? => set_count(save, field, need, true),
                _ => Ok(()),
            },
            Need::Either(list, need) => list.iter().try_for_each(|f| set_count(save, f, need, false)),
        }
    }
}

/// Raise a count to what is needed, or lower it to one less. A count that is right already stays.
fn set_count(save: &mut Save, field: &str, need: i64, on: bool) -> Result<(), String> {
    let f = fields::find(field)?;
    let now = f.as_game_reads(save)?;
    if (now >= need) == on {
        return Ok(());
    }
    let to = if on { need } else { need - 1 };
    // The game works these out again from the machina parts.
    if let Some(side) = experiment::Side::of(field) {
        return experiment::set_level(save, side, u32::try_from(to).unwrap_or(0));
    }
    f.write_as_game_reads(save, to)
}

impl Step {
    pub fn state(&self, save: &Save) -> Result<StepState, String> {
        if after_the_ending(save) && self.need.offsets()?.iter().any(|o| CLEARED.contains(o)) {
            return Ok(StepState::Cleared);
        }
        Ok(match self.need.met(save)? {
            true => StepState::Done,
            false if save.chapter > self.until => StepState::Missed,
            false => StepState::Open,
        })
    }

    /// "9 of 10", for a step that is a matter of counting.
    pub fn progress(&self, save: &Save) -> Result<Option<(i64, i64)>, String> {
        let progress = match (self.need.progress(save)?, self.with.first()) {
            (Some(p), _) if p.1 > 1 => Some(p),
            (_, Some(&(field, need))) => Some((read(save, field)?, need)),
            (p, None) => p,
        };
        Ok(progress.filter(|p| p.1 > 1))
    }

    fn set(&self, save: &mut Save, on: bool) -> Result<(), String> {
        self.need.set(save, on)?;
        self.with.iter().try_for_each(|&(field, need)| set_count(save, field, need, on))
    }
}

impl Chain {
    fn all_done(&self, save: &Save) -> Result<bool, String> {
        for s in self.steps {
            if !s.need.met(save)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn outcome(&self, save: &Save) -> Result<Outcome, String> {
        if let Some(r) = self.record {
            if after_the_ending(save) && CLEARED.contains(&r.good.offset) {
                return Ok(Outcome::Cleared);
            }
            if r.good.happened(save)? {
                return Ok(Outcome::Good);
            }
            if let Some(true) = r.lesser.map(|e| e.happened(save)).transpose()? {
                return Ok(Outcome::Lesser);
            }
        }
        let mut worst = Outcome::WillBeGood;
        for s in self.steps {
            match s.state(save)? {
                StepState::Done => {}
                StepState::Missed if self.order != Order::Apart => return Ok(Outcome::WillBeLesser),
                StepState::Missed if worst == Outcome::WillBeGood => worst = Outcome::WillBeLesser,
                StepState::Missed => {}
                StepState::Open => worst = Outcome::Open,
                StepState::Cleared => return Ok(Outcome::Cleared),
            }
        }
        Ok(worst)
    }

    /// Whether missing one step leaves the others worth doing.
    pub fn steps_are_apart(&self) -> bool {
        self.order == Order::Apart
    }

    /// Whether the recorded result is the other one than the steps give.
    pub fn contradicts(&self, save: &Save) -> Result<bool, String> {
        let Some(Record { good, lesser: Some(lesser) }) = self.record else { return Ok(false) };
        let recorded = (good.happened(save)?, lesser.happened(save)?);
        let done = self.all_done(save)?;
        Ok(recorded != (false, false) && recorded != (done, !done))
    }

    /// Record the result that the steps give, if one is recorded.
    pub(crate) fn follow_steps(&self, save: &mut Save) -> Result<(), String> {
        if self.contradicts(save)? {
            if let Some(r) = self.record {
                r.set(save, self.all_done(save)?)?;
            }
        }
        Ok(())
    }

    /// The other chains that hang on the same step.
    pub fn also(&self, step: usize) -> impl Iterator<Item = &'static Chain> + '_ {
        let need = self.steps.get(step).map(|s| s.need);
        CHAINS.iter().filter(move |c| *c != self && c.steps.iter().any(|s| Some(s.need) == need))
    }

    /// Mark a step as done or not. In every chain with the same step, a result that is recorded already follows.
    pub fn set_step(&self, save: &mut Save, step: usize, on: bool) -> Result<(), String> {
        let mut new = save.clone();
        let changed: Vec<Need> = match (self.order == Order::Fixed, on) {
            (true, true) => self.steps.iter().take(step + 1),
            (true, false) => self.steps[step.min(self.steps.len())..].iter().take(usize::MAX),
            (false, _) => self.steps[step.min(self.steps.len())..].iter().take(1),
        }
        .map(|s| s.set(&mut new, on).map(|()| s.need))
        .collect::<Result<_, _>>()?;
        for c in CHAINS.iter().filter(|c| c.steps.iter().any(|s| changed.contains(&s.need))) {
            c.follow_steps(&mut new)?;
        }
        *save = new;
        Ok(())
    }
}

impl Record {
    fn set(self, save: &mut Save, good: bool) -> Result<(), String> {
        self.good.set_happened(save, good)?;
        self.lesser.map_or(Ok(()), |e| e.set_happened(save, !good))
    }
}

/// Change an event, and with it the results that hang on it.
pub fn set_event(save: &mut Save, event: &Event, on: bool) -> Result<(), String> {
    for c in CHAINS {
        if let Some(i) = c.steps.iter().position(|s| s.need == Need::Event(*event)) {
            return c.set_step(save, i, on);
        }
    }
    // The two results of a place exclude each other.
    let mut results = CHAINS.iter().filter_map(|c| c.record).chain([MIIHEN]);
    match results.find(|r| r.lesser.is_some() && (r.good == *event || r.lesser == Some(*event))) {
        Some(r) if on => r.set(save, r.good == *event),
        _ => event.set_happened(save, on),
    }
}

/// What an event is about, without telling the story if it decides how a place ends.
pub fn without_spoilers(event: &Event) -> String {
    let mystery = [CASE_CLOSED, CULPRIT_NAMED, MIIHEN.good];
    let named = CULPRITS.iter().filter_map(|c| c.named);
    if mystery.into_iter().chain(MIIHEN.lesser).chain(named).any(|e| e == *event) {
        return "Mi'ihen Highroad: how the mystery ends".into();
    }
    for c in CHAINS.iter().filter(|c| c.part == Part::Story) {
        if c.steps.iter().any(|s| s.need == Need::Event(*event)) {
            return format!("A step that decides how the story ends ({}, Chapter {})", event.place, event.chapter);
        }
        if c.record.is_some_and(|r| r.good == *event) {
            return format!("{}: ended with the better result", c.name);
        }
        if c.record.is_some_and(|r| r.lesser == Some(*event)) {
            return format!("{}: ended with the lesser result", c.name);
        }
    }
    event.text.into()
}

/// Someone who can be named in the mystery on the Mi'ihen Highroad.
#[derive(Debug)]
pub struct Culprit {
    pub name: &'static str,
    pub good: bool,
    /// The clues it takes to name them in the game.
    clues: &'static [Need],
    /// On from the naming until the talk about it. Rin's case is over at once.
    named: Option<Event>,
}

/// In the order of the game's own numbers for them. Rin has none.
pub const CULPRITS: &[Culprit] = &[
    Culprit {
        name: "Rikku",
        good: true,
        clues: &[Need::Count("miihen_clues_0", 2), Need::Count("miihen_clues_1", 2), Need::Count("miihen_clues_2", 2)],
        named: Some(NAMED_RIKKU),
    },
    Culprit {
        name: "Calli",
        good: true,
        clues: &[
            Need::Count("miihen_clues_3", 3),
            Need::Count("miihen_clues_4", 3),
            Need::Count("miihen_clues_5", 3),
            Need::Event(CALLI_CLUE),
        ],
        named: Some(NAMED_CALLI),
    },
    Culprit {
        name: "Chocobo Eater",
        good: true,
        clues: &[Need::Count("miihen_clues_6", 3), Need::Count("miihen_clues_7", 3), Need::Count("miihen_clues_8", 2)],
        named: Some(NAMED_CHOCOBO_EATER),
    },
    Culprit {
        name: "Prophet",
        good: false,
        clues: &[
            Need::Count("miihen_clues_9", 3),
            Need::Count("miihen_clues_10", 4),
            Need::Count("miihen_clues_11", 3),
        ],
        named: Some(NAMED_PROPHET),
    },
    Culprit {
        name: "Rin",
        good: false,
        clues: &[
            Need::Event(RIN_CLUE_1),
            Need::Event(RIN_CLUE_2),
            Need::Event(RIN_CLUE_3),
            Need::Count("miihen_empty_calls", 5),
        ],
        named: None,
    },
];

impl Culprit {
    /// How many clues against them the party has, and how many it takes. The kinds don't make up for each other.
    pub fn clues(&self, save: &Save) -> Result<(i64, i64), String> {
        let (mut have, mut all) = (0, 0);
        for c in self.clues {
            let (now, need) = match c.progress(save)? {
                Some(p) => p,
                None => (c.met(save)?.into(), 1),
            };
            have += now.clamp(0, need);
            all += need;
        }
        Ok((have, all))
    }
}

const MIIHEN: Record = Record { good: MIIHEN_COMPLETE, lesser: Some(MIIHEN_CONCLUDED) };
/// What the game adds to the culprit's number once the case is over.
const OVER: i64 = 100;

/// Who was named, as a place in `CULPRITS`.
pub fn culprit(save: &Save) -> Result<Option<usize>, String> {
    if read(save, "miihen_rin")? == 1 {
        return Ok(CULPRITS.iter().position(|c| c.named.is_none()));
    }
    let number = read(save, "miihen_culprit")? - OVER;
    if let Some(i) = usize::try_from(number).ok().filter(|&i| CULPRITS.get(i).is_some_and(|c| c.named.is_some())) {
        return Ok(Some(i));
    }
    for (i, c) in CULPRITS.iter().enumerate() {
        if let Some(true) = c.named.map(|e| e.happened(save)).transpose()? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

pub fn mystery_outcome(save: &Save) -> Result<Outcome, String> {
    Ok(match () {
        _ if after_the_ending(save) => Outcome::Cleared,
        _ if MIIHEN_COMPLETE.happened(save)? => Outcome::Good,
        _ if MIIHEN_CONCLUDED.happened(save)? => Outcome::Lesser,
        _ => match culprit(save)?.and_then(|i| CULPRITS.get(i)) {
            Some(c) if c.good => Outcome::WillBeGood,
            Some(_) => Outcome::WillBeLesser,
            None => Outcome::Open,
        },
    })
}

/// Name someone. If the case is over already, its result follows.
pub fn name_culprit(save: &mut Save, who: usize) -> Result<(), String> {
    let c = CULPRITS.get(who).ok_or("there is no such culprit")?;
    let mut new = save.clone();
    let over = c.named.is_none() || MIIHEN_COMPLETE.happened(save)? || MIIHEN_CONCLUDED.happened(save)?;
    for e in CULPRITS.iter().filter_map(|c| c.named) {
        e.set_happened(&mut new, !over && c.named == Some(e))?;
    }
    CULPRIT_NAMED.set_happened(&mut new, true)?;
    if over {
        CASE_CLOSED.set_happened(&mut new, true)?;
        MIIHEN.set(&mut new, c.good)?;
    }
    let number = match c.named {
        Some(_) => who as i64 + if over { OVER } else { 0 },
        None => 0,
    };
    fields::find("miihen_culprit")?.write_as_game_reads(&mut new, number)?;
    fields::find("miihen_rin")?.write_as_game_reads(&mut new, c.named.is_none().into())?;
    *save = new;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::changes;
    use crate::fields::Value;
    use crate::fixtures::switch;

    fn chain(name: &str) -> &'static Chain {
        CHAINS.iter().find(|c| c.name == name).unwrap()
    }

    fn in_chapter(n: u8) -> Save {
        let mut s = switch();
        s.chapter = n;
        s.story_progress.set(u16::from(n) * 1000);
        s
    }

    #[test]
    fn a_step_is_open_until_its_chapter_is_over() {
        for c in CHAINS {
            for (i, step) in c.steps.iter().enumerate() {
                let mut s = in_chapter(step.until);
                assert_eq!(step.state(&s), Ok(StepState::Open), "{}: {}", c.name, step.text);
                assert_ne!(c.outcome(&s), Ok(Outcome::WillBeGood), "{}", c.name);
                s.chapter = step.until + 1;
                assert_eq!(step.state(&s), Ok(StepState::Missed));
                if c.order != Order::Apart {
                    assert_eq!(c.outcome(&s), Ok(Outcome::WillBeLesser));
                }
                c.set_step(&mut s, i, true).unwrap();
                assert_eq!(step.state(&s), Ok(StepState::Done));
            }
        }
    }

    #[test]
    fn all_steps_lead_to_the_good_result_and_back() {
        for c in CHAINS {
            let old = in_chapter(5);
            let mut s = old.clone();
            for i in 0..c.steps.len() {
                c.set_step(&mut s, i, true).unwrap();
            }
            assert_eq!(c.outcome(&s), Ok(Outcome::WillBeGood), "{}", c.name);
            assert!(!changes::between(&old, &s).iter().any(|l| l.contains("other byte")), "{}", c.name);
            c.set_step(&mut s, 0, false).unwrap();
            assert_ne!(c.outcome(&s), Ok(Outcome::WillBeGood), "{}", c.name);
        }
    }

    /// Three places end by the same choice.
    #[test]
    fn a_recorded_result_follows_its_choice_everywhere() {
        let places = ["Guadosalam", "Macalania", "Mt. Gagazet"].map(chain);
        let mut s = in_chapter(5);
        chain("Mt. Gagazet").set_step(&mut s, 1, true).unwrap();
        for c in places {
            c.record.unwrap().set(&mut s, false).unwrap();
        }
        assert!(places.iter().all(|c| c.contradicts(&s) == Ok(false)));
        let before = s.clone();
        set_event(&mut s, &GARIK_BEATEN, true).unwrap();
        assert!(places.iter().all(|c| c.outcome(&s) == Ok(Outcome::Good)));
        places[0].set_step(&mut s, 0, false).unwrap();
        assert!(s == before);
        assert!(places.iter().all(|c| c.outcome(&s) == Ok(Outcome::Lesser)));
        // A place that hasn't ended gets no result.
        assert_eq!(chain("Besaid").outcome(&s), Ok(Outcome::WillBeLesser));
    }

    #[test]
    fn a_step_needs_the_one_before_it() {
        let (c, mut s) = (chain("Kilika"), in_chapter(4));
        c.set_step(&mut s, 1, true).unwrap();
        assert_eq!(KILIKA_PORT_WATCHED.happened(&s), Ok(true));
        c.set_step(&mut s, 0, false).unwrap();
        assert_eq!(KILIKA_TEMPLE_WATCHED.happened(&s), Ok(false));
    }

    #[test]
    fn counts_show_how_far_they_are() {
        let mut s = in_chapter(2);
        let tickets = &chain("Moonflow").steps[1];
        fields::find("tickets_sold").unwrap().write(&mut s, Value::Int(9)).unwrap();
        assert_eq!(tickets.progress(&s), Ok(Some((9, 10))));
        assert_eq!(chain("Bevelle").steps[0].progress(&s), Ok(None));
        let c = chain("Calm Lands: Publicity");
        fields::find("argent_points").unwrap().write(&mut s, Value::Int(422)).unwrap();
        assert_eq!((c.steps[0].progress(&s), c.outcome(&s)), (Ok(Some((422, 400))), Ok(Outcome::WillBeGood)));
        // It is done already, so there is nothing to change.
        let old = s.clone();
        c.set_step(&mut s, 0, true).unwrap();
        assert!(s == old);
        c.set_step(&mut s, 0, false).unwrap();
        assert_eq!(c.steps[0].progress(&s), Ok(Some((399, 400))));
    }

    #[test]
    fn the_ending_clears_the_records() {
        let mut s = in_chapter(5);
        s.story_progress.set(0);
        assert_eq!(chain("Guadosalam").outcome(&s), Ok(Outcome::Cleared));
        assert_eq!(chain("The Ending").outcome(&s), Ok(Outcome::Cleared));
        assert_eq!(mystery_outcome(&s), Ok(Outcome::Cleared));
        assert_eq!(chain("Berserker Dressphere").outcome(&s), Ok(Outcome::WillBeLesser));
    }

    #[test]
    fn the_result_of_the_mystery_follows_the_culprit() {
        let mut s = in_chapter(5);
        assert_eq!((culprit(&s), mystery_outcome(&s)), (Ok(None), Ok(Outcome::Open)));
        for (i, c) in CULPRITS.iter().enumerate().take(4) {
            name_culprit(&mut s, i).unwrap();
            let will = if c.good { Outcome::WillBeGood } else { Outcome::WillBeLesser };
            assert_eq!((culprit(&s), mystery_outcome(&s)), (Ok(Some(i)), Ok(will)), "{}", c.name);
        }
        for i in [4, 3, 2, 1, 0] {
            name_culprit(&mut s, i).unwrap();
            let is = if CULPRITS[i].good { Outcome::Good } else { Outcome::Lesser };
            assert_eq!((culprit(&s), mystery_outcome(&s)), (Ok(Some(i)), Ok(is)));
        }
        assert!(name_culprit(&mut s, 5).is_err());
    }

    #[test]
    fn a_place_has_only_one_result() {
        let mut s = in_chapter(5);
        set_event(&mut s, &BESAID_COMPLETE, true).unwrap();
        set_event(&mut s, &BESAID_CONCLUDED, true).unwrap();
        assert_eq!((BESAID_COMPLETE.happened(&s), BESAID_CONCLUDED.happened(&s)), (Ok(false), Ok(true)));
    }

    #[test]
    fn shared_steps_and_spoilers_are_known() {
        let also: Vec<_> = chain("Mt. Gagazet").also(0).map(|c| c.name).collect();
        assert_eq!(also, ["Guadosalam", "Macalania"]);
        assert_eq!(chain("Mt. Gagazet").also(1).count(), 0);
        for e in [GARIK_BEATEN, NAMED_RIKKU, BESAID_COMPLETE, BESAID_CONCLUDED] {
            assert!(!without_spoilers(&e).contains(e.text));
        }
        assert_eq!(without_spoilers(&CABIN_1), CABIN_1.text);
    }

    #[test]
    fn every_event_of_a_chain_is_in_the_list() {
        let events = CHAINS.iter().flat_map(|c| c.steps).filter_map(|s| match s.need {
            Need::Event(e) => Some(e),
            _ => None,
        });
        let records = CHAINS.iter().filter_map(|c| c.record).chain([MIIHEN]);
        for e in events.chain(records.flat_map(|r| [Some(r.good), r.lesser]).flatten()) {
            assert!(super::super::EVENTS.contains(&e), "{}", e.text);
        }
    }
}
