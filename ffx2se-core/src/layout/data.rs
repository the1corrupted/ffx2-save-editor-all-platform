//! Every part of the save, once. The addresses count from the start of the save data.
//!
//! To add a value, put a row in the middle of a gap: its address, name and type. If bytes are left behind it, add a row
//! for the rest of the gap, `0x01238 gap_01238,`. The lengths of gaps are worked out, and the compiler checks the rest.
//!
//! The plain numbers come from ffxx2-save-tool. The rows with a `place` that nothing else in the editor uses are leads
//! from Fahrenheit's `savedata.cs` (plus 0x40), **not facts**: no pair of saves has shown yet that a change does what the
//! name says. Without its `place`, such a row becomes a field that people can edit.

use super::layout;
use crate::fields::CHARACTERS;
use std::mem::offset_of;
use zerocopy::little_endian::{F32, U16, U32};

/// The bytes the save has for each garment grid. At most 10 of them are places for dresspheres.
pub const GRID_ROOM: usize = 32;

/// What the credits of the Calm Lands games can be. The game's script sets anything else to the maximum.
const CREDITS: (i64, i64) = (-1_000_000, 999_999_999);
const CREDITS_WHY: &str =
    "The game keeps this between -1,000,000 and 999,999,999, and sets anything else to the maximum.";
/// The same for greens.
const GREENS: (i64, i64) = (0, 9999);
const GREENS_WHY: &str = "The game stops at 9,999, not counting what the ranch uses.";

/// What the scripts use as a switch.
const SWITCH: (i64, i64) = (0, 1);
const SWITCH_WHY: &str = "The game's scripts only know 0 and 1.";
/// The levels of the Experiment's parts.
const PART: (i64, i64) = (0, 4);
const PART_WHY: &str = "The game's scripts use 0 to 4, and show them as 1 to 5.";

