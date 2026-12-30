//! What each garment grid does, from the game's own table `plate.bin`. The table has numbers for the colors of the gates; which is
//! which was matched to guides.

/// What a garment grid gives, and the gates to pass for it in battle: colors, "all", or nothing if wearing the grid is enough.
#[rustfmt::skip]
pub const EFFECTS: [&[(&str, &str)]; 64] = [
    &[], // First Steps
    &[("yellow", "Strength +5"), ("red", "Magic +5"), ("blue", "Strength +5"), ("green", "Magic +5")], // Vanguard
    &[("yellow", "Strength +10"), ("red", "Magic +10"), ("blue", "Strength +10"), ("green", "Magic +10")], // Bum Rush
    &[("yellow", "Strength +15"), ("red", "Magic +15"), ("blue", "Strength +15"), ("green", "Magic +15")], // Undying Storm
    &[("yellow", "Strength +20"), ("red", "Magic +20"), ("blue", "Strength +20"), ("green", "Magic +20")], // Flash of Steel
    &[("yellow", "Defense +5"), ("red", "Magic Def. +5"), ("blue", "Defense +5"), ("green", "Magic Def. +5")], // Protection Halo
    &[("yellow", "Defense +10"), ("red", "Magic Def. +10"), ("blue", "Defense +10"), ("green", "Magic Def. +10")], // Hour of Need
    &[("yellow", "Defense +15"), ("red", "Magic Def. +15"), ("blue", "Defense +15"), ("green", "Magic Def. +15")], // Unwavering Guard
    &[("yellow", "Defense +20"), ("red", "Magic Def. +20"), ("blue", "Defense +20"), ("green", "Magic Def. +20")], // Valiant Lustre
    &[("", "First Strike"), ("green", "Slowproof"), ("red", "Stopproof"), ("yellow", "Haste"), ("all", "SOS Haste")], // Highroad Winds
    &[("", "First Strike"), ("green", "Slowproof"), ("red", "Stopproof"), ("yellow and blue", "Hastega"), ("all", "Auto-Haste")], // Mounted Assault
    &[("", "Fire Eater, Fire"), ("yellow", "Firestrike"), ("red and green", "Fira"), ("all", "Firaga")], // Heart of Flame
    &[("", "Ice Eater, Blizzard"), ("yellow", "Icestrike"), ("red and green", "Blizzara"), ("all", "Blizzaga")], // Ice Queen
    &[("", "Lightning Eater, Thunder"), ("yellow", "Lightningstrike"), ("red and green", "Thundara"), ("all", "Thundaga")], // Thunder Spawn
    &[("", "Water Eater, Water"), ("yellow", "Waterstrike"), ("red and green", "Watera"), ("all", "Waterga")], // Menace of the Deep
    &[("", "Gravity Eater"), ("green", "Gravitystrike"), ("red", "Demi"), ("all", "Double HP")], // Downtrodder
    &[("", "Holy Eater"), ("green", "Holystrike"), ("all", "Holy")], // Sacred Beast
    &[("", "Tetrastrike"), ("green", "Fire Eater"), ("red", "Ice Eater"), ("blue", "Water Eater"), ("yellow", "Lightning Eater")], // Tetra Master
    &[("", "Sleep, Bio"), ("green", "Sleepproof"), ("yellow", "Poisonproof"), ("red and green", "Sleeptouch"), ("yellow and blue", "Poisontouch")], // Restless Sleep
    &[("", "Blind, Silence"), ("green", "Silenceproof"), ("yellow", "Darkproof"), ("red and green", "Silencetouch"), ("yellow and blue", "Darktouch")], // Still of Night
    &[("green", "Curseproof"), ("", "Itchproof"), ("red", "Stoneproof"), ("yellow", "Stonetouch"), ("blue", "Break")], // Mortal Coil
    &[("", "Confuse"), ("green", "Confuseproof"), ("yellow", "Berserkproof"), ("red and green", "Confusetouch"), ("yellow and blue", "Berserktouch")], // Raging Giant
    &[("", "Death, Doom"), ("green", "Deathproof"), ("yellow", "Doomproof"), ("red and green", "Deathtouch"), ("yellow and blue", "Doomtouch")], // Bitter Farewell
    &[("", "Shell, SOS Shell"), ("all", "Auto-Shell")], // Selene Guard
    &[("", "Protect, SOS Protect"), ("all", "Auto-Protect")], // Helios Guard
    &[("", "Reflect, Piercing Magic"), ("all", "Auto-Reflect")], // Shining Mirror
    &[("blue", "Drain"), ("red", "Osmose")], // Covetous
    &[("green", "Sleeptouch"), ("red", "Silencetouch"), ("yellow", "Darktouch"), ("blue", "Poisontouch"), ("all", "Stonetouch")], // Disaster in Bloom
    &[("green", "Sleepproof, Poisonproof"), ("red", "Silenceproof, Darkproof"), ("yellow", "Confuseproof, Berserkproof"), ("blue", "Curseproof, Itchproof")], // Scourgebane
    &[("", "Cure"), ("blue", "Cura"), ("all", "Curaga")], // Healing Wind
    &[("", "Life, Cure"), ("blue", "Cura"), ("all", "Curaga")], // Heart Reborn
    &[("", "Cure"), ("red", "Cura"), ("green", "Life"), ("yellow", "Curaga"), ("all", "Full-Cure")], // Healing Light
    &[("", "Cure, Life"), ("green", "Cura"), ("yellow", "Curaga"), ("all", "Full-Life")], // Immortal Soul
    &[("", "HP Stroll, Regen"), ("green", "Curaga"), ("all", "Auto-Regen")], // Wishbringer
    &[("red", "Strength +15"), ("green", "Strength +15"), ("yellow", "Strength +15"), ("blue", "Strength +15")], // Strength of One
    &[("red", "Magic +15"), ("green", "Magic +15"), ("yellow", "Magic +15"), ("blue", "Magic +15")], // Seething Cauldron
    &[("red", "Defense +15"), ("green", "Defense +15"), ("yellow", "Defense +15"), ("blue", "Defense +15")], // Stonehewn
    &[("red", "Magic Def. +15"), ("green", "Magic Def. +15"), ("yellow", "Magic Def. +15"), ("blue", "Magic Def. +15")], // Enigma Plate
    &[("red", "Agility +5"), ("green", "Agility +5"), ("yellow", "Agility +5"), ("blue", "Agility +5")], // Howling Wind
    &[("red", "Luck +30"), ("green", "Luck +30"), ("yellow", "Luck +30"), ("blue", "Luck +30")], // Ray of Hope
    &[("", "Swordplay"), ("red", "Strength +15"), ("green", "Strength +15"), ("yellow", "Strength +15"), ("blue", "Strength +15"), ("all", "Turbo Swordplay")], // Pride of the Sword
    &[("", "Bushido"), ("red", "Strength +15"), ("green", "Strength +15"), ("yellow", "Strength +15"), ("blue", "Strength +15"), ("all", "Turbo Bushido")], // Samurai's Honor
    &[("", "Instinct"), ("red", "Strength +15"), ("green", "Strength +15"), ("yellow", "Strength +15"), ("blue", "Strength +15"), ("all", "Turbo Instinct")], // Blood of the Beast
    &[("", "Arcana"), ("red", "Magic +15"), ("green", "Magic +15"), ("yellow", "Magic +15"), ("blue", "Magic +15"), ("all", "Turbo Arcana")], // Chaos Maelstrom
    &[("", "White Magic"), ("red", "Magic +15"), ("green", "Magic +15"), ("yellow", "Magic +15"), ("blue", "Magic +15"), ("all", "Turbo White Magic")], // White Signet
    &[("", "Black Magic"), ("red", "Magic +15"), ("green", "Magic +15"), ("yellow", "Magic +15"), ("blue", "Magic +15"), ("all", "Turbo Black Magic")], // Black Tabard
    &[("red", "Turbo Swordplay"), ("green", "Turbo Bushido"), ("yellow", "Turbo Instinct")], // Mercurial Strike
    &[("red", "Turbo Black Magic"), ("yellow", "Turbo White Magic"), ("green", "Turbo Arcana")], // Tricks of the Trade
    &[("", "Nab Gil"), ("all", "Gillionaire")], // Horn of Plenty
    &[("", "Mug"), ("all", "Double Items")], // Treasure Hunt
    &[("red", "Double MP"), ("green", "Double HP")], // Tempered Will
    &[("blue", "Double AP"), ("yellow", "Double EXP")], // Covenant of Growth
    &[("", "White Magic"), ("all", "Auto-Life")], // Salvation Promised
    &[("", "Black Magic"), ("all", "Flare")], // Conflagration
    &[("", "White Magic"), ("green", "Auto-Life"), ("all", "Holy")], // Supreme Light
    &[("", "Black Magic"), ("green", "Flare"), ("all", "Ultima")], // Megiddo
    &[], // Unerring Path
    &[("", "Half MP Cost"), ("red", "Magic +15"), ("green", "Magic +15"), ("yellow", "Magic +15"), ("blue", "Magic +15"), ("all", "One MP Cost")], // Font of Power
    &[("", "Break HP Limit"), ("all", "Break Dmg. Limit")], // Higher Power
    &[("", "Break HP Limit"), ("red and green", "Break Dmg. Limit"), ("all", "Finale")], // The End
    &[("", "Pointlessproof"), ("all", "Triple AP")], // Intrepid
    &[("", "Itchproof"), ("red", "Health Preserver"), ("green", "Life Preserver"), ("yellow", "Sanity Preserver"), ("blue", "Sense Preserver"), ("all", "Ribbon")], // Abominable
    &[("red", "Critical"), ("green", "Magic Booster"), ("yellow", "Break Dmg. Limit"), ("blue", "Auto-Haste")], // Peerless
    &[("red", "Spellspring"), ("green", "Critical"), ("yellow", "Magic Booster"), ("blue", "Break Dmg. Limit"), ("all", "Hero's Stash")], // Last Resort
];