layout! {
    /// The 91,808 bytes of save data: the header for the load screen, then the game's own `SaveData` structure.
    struct SaveData, 0x166a0 bytes {
        0x00000 save_number: U32 { place: "Load screen: number of the save" },
        0x00004 gap_00004,
        0x00005 shown_party: [u8; 3] { place: "Load screen: party" },
        0x00008 shown_level: [u8; 3] { place: "Load screen: level" },
        0x0000b shown_chapter: u8 { place: "Load screen: chapter" },
        0x0000c shown_completion: u8 { place: "Load screen: completion" },
        0x0000d shown_dressphere: [u8; 3] { place: "Load screen: dressphere" },
        0x00010 shown_play_time: U32 { place: "Load screen: play time" },
        0x00014 shown_gil: U32 { place: "Load screen: gil" },
        0x00018 shown_place: U16 { place: "Load screen: place" },
        0x0001a shown_checksum: U16 { place: "Load screen: checksum" },
        0x0001c gap_0001c,
        0x00020 shown_times_finished: U32 { place: "Load screen: times the game was finished" },
        0x00024 gap_00024,
        0x0002a room_again: U16 { place: "Room, again" },
        0x0002c gap_0002c,
        0x00040 room: U16 { copy: Some(offset_of!(SaveData, room_again)) },
        0x00042 last_room: U16,
        0x00044 event_jump_map_number: [U16; 2] { place: "Event jump: map number" },
        0x00048 event_jump_map: [U16; 2] { place: "Event jump: map" },
        0x0004c spawn_point: u8 { copy: Some(offset_of!(SaveData, spawn_point_again)) },
        0x0004d last_spawn_point: u8 { copy: Some(offset_of!(SaveData, last_spawn_point_again)) },
        0x0004e save_place: U16 { valid: Some((0, 278)), note: "see names::SAVE_PLACES", why: "The game's list of places has 279 names." },
        0x00050 battle_scene_group: u8 { place: "Battle scene group" },
        0x00051 screen_fade: [u8; 2] { place: "Screen fade" },
        0x00053 battle_status: u8 { place: "Battle status" },
        0x00054 gap_00054,
        0x00058 airship_position: [U32; 2] { place: "Airship position" },
        0x00060 party_set_aside: [u8; 5] { place: "Party set aside by a script" },
        0x00065 gap_00065,
        0x00068 under_water: [u8; 2] { place: "Under water" },
        0x0006a gap_0006a,
        0x0006b new_game_event: u8 { place: "New game event" },
        0x0006c affection: [U32; 8] { place: "Affection" },
        0x0008c affection_by_room: [U32; 20] { place: "Affection by room" },
        0x000dc gap_000dc,
        0x000f4 item_map_position: [U16; 2] { place: "Item map position" },
        0x000f8 gap_000f8,
        0x000fa item_map_room: U16 { place: "Item map room" },
        0x000fc play_time_seconds: U32 { copy: Some(offset_of!(SaveData, shown_play_time)), rank: 1 },
        0x00100 rooms_when_saved: [U16; 4] { place: "Room when saved" },
        0x00108 gap_00108,
        0x0010c spawn_point_again: u8 { place: "Spawn point, again" },
        0x0010d gap_0010d,
        0x0010e last_spawn_point_again: u8 { place: "Last spawn point, again" },
        0x0010f gap_0010f,
        0x00111 al_bhed_rikku: u8 { place: "Al Bhed, Rikku" },
        0x00112 shadow_setting: u8 { place: "Shadow setting" },
        0x00113 gap_00113,
        0x00114 forced_place_name: U16 { place: "Place name forced by a script" },
        0x00116 place_name_is_forced: u8 { place: "Place name forced by a script" },
        0x00117 battle_water_effect: u8 { place: "Battle water effect" },
        0x00118 movie: [U32; 3] { place: "Movie" },
        0x00124 random_encounter_changes: U32 { place: "Random encounter changes" },
        0x00128 battle_end_tag: U16 { place: "Battle end tag" },
        0x0012a sphere_monitor: U16 { place: "Sphere monitor" },
        0x0012c gap_0012c,
        0x0015c event_skip_place: [U16; 2] { place: "Event skip: place" },
        0x00160 gap_00160,
        0x00164 event_skip: [U16; 2] { place: "Event skip" },
        0x00168 light: U32 { place: "Light" },
        0x0016c timer: [U32; 3] { place: "Timer" },
        0x00178 scene_counts: [U32; 3] { place: "Scene counts" },
        0x00184 gap_00184,
        0x00188 times_finished: U32 { place: "Times the game was finished, and this one" },
        0x0018c gap_0018c,
        0x0022c scenario_list: u8 { place: "Scenario list" },
        0x0022d gap_0022d,
        0x00279 maechen_seen_in_zanarkand: u8 { valid: Some(SWITCH), why: SWITCH_WHY },
        0x0027a gap_0027a,
        0x0027d monkeys_matched: u8 { valid: Some(SWITCH), why: SWITCH_WHY },
        0x0027e monkeys_rewarded: u8 { valid: Some(SWITCH), why: SWITCH_WHY },
        0x0027f gap_0027f,
        0x00280 monkey_steps: u8 { valid: Some((0, 36)), why: "The game's scripts count the monkeys of Zanarkand up to 36." },
        0x00281 gap_00281,
        0x002ec open_air_credits: U32 { valid: Some(CREDITS), signed: true, why: CREDITS_WHY },
        0x002f0 argent_credits: U32 { valid: Some(CREDITS), signed: true, why: CREDITS_WHY },
        0x002f4 gap_002f4,
        0x00301 tower_runs: [u8; 10] { note: "the best run at each lightning tower" },
        0x0030b gap_0030b,
        0x00340 successful_digs: U32 { signed: true },
        0x00344 failed_digs: U32 { signed: true },
        0x00348 gap_00348,
        0x003b0 gunner_points: U16 { max: Some(9999) },
        0x003b2 gap_003b2,
        0x003ec tickets_sold: U32 { valid: Some((0, 10)), signed: true, why: "Tobli has ten tickets to sell." },
        0x003f0 gap_003f0,
        0x00435 miihen_machina: u8 { valid: Some((0, 13)), note: "beaten by anyone", why: "The mission has 13 machina." },
        0x00436 miihen_machina_own: u8 { valid: Some((0, 13)), note: "beaten by the party", why: "The mission has 13 machina." },
        0x00437 gap_00437,
        0x00447 miihen_clues: [u8; 12] { note: "three kinds of clues each against Rikku, Calli, the Chocobo Eater and the prophet" },
        0x00453 miihen_empty_calls: u8 { note: "calls to the Mi'ihen Highroad with nothing to see" },
        0x00454 miihen_culprit: u8 {
            valid: Some((0, 103)),
            reset: Some(0),
            note: "0 Rikku, 1 Calli, 2 Chocobo Eater, 3 the prophet, and 100 more once it is over",
            why: "The game's scripts use 0 to 3, and 100 to 103 once the mystery is over.",
        },
        0x00455 gap_00455,
        0x0046c kilika_monkeys: u8 { valid: Some((0, 13)), why: "Kilika has 13 monkeys to catch." },
        0x0046d gap_0046d,
        0x0046e digger_rank: u8 { usual: Some((0, 3)), why: "The game's scripts stop at rank 3." },
        0x0046f gap_0046f,
        0x0048d arena_wins: [u8; 10] { note: "wins in each cup of the Fiend Arena" },
        0x00497 gap_00497,
        0x004b2 miihen_rin: u8 { valid: Some(SWITCH), note: "1 if Rin was named", why: SWITCH_WHY },
        0x004b3 gap_004b3,
        0x004b4 sl_credits_ch5: U32 { valid: Some(CREDITS), signed: true, why: CREDITS_WHY },
        0x004b8 gap_004b8,
        0x004bf hover_passes: u8 { bits: true, place: "Hover passes" },
        0x004c0 gap_004c0,
        0x004c1 hover_rides: u8 { usual: Some((0, 10)), why: "The tenth ride gives the Discount Pass, and then the game stops counting." },
        0x004c2 gap_004c2,
        0x004c7 chocobo_success: [u8; 5] { usual: Some((0, 3)), why: "The game stops counting at 3." },
        0x004cc gap_004cc,
        0x00c2c story_progress: U16 {
            valid: Some((0, 5900)),
            why: "The game's scripts never go above 5900, and later scenes depend on this number.",
        },
        0x00c2e gap_00c2e,
        0x00c55 faction: u8 {
            valid: Some((0, 2)),
            reset: Some(0),
            note: "Youth League or New Yevon",
            why: "The game's scripts only know 0, 1 and 2.",
        },
        0x00c56 gap_00c56,
        0x00cc8 chocobo_greens: [U32; 14] { note: "greens fed since the last level", signed: true },
        0x00d00 gap_00d00,
        0x00d0c pahsana_greens: U32 { usual: Some(GREENS), signed: true, why: GREENS_WHY },
        0x00d10 mimett_greens: U32 { usual: Some(GREENS), signed: true, why: GREENS_WHY },
        0x00d14 sylkis_greens: U32 { usual: Some(GREENS), signed: true, why: GREENS_WHY },
        0x00d18 gysahl_greens: U32 { usual: Some(GREENS), signed: true, why: GREENS_WHY },
        0x00d1c gap_00d1c,
        0x00d27 ranch_chocobos: u8 { valid: Some((0, 14)), why: "The ranch has room for 14 chocobos." },
        0x00d28 chocobo_levels: [u8; 14] { usual: Some((0, 5)), why: "Level 5 is the highest." },
        0x00d36 chocobo_max_levels: [u8; 14] { usual: Some((0, 5)), why: "Level 5 is the highest." },
        0x00d44 chocobo_trips: [u8; 4] { note: "how the trip of each runner goes, 0 for none" },
        0x00d48 chocobo_places: [u8; 4] { note: "where each runner is" },
        0x00d4c chocobo_natures: [u8; 14] { valid: Some((0, 3)), note: "1 Bold, 2 Normal, 3 Timid", why: "The game knows three natures." },
        0x00d5a chocobo_hearts: [u8; 14] { usual: Some((0, 100)), why: "A chocobo comes with 100, and only loses some on trips." },
        0x00d68 gap_00d68,
        0x00d88 musicians_found: u8 { valid: Some(SWITCH), why: SWITCH_WHY },
        0x00d89 gap_00d89,
        0x00da0 experiment_attack: U32 { valid: Some(PART), signed: true, why: PART_WHY },
        0x00da4 experiment_defense: U32 { valid: Some(PART), signed: true, why: PART_WHY },
        0x00da8 experiment_special: U32 { valid: Some(PART), signed: true, why: PART_WHY },
        0x00dac gap_00dac,
        0x00db8 kimahri_self_esteem_ch2: U32 { signed: true },
        0x00dbc kimahri_self_esteem: U32 { signed: true },
        0x00dc0 gap_00dc0,
        0x00dc4 machina_parts: [U16; 9] { note: "assemblies A, S and Z for attack, defense and special" },
        0x00dd6 gap_00dd6,
        0x00dde isaaru_watched: u8 { valid: Some(SWITCH), why: SWITCH_WHY },
        0x00ddf gap_00ddf,
        0x00de4 open_air_points: U32 { signed: true },
        0x00de8 argent_points: U32 { signed: true },
        0x00dec marriage_points: U32 { signed: true },
        0x00df0 sl_credits: U32 { signed: true },
        0x00df4 gap_00df4,
        0x01000 coin_prices: [U16; 64] { note: "gil for each Sphere Break coin that is sold" },
        0x01080 coins: [u8; 64] { max: Some(99), note: "how many of each Sphere Break coin" },
        0x010c0 coin_numbers: [u8; 64] { note: "the number on each Sphere Break coin" },
        0x01100 gap_01100,
        0x01115 coins_known: [u8; 8] { bits: true, note: "a bit for each Sphere Break coin the party has had" },
        0x0111d gap_0111d,
        0x0113c trap_pod_count: u8 { usual: Some((0, 8)), why: "The party can carry eight trap pods." },
        0x0113d trap_pods: [u8; 8] { note: "20 for size S, 30 for M, 50 for L, 80 for SP, 0 for none" },
        0x01145 gap_01145,
        0x0118c chapter: u8 {
            valid: Some((0, 5)),
            note: "0 in the prologue",
            why: "The game has a prologue, 0, and five chapters.",
        },
        0x0118d gap_0118d,
        0x01190 completion: U32 {
            valid: Some((0, 100)),
            note: "what scenes on the airship go by, brought up to date there",
            why: "It is the story completion in percent.",
        },
        0x01194 oaka_debt: F32 {
            valid: Some((-16_777_216, 16_777_216)),
            usual: Some((-16_777_216, 100_000)),
            why: "O'aka owes 100,000 gil at first, and less with everything the party buys from him. Beyond 16,777,216 the \
                  game can't store single gil here.",
        },
        0x01198 gap_01198,
        0x0119c people_met: [u8; 7] { bits: true, note: "whose profiles can be read on the airship" },
        0x011a3 gap_011a3,
        0x011a6 primer_count: u8 { place: "Al Bhed primer count" },
        0x011a7 al_bhed_master: u8 { valid: Some((0, 1)), note: "1 once all primers are found", why: "The game's scripts only know 0 and 1." },
        0x011a8 gunner_best: U16 { note: "the best score, which the prizes go by" },
        0x011aa gap_011aa,
        0x011ac films_seen: [u8; 2] { bits: true, note: "scenes that can be watched again" },
        0x011ae gap_011ae,
        0x011c5 gunner_prizes: u8 { valid: Some((0, 9)), note: "how many prizes were given", why: "There are nine prizes." },
        0x011c6 gap_011c6,
        0x011f4 tales_complete: [u8; 25] { bits: true, note: "the fiend tales of the Creature Creator" },
        0x0120d tales_count: u8 { valid: Some((0, 184)), why: "There are 184 fiend tales." },
        0x0120e gap_0120e,
        0x0122c blitzball_points: U32 { place: "Blitzball: command points" },
        0x01230 blitzball_most_points: U32 { place: "Blitzball: most command points" },
        0x01234 blitzball_visit: U32 { place: "Blitzball: play time at the last visit, in tens of seconds" },
        0x01238 blitzball_wins: U16 { place: "Blitzball: wins" },
        0x0123a blitzball_scores: [U16; 45] { place: "Blitzball: scores of the last matches" },
        0x01294 blitzball_prizes: [U16; 8] { place: "Blitzball: prizes of the league and the cup" },
        0x012a4 blitzball_players: [BlitzballPlayer; 100] { place: "Blitzball player", each: Some(each::blitzer) },
        0x019ac blitzball_training: [BlitzballTraining; 13] { place: "Blitzball: training of player", each: Some(each::number) },
        0x01c43 blitzball_match: [u8; 50] { place: "Blitzball: last matches" },
        0x01c75 blitzball_league_goals: [u8; 100] { place: "Blitzball: goals in the league", each: Some(each::blitzer) },
        0x01cd9 blitzball_cup_goals: [u8; 100] { place: "Blitzball: goals in the cup", each: Some(each::blitzer) },
        0x01d3d blitzball_teams: [[u8; 12]; 8] { place: "Blitzball: team", each: Some(|n| format!(" {}, player {}", n / 12 + 1, n % 12 + 1)) },
        0x01d9d blitzball_season: [u8; 0x66] { place: "Blitzball: the running league and cup" },
        0x01e03 blitzball_team_sizes: [u8; 8] { place: "Blitzball: number of players in team", each: Some(each::number) },
        0x01e0b blitzball_teamwork: [[u8; 12]; 24] { place: "Blitzball: teamwork", each: Some(|n| format!(" of {} and {}", n / 12 + 1, n % 12 + 1)) },
        0x01f2b blitzball_extra_training: u8 { place: "Blitzball: extra training commands" },
        0x01f2c blitzball_formations: [u8; 8] { place: "Blitzball: formation of team", each: Some(each::number) },
        0x01f34 blitzball_play_styles: [u8; 8] { place: "Blitzball: play style of team", each: Some(each::number) },
        0x01f3c blitzball_out_of_reach: [[u8; 2]; 6] { place: "Blitzball: players who can't be scouted yet" },
        0x01f48 blitzball_scouted: [[u8; 8]; 8] { place: "Blitzball: scouted players" },
        0x01f88 blitzball_aurochs_open: u8 { place: "Blitzball: extra opponent" },
        0x01f89 blitzball_abes_open: u8 { place: "Blitzball: extra opponent" },
        0x01f8a blitzball_aurochs_beaten: u8 { place: "Blitzball: extra opponent beaten" },
        0x01f8b blitzball_abes_beaten: u8 { place: "Blitzball: extra opponent beaten" },
        0x01f8c blitzball_scout_level: u8 { place: "Blitzball: scout level" },
        0x01f8d gap_01f8d,
        0x01f8e blitzball_is_set_up: u8 { place: "Blitzball: set up" },
        0x01f8f blitzball_goes_on: u8 { place: "Blitzball: goes on with the next match" },
        0x01f90 gap_01f90,
        0x0222c scenes_unseen: [u8; 0x4000] { bits: true, place: "Voice line or scene" },
        0x0622c gap_0622c,
        0x06230 grid_spheres: [[u8; GRID_ROOM]; 64] { place: "Garment grid", each: Some(each::grid_slot) },
        0x06a30 grid_stand: [[u8; 64]; 23] { place: "Place she stands on, by garment grid", each: Some(each::stand) },
        0x06ff0 gap_06ff0,
        0x07010 walk_map: U32 { place: "Walk map" },
        0x07014 gap_07014,
        0x07810 config: U32 { bits: true, place: "Settings, a bit or two each" },
        0x07814 primers: U32 { bits: true, place: "Al Bhed primers, second copy" },
        0x07818 gil: U32 { max: Some(999_999_999), copy: Some(offset_of!(SaveData, shown_gil)), rank: 0 },
        0x0781c play_time_2: U32 { place: "Play time, second copy" },
        0x07820 battle_time: U32 { place: "Battle time" },
        0x07824 battles: U32 { rank: 2 },
        0x07828 party_1: u8 { note: "0 Yuna, 1 Rikku, 2 Paine" },
        0x07829 party_2: u8,
        0x0782a party_3: u8,
        0x0782b atb_speed: u8 { max: Some(2), note: "0 slow, 1 normal, 2 fast" },
        0x0782c battle_items: [U16; 8] { place: "Battle item" },
        0x0783c battle_item_counts: [u8; 8] { place: "Battle item count" },
        0x07844 garment_grids: [u8; 8] { bits: true, place: "Garment grids" },
        0x0784c dresspheres: [u8; 30] { place: "Dressphere count" },
        0x0786a gap_0786a,
        0x0786c reserve: U32 { place: "Reserve" },
        0x07870 gap_07870,
        0x07880 event_flags: [u8; 0x80] { bits: true, place: "Event flags" },
        0x07900 gap_07900,
        0x07980 items: [U16; 0x44] { place: "Item slot" },
        0x07a08 gap_07a08,
        0x07b80 item_counts: [u8; 0x44] { place: "Item slot count" },
        0x07bc4 gap_07bc4,
        0x07c80 item_check: [u8; 9] { bits: true, place: "Item check" },
        0x07c89 gap_07c89,
        0x07ca0 item_use: u8 { place: "Item use" },
        0x07ca1 gap_07ca1,
        0x07cc0 accessories: [U16; 0x80] { place: "Accessory slot" },
        0x07dc0 accessory_counts: [u8; 0x80] { place: "Accessory slot count" },
        0x07e40 accessory_check: [u8; 16] { bits: true, place: "Accessory check" },
        0x07e50 accessory_use: u8 { place: "Accessory use" },
        0x07e51 gap_07e51,
        0x08060 monsters_met: [u8; 0x40] { bits: true, place: "Monsters met" },
        0x080a0 monsters_defeated: [u8; 0x40] { bits: true, place: "Monsters defeated" },
        0x080e0 monsters_defeated_oversoul: [u8; 0x40] { bits: true, place: "Monsters defeated in Oversoul" },
        0x08120 gap_08120,
        0x08160 key_items: [U16; 8] { bits: true, place: "Key items" },
        0x08170 gap_08170,
        0x081f0 party: [Character; 3] { place: "Character record", each: Some(each::character), owners: &CHARACTERS },
        0x08370 guests: [Character; 20] { place: "Character record", each: Some(each::guest) },
        0x08d70 ability_points: [AbilityPoints; 9] { place: "Ability points", each: Some(each::character) },
        0x0c910 learning: [U16; 9 * 30] { place: "Now learning", each: Some(each::learning) },
        0x0cb2c names: [[u8; 40]; 23] { place: "Character name" },
        0x0cec4 default_names: [[u8; 40]; 23] { place: "Default character name" },
        0x0d25c dress_ups: [u8; 270] { place: "Dressphere uses", each: Some(each::dress_ups) },
        0x0d36a gap_0d36a,
        0x0d588 extended_party: [u8; 14] { place: "Extended party" },
        0x0d596 gap_0d596,
        0x0d5b0 creatures: [Creature; 8] { place: "Creature", each: Some(each::creature) },
        0x14770 gap_14770,
        0x16268 checksum: U16 { place: "Checksum" },
        0x1626a gap_1626a,
    }
}

layout! {
    /// One of the 23 characters.
    struct Character, 0x80 bytes {
        0x00 name_start: U16 { place: "start of the name" },
        0x02 name_number: U16 { place: "number beside the name" },
        0x04 hp_bonus: U32 { max: Some(99_999) },
        0x08 mp_bonus: U32 { max: Some(99_999) },
        0x0c strength_bonus: u8,
        0x0d defense_bonus: u8,
        0x0e magic_bonus: u8,
        0x0f magic_defense_bonus: u8,
        0x10 agility_bonus: u8,
        0x11 luck_bonus: u8,
        0x12 evasion_bonus: u8,
        0x13 accuracy_bonus: u8,
        0x14 experience: U32,
        0x18 next_level_exp: U32,
        0x1c hp: U32,
        0x20 mp: U32,
        0x24 max_hp: U32,
        0x28 max_mp: U32,
        0x2c party_flags: u8 { bits: true, place: "party flags" },
        0x2d strength: u8,
        0x2e defense: u8,
        0x2f magic: u8,
        0x30 magic_defense: u8,
        0x31 agility: u8,
        0x32 accuracy: u8,
        0x33 evasion: u8,
        0x34 luck: u8,
        0x35 level: u8 { max: Some(99), valid: Some((1, 99)), copy: Some(offset_of!(SaveData, shown_level)) },
        0x36 dressphere: U16 { copy: Some(offset_of!(SaveData, shown_dressphere)), note: "0x5000 + its number, see `dresspheres`" },
        0x38 garment_grid: U16,
        0x3a accessory_1: U16,
        0x3c accessory_2: U16,
        0x3e command: U16 { place: "command" },
        0x40 escapes: U32,
        0x44 kills: U32,
        0x48 deaths: U32,
        0x4c status: U32 { place: "status" },
        0x50 ability_type: [U16; 3] { place: "ability type" },
        0x56 previous_dressphere: U16 { place: "previous dressphere" },
        0x58 affinities: [U16; 16] { place: "affinity", each: Some(|n| format!(" {}", n + 1)) },
        0x78 species: U16 { place: "species" },
        0x7a size: u8 { place: "size" },
        0x7b gap_7b,
    }
}

layout! {
    /// The ability points of one character.
    struct AbilityPoints, 0x6a0 bytes {
        0x000 commands: [U16; 0x250] { place: "ability", each: Some(|n| format!(" {:#06X}", 0x3000 + n)) },
        0x4a0 automatic: [U16; 0x100] { place: "ability", each: Some(|n| format!(" {:#06X}", 0x8000 + n)) },
    }
}

layout! {
    /// What a creature knows and does. The rest of it is in its `Character`.
    struct Creature, 0xe38 bytes {
        0x000 commands: [U16; 4] { place: "chosen command", each: Some(|n| format!(" {}", n + 1)) },
        0x008 automatic: [U16; 4] { place: "chosen auto-ability", each: Some(|n| format!(" {}", n + 1)) },
        0x010 knows_commands: [u8; 0x4a] { bits: true, place: "known commands" },
        0x05a knows_monster_commands: [u8; 0x4a] { bits: true, place: "known monster commands" },
        0x0a4 knows_automatic: [u8; 0x20] { bits: true, place: "known auto-abilities" },
        0x0c4 habits: [[u8; 0x180]; 8] { place: "habits", each: Some(|n| format!(" {}, +{:#05X}", n / 0x180 + 1, n % 0x180)) },
        0xcc4 experiences: [u8; 0x172] { place: "about monster", each: Some(|n| format!(" {n}")) },
        0xe36 gap_e36,
    }
}

layout! {
    /// What changes about one of the blitzball players. The eight attributes are in the order of `blitzball::Attribute`.
    struct BlitzballPlayer, 18 bytes {
        0x00 attributes: [u8; 8] { place: "attribute", each: Some(each::attribute) },
        0x08 reach: u8 { place: "reach" },
        0x09 fatigue: u8 { place: "fatigue" },
        0x0a character: u8 { place: "who gets on well with whom" },
        0x0b shots: u8 { bits: true, place: "special shots" },
        0x0c morale: u8 { place: "morale" },
        0x0d matches_out: u8 { place: "matches out" },
        0x0e contract: u8 { place: "matches left in the contract" },
        0x0f speed: u8 { place: "speed" },
        0x10 raised: u8 { bits: true, place: "attributes whose limit is doubled, a bit each" },
        0x11 price: u8 { place: "command points for a contract" },
    }
}

layout! {
    /// The training of a player of the party's team, by the place in the team.
    struct BlitzballTraining, 51 bytes {
        0x00 progress: [u8; 18] { place: "progress" },
        0x12 sweet_spots: [u8; 18] { place: "sweet spot" },
        0x24 gap_24,
        0x30 command: u8 { place: "command" },
        0x31 points: u8 { place: "points" },
        0x32 partner: u8 { place: "partner" },
    }
}

/// Names for the values in a row.
mod each {
    use crate::fields::CHARACTERS;
    use crate::names::{DRESSPHERES, GARMENT_GRIDS};

    fn who(n: usize) -> String {
        CHARACTERS.get(n).map_or_else(|| format!("character {}", n + 1), |c| c.to_string())
    }

    pub fn number(n: usize) -> String {
        format!(" {}", n + 1)
    }

    pub fn blitzer(n: usize) -> String {
        crate::blitzball::name(n as u8).map_or_else(|| format!(" {n}"), |name| format!(": {name}"))
    }

    pub fn attribute(n: usize) -> String {
        format!(" {}", crate::blitzball::Attribute::ALL[n % 8].label())
    }

    pub fn character(n: usize) -> String {
        format!(": {}", who(n))
    }

    pub fn guest(n: usize) -> String {
        character(n + CHARACTERS.len())
    }

    pub fn grid_slot(n: usize) -> String {
        format!(": {}, place {}", GARMENT_GRIDS[n / super::GRID_ROOM], n % super::GRID_ROOM + 1)
    }

    pub fn stand(n: usize) -> String {
        format!(": {}, {}", who(n / 64), GARMENT_GRIDS[n % 64])
    }

    pub fn learning(n: usize) -> String {
        format!(": {}, {}", who(n / 30), DRESSPHERES[n % 30])
    }

    pub fn dress_ups(n: usize) -> String {
        format!(": {}, {}", who(n / 90), DRESSPHERES[n % 30])
    }

    pub fn creature(n: usize) -> String {
        format!(" {}", n + 1)
    }
}
