//! Short descriptions from the game's own English tables `accessory.bin`, `item.bin`, `important.bin`, `command.bin`,
//! `monmagic.bin` and `a_ability.bin`. They belong to Square Enix.

/// In the order of `names::ACCESSORIES`.
#[rustfmt::skip]
pub const ACCESSORIES: [&str; 128] = [
    "Raises max HP by 20%.", // Iron Bangle
    "Raises max HP by 40%.", // Titanium Bangle
    "Raises max HP by 60%.", // Mythril Bangle
    "Raises max HP by 100%.", // Crystal Bangle
    "Raises max MP by 40%.", // Silver Bracer
    "Raises max MP by 60%.", // Gold Bracer
    "Raises max MP by 100%.", // Rune Bracer
    "Raises Strength by 10.", // Wristband
    "Raises Strength by 20.", // Power Wrist
    "Raises Strength by 30.", // Hyper Wrist
    "Raises Strength by 40.", // Power Gloves
    "Raises Strength by 50.", // Kaiser Knuckles
    "Raises Defense by 20.", // Mythril Gloves
    "Raises Defense by 40.", // Diamond Gloves
    "Raises Defense by 60.", // Crystal Gloves
    "Raises Magic by 10.", // Amulet
    "Raises Magic by 20.", // Tarot Card
    "Raises Magic by 30.", // Talisman
    "Raises Magic by 40.", // Pixie Dust
    "Raises Magic by 50.", // Crystal Ball
    "Raises Magic Defense by 20.", // Defense Veil
    "Raises Magic Defense by 40.", // Mystery Veil
    "Raises Magic Defense by 60.", // Oath Veil
    "Raises Strength and Defense by 5.", // Gauntlets
    "Raises Strength and Defense by 10.", // Muscle Belt
    "Raises Strength and Defense by 20.", // Black Belt
    "Raises Strength and Defense by 40.", // Champion Belt
    "Raises Magic and Magic Defense by 5.", // Tiara
    "Raises Magic and Magic Defense by 10.", // Circlet
    "Raises Magic and Magic Defense by 20.", // Hypno Crown
    "Raises Magic and Magic Defense by 40.", // Regal Crown
    "Raises Luck by 100.", // Rabite's Foot
    "Adds fire element to attacks and skills.", // Fiery Gleam
    "Halves fire damage. User can cast Fire.", // Red Ring
    "Nullifies fire damage. User can cast Fira.", // NulBlaze Ring
    "Converts fire damage to HP. User can cast Firaga.", // Crimson Ring
    "Adds ice element to attacks and skills.", // Icy Gleam
    "Halves ice damage. User can cast Blizzard.", // White Ring
    "Nullifies ice damage. User can cast Blizzara.", // NulFrost Ring
    "Converts ice damage to HP. User can cast Blizzaga.", // Snow Ring
    "Adds lightning element to attacks and skills.", // Lightning Gleam
    "Halves lightning damage. User can cast Thunder.", // Yellow Ring
    "Nullifies lightning damage. User can cast Thundara.", // NulShock Ring
    "Converts lightning damage to HP. User can cast Thundaga.", // Ochre Ring
    "Adds water element to attacks and skills.", // Watery Gleam
    "Halves water damage. User can cast Water.", // Blue Ring
    "Nullifies water damage. User can cast Watera.", // NulTide Ring
    "Converts water damage to HP. User can cast Waterga.", // Cerulean Ring
    "Horrific invention said to make its bearer fight to the death.", // Bloodlust
    "From an ancient war. Makes its user a spellcasting machine.", // Wring
    "Nullifies gravity damage. User can cast Demi.", // Black Ring
    "Adds fire and ice elements to attacks and skills.", // Freezerburn
    "Converts fire and ice damage to HP.", // Sublimator
    "Adds lightning and water elements to attacks and skills.", // Electrocutioner
    "Converts lightning and water damage to HP.", // Short Circuit
    "Adds fire, ice, lightning, and water to attacks and skills.", // Tetra Gloves
    "Converts fire, ice, lightning, and water damage to HP.", // Tetra Bracelet
    "Reduces fire, ice, lightning, and water damage by half.", // Tetra Band
    "Nullifies fire, ice, lightning, and water damage.", // Tetra Guard
    "Adds Death to attacks and skills. User can cast Death.", // Mortal Shock
    "Adds Petrification to attacks & skills. User can cast Break.", // Stone Shock
    "Adds Sleep to attacks and skills. User can cast Sleep.", // Dream Shock
    "Adds Silence to attacks and skills. User can cast Silence.", // Mute Shock
    "Adds Darkness to attacks and skills. User can cast Blind.", // Blind Shock
    "Adds Poison to attacks and skills. User can cast Bio.", // Venom Shock
    "Adds Confusion to attacks & skills. User can cast Confuse.", // Chaos Shock
    "Adds Berserk to attacks and skills. User can cast Berserk.", // Fury Shock
    "Adds Slow to attacks and skills.", // Lag Shock
    "Adds Stop to attacks and skills.", // System Shock
    "Guards against Death.", // Angel Earrings
    "Guards against Petrification.", // Gold Anklet
    "Guards against Sleep.", // Twist Headband
    "Guards against Silence.", // White Cape
    "Guards against Darkness.", // Silver Glasses
    "Guards against Poison.", // Star Pendant
    "Guards against Confusion.", // Black Choker
    "Guards against Berserk.", // Potpourri
    "Guards against Curse.", // Gris-Gris Bag
    "Guards against Pointless.", // Pearl Necklace
    "Guards against Slow.", // Pretty Orb
    "Guards against Stop.", // Dragonfly Orb
    "Guards against Silence and Darkness.", // Beaded Brooch
    "Guards against Poison and Sleep.", // Glass Buckle
    "Guards against Confusion and Berserk.", // Faerie Earrings
    "Guards against Slow and Stop.", // Kinesis Badge
    "Guards against Petrification and Death.", // Safety Bit
    "Guards against all status ailments.", // Ribbon
    "Casts Shell and Protect when HP is low.", // Wall Ring
    "Guards against Itchy.", // Favorite Outfit
    "Raises the frequency of random enemy encounters.", // Lure Bracer
    "Casts Regen when HP is low.", // Regen Bangle
    "Casts Haste when HP is low.", // Haste Bangle
    "Generates constant Shell effect.", // Moon Bracer
    "Generates constant Protect effect.", // Shining Bracer
    "Generates constant Reflect effect.", // Star Bracer
    "Generates constant Shell and Protect effects.", // Defense Bracer
    "Generates constant Regen effect.", // Recovery Bracer
    "Generates constant Haste effect. User can cast Hastega.", // Speed Bracer
    "Use Swordplay abilities learned as a Warrior.", // Sword Lore
    "Use Bushido abilities learned as a Samurai.", // Bushido Lore
    "Use Arcana abilities learned as a Dark Knight.", // Arcane Lore
    "Use Instinct abilities learned as a Berserker.", // Nature's Lore
    "Use Black Magic abilities learned as a Black Mage.", // Black Lore
    "Use White Magic abilities learned as a White Mage.", // White Lore
    "Cuts the time required for Swordplay by 40%.", // Sword Tome
    "Cuts the time required for Bushido by 40%.", // Bushido Tome
    "Cuts the time required for Instinct by 40%.", // Nature's Tome
    "Cuts the time required for Arcana by 40%.", // Arcane Tome
    "White Magic requires 40% less time. User can cast Osmose.", // White Tome
    "Black Magic requires 40% less time. User can cast Osmose.", // Black Tome
    "Act at the beginning of battle. User can cast Haste.", // Sprint Shoes
    "Triples the amount of AP earned.", // AP Egg
    "Automatically recover HP while walking.", // Cat's Bell
    "Automatically recover MP while walking.", // Wizard Bracelet
    "Eliminates random enemy encounters.", // Charm Bangle
    "Halves MP cost during battle.", // Gold Hairpin
    "Strengthens spells but doubles their MP cost.", // Soul of Thamasa
    "Leblanc's secret weapon. Dated, but still good for a high.", // Heady Perfume
    "Protects against all status ailments, but it's Hypello, so...", // Shmooth Shailing
    "Tobli's guide to getting all one's desires at twice the speed.", // Key to Success
    "Dramatically increases magic power...but what's the point?", // Minerva's Plate
    "Provides incredible defense but is miserably heavy.", // Adamantite
    "Adds all elements to attacks. Turns elemental damage to HP.", // Force of Nature
    "When all seems hopeless, its power, and its horror, are released.", // Cat Nip
    "Forged in the belief that power is but a number.", // Iron Duke
    "Insignia of magic. Reduces MP cost to zero during battle.", // Ragnarok
    "Insignia of health. Allows max HP to exceed 9999.", // Enterprise
    "Insignia of destruction. Allows max damage to exceed 9999.", // Invincible
];

/// In the order of `names::ITEMS`.
#[rustfmt::skip]
pub const ITEMS: [&str; 68] = [
    "Restores 200 HP to one character.", // Potion
    "Restores 1000 HP to one character.", // Hi-Potion
    "Fully restores HP to one character.", // X-Potion
    "Restores 2000 HP to each character.", // Mega-Potion
    "Restores 100 MP to one character.", // Ether
    "Restores 500 MP to one character.", // Turbo Ether
    "Revives one character from KO.", // Phoenix Down
    "Revives the party from KO.", // Mega Phoenix
    "Fully restores one character's HP and MP.", // Elixir
    "Fully restores the party's HP and MP.", // Megalixir
    "Cures Poison.", // Antidote
    "Cures Petrification.", // Soft
    "Cures Darkness.", // Eye Drops
    "Cures Silence.", // Echo Screen
    "Cures Curse, Itchy, and Pointless.", // Holy Water
    "Cures all status ailments.", // Remedy
    "Damages all enemies.", // Budget Grenade
    "Damages all enemies.", // Grenade
    "Damages all enemies.", // L-Bomb
    "Damages all enemies.", // M-Bomb
    "Damages all enemies.", // S-Bomb
    "Inflicts damage and Sleep on all enemies.", // Sleep Grenade
    "Inflicts damage and Silence on all enemies.", // Silence Grenade
    "Inflicts damage and Darkness on all enemies.", // Dark Grenade
    "Inflicts damage and Petrification on all enemies.", // Petrify Grenade
    "Deals fire damage to one enemy.", // Bomb Fragment
    "Deals fire damage to one enemy.", // Bomb Core
    "Deals fire damage to all enemies.", // Fire Gem
    "Deals ice damage to one enemy.", // Antarctic Wind
    "Deals ice damage to one enemy.", // Arctic Wind
    "Deals ice damage to all enemies.", // Ice Gem
    "Deals lightning damage to one enemy.", // Electro Marble
    "Deals lightning damage to one enemy.", // Lightning Marble
    "Deals lightning damage to all enemies.", // Lightning Gem
    "Deals water damage to one enemy.", // Fish Scale
    "Deals water damage to one enemy.", // Dragon Scale
    "Deals water damage to all enemies.", // Water Gem
    "Reduces HP of all enemies by 1/4.", // Shadow Gem
    "Deals non-elemental damage to one enemy.", // Shining Gem
    "Deals holy damage to one enemy.", // Blessed Gem
    "Deals non-elemental damage to all enemies.", // Supreme Gem
    "Inflicts damage and Poison on one enemy.", // Poison Fang
    "Delays the actions of one enemy.", // Silver Hourglass
    "Delays the actions of all enemies.", // Gold Hourglass
    "Casts Doom on one enemy.", // Candle of Life
    "Sometimes inflicts Death on one enemy.", // Farplane Shadow
    "Deals major damage to all enemies.", // Dark Matter
    "Casts Haste on one character.", // Chocobo Feather
    "Casts Haste on the party.", // Chocobo Wing
    "Casts Shell on the party.", // Lunar Curtain
    "Casts Protect on the party.", // Light Curtain
    "Casts Reflect on the party.", // Star Curtain
    "Casts Regen on the party.", // Healing Spring
    "Absorbs MP from one enemy.", // Mana Spring
    "Absorbs HP from one enemy.", // Stamina Spring
    "Absorbs HP and MP from one enemy.", // Soul Spring
    "Negates all spell effects on one enemy.", // Dispel Tonic
    "Doubles the max HP of one character.", // Stamina Tablet
    "Doubles the max MP of one character.", // Mana Tablet
    "Doubles the party's max HP.", // Stamina Tonic
    "Doubles the party's max MP.", // Mana Tonic
    "Reduces the MP cost of one character to 0.", // Twin Stars
    "Reduces the party's MP cost to 0.", // Three Stars
    "Nullifies physical and magical damage to one character.", // Hero Drink
    "If you give it to a chocobo...", // Gysahl Greens
    "If you give it to a chocobo...", // Sylkis Greens
    "If you give it to a chocobo...", // Mimett Greens
    "If you give it to a chocobo...", // Pahsana Greens
];

/// In the order of `names::KEY_ITEMS`.
#[rustfmt::skip]
pub const KEY_ITEMS: [&str; 72] = [
    "Appears to be part of some kind of record.", // Crimson Sphere 1
    "Appears to be part of some kind of record.", // Crimson Sphere 2
    "Appears to be part of some kind of record.", // Crimson Sphere 3
    "Appears to be part of some kind of record.", // Crimson Sphere 4
    "Appears to be part of some kind of record.", // Crimson Sphere 5
    "Appears to be part of some kind of record.", // Crimson Sphere 6
    "Appears to be part of some kind of record.", // Crimson Sphere 7
    "Appears to be part of some kind of record.", // Crimson Sphere 8
    "Appears to be part of some kind of record.", // Crimson Sphere 9
    "Appears to be part of some kind of record.", // Crimson Sphere 10
    "Teaches the letter \"A\" in Al Bhed.", // Al Bhed Primer I
    "Teaches the letter \"B\" in Al Bhed.", // Al Bhed Primer II
    "Teaches the letter \"C\" in Al Bhed.", // Al Bhed Primer III
    "Teaches the letter \"D\" in Al Bhed.", // Al Bhed Primer IV
    "Teaches the letter \"E\" in Al Bhed.", // Al Bhed Primer V
    "Teaches the letter \"F\" in Al Bhed.", // Al Bhed Primer VI
    "Teaches the letter \"G\" in Al Bhed.", // Al Bhed Primer VII
    "Teaches the letter \"H\" in Al Bhed.", // Al Bhed Primer VIII
    "Teaches the letter \"I\" in Al Bhed.", // Al Bhed Primer IX
    "Teaches the letter \"J\" in Al Bhed.", // Al Bhed Primer X
    "Teaches the letter \"K\" in Al Bhed.", // Al Bhed Primer XI
    "Teaches the letter \"L\" in Al Bhed.", // Al Bhed Primer XII
    "Teaches the letter \"M\" in Al Bhed.", // Al Bhed Primer XIII
    "Teaches the letter \"N\" in Al Bhed.", // Al Bhed Primer XIV
    "Teaches the letter \"O\" in Al Bhed.", // Al Bhed Primer XV
    "Teaches the letter \"P\" in Al Bhed.", // Al Bhed Primer XVI
    "Teaches the letter \"Q\" in Al Bhed.", // Al Bhed Primer XVII
    "Teaches the letter \"R\" in Al Bhed.", // Al Bhed Primer XVIII
    "Teaches the letter \"S\" in Al Bhed.", // Al Bhed Primer XIX
    "Teaches the letter \"T\" in Al Bhed.", // Al Bhed Primer XX
    "Teaches the letter \"U\" in Al Bhed.", // Al Bhed Primer XXI
    "Teaches the letter \"V\" in Al Bhed.", // Al Bhed Primer XXII
    "Teaches the letter \"W\" in Al Bhed.", // Al Bhed Primer XXIII
    "Teaches the letter \"X\" in Al Bhed.", // Al Bhed Primer XXIV
    "Teaches the letter \"Y\" in Al Bhed.", // Al Bhed Primer XXV
    "Teaches the letter \"Z\" in Al Bhed.", // Al Bhed Primer XXVI
    "Led Yuna to become a sphere hunter.", // New Beginnings Sphere
    "Found in the Floating Ruins at Gagazet.", // Gagazet Sphere
    "Half of a sphere, found in the Zanarkand Ruins.", // Sphere Fragment
    "Formerly hidden away in Kilika Temple.", // Awesome Sphere
    "Left behind by Leblanc's gang.", // Leblanc's Sphere
    "Composed of two sphere fragments.", // Reassembled Sphere
    "Recorded by Logos in the Bevelle Underground.", // Logos's Sphere
    "Recorded by Ormi in the Bevelle Underground.", // Ormi's Sphere
    "Found by Logos in the Bevelle Underground.", // Gaol Sphere
    "A sphere from Lucil.", // Nooj's Sphere
    "A sphere from Rin.", // Gippal's Sphere
    "Found in Guadosalam.", // Baralai's Sphere
    "Found inside Paine's sphere recorder.", // Paine's Sphere
    "A sphere from Beclem.", // War Buddy Sphere
    "Found on Besaid Island.", // Besaid Sphere
    "Courtesy of Leblanc's goons.", // Syndicate Uniform (S)
    "Courtesy of Leblanc's goons.", // Syndicate Uniform (M)
    "Courtesy of Leblanc's goons.", // Syndicate Uniform (L)
    "Letter from Gippal to Nhadala.", // Letter of Introduction
    "May be useful for repairing machines.", // How to Repair with Soul
    "May be useful for repairing machines.", // The Spirit of Recycling
    "May be useful for repairing machines.", // The ABCs of Repair
    "May be useful for repairing machines.", // Repairing for Dummies
    "May be useful for repairing machines.", // Everyman's Repair Manual
    "Engraved with the emblem of Besaid.", // Besaid Key
    "Found in the desert.", // Desert Key
    "Enables Floral Fallal to learn Break Damage Limit.", // Twilight Rain
    "Enables Floral Fallal to learn Break HP Limit.", // Aurora Rain
    "Enables Machina Maw to learn Break Damage Limit.", // Machina Booster
    "Enables Machina Maw to learn Break HP Limit.", // Machina Reactor
    "Enables Full Throttle to learn Break Damage Limit.", // Victor Primoris
    "Enables Full Throttle to learn Break HP Limit.", // Corpus Invictus
    "Allows bearer to ride hovers at a reduced fare.", // Calm Lands Discount Pass
    "Allows bearer to ride hovers free of charge.", // Calm Lands Free Pass
    "Enables Songstress to learn MP Mambo.", // Magical Dances, Vol. I
    "Enables Songstress to learn Magical Masque.", // Magical Dances, Vol. II
];

/// Commands from `0x3000`, those of creatures from `0x4000`, and auto-abilities from `0x8000`, by number.
#[rustfmt::skip]
pub const ABILITIES: &[(u16, &str)] = &[
    (0x300A, "Attack with bullets containing fiend skills."), // Blue Bullet
    (0x301F, "Use Warrior skills."), // Swordplay
    (0x3020, "Use Samurai skills."), // Bushido
    (0x3021, "Use Dark Knight skills."), // Arcana
    (0x3022, "Use Berserker skills."), // Instinct
    (0x3023, "Cast Black Magic spells."), // Black Magic
    (0x3024, "Cast White Magic spells."), // White Magic
    (0x302C, "Attack one enemy."), // Attack
    (0x302D, "Attack one enemy."), // Attack
    (0x302E, "Attack one enemy."), // Attack
    (0x302F, "Attack one enemy."), // Attack
    (0x3030, "Attack one enemy."), // Attack
    (0x3031, "Attack one enemy."), // Attack
    (0x3032, "Press the button repeatedly during allotted time for multiple hits."), // Trigger Happy
    (0x3033, "Damage one enemy."), // Potshot
    (0x3034, "Damage one enemy regardless of its Defense."), // Cheap Shot
    (0x3035, "Inflict magical damage on one enemy."), // Enchanted Ammo
    (0x3036, "Inflict damage on one enemy's MP."), // Target MP
    (0x3037, "Reduce one enemy's HP by 1/4."), // Quarter Pounder
    (0x3038, "Damage one enemy according to the user's EXP level."), // On the Level
    (0x3039, "Critically damage one enemy."), // Burst Shot
    (0x303A, "Deal greater damage to enemies with high Defense."), // Table-turner
    (0x303B, "Damage all enemies."), // Scattershot
    (0x303C, "Critically damage all enemies."), // Scatterburst
    (0x303D, "View detailed information about one enemy."), // Scan
    (0x303E, "Deal quadruple damage to Helms."), // Shell Cracker
    (0x303F, "Deal quadruple damage to Birds and Wasps."), // Anti-Aircraft
    (0x3040, "Deal quadruple damage to Lupines."), // Silver Bullet
    (0x3041, "Deal quadruple damage to Flans."), // Flan Eater
    (0x3042, "Deal quadruple damage to Elementals."), // Elementillery
    (0x3043, "Deal quadruple damage to Reptiles."), // Killasaurus
    (0x3044, "Deal quadruple damage to Drakes."), // Drake Slayer
    (0x3045, "Deal quadruple damage to Machina."), // Dismantler
    (0x3046, "Deal quadruple damage to Mechs."), // Mech Destroyer
    (0x3047, "Deal quadruple damage to Imps and Evil Eyes."), // Demon Muzzle
    (0x304B, "Absorb HP and MP from one enemy."), // Absorb
    (0x304E, "Cast Shell and Protect on the party."), // Mighty Guard
    (0x3058, "Combine two items with various results."), // Mix
    (0x3059, "Use a spare Potion that you tucked away."), // Potion
    (0x305A, "Use a spare Hi-Potion that you tucked away."), // Hi-Potion
    (0x305B, "Use a spare Mega-Potion that you tucked away."), // Mega-Potion
    (0x305C, "Use a spare X-Potion that you tucked away."), // X-Potion
    (0x305D, "Use a spare Remedy that you tucked away."), // Remedy
    (0x305E, "Use a spare Dispel Tonic that you tucked away."), // Dispel Tonic
    (0x305F, "Use a spare Phoenix Down that you tucked away."), // Phoenix Down
    (0x3060, "Use a spare Mega Phoenix that you tucked away."), // Mega Phoenix
    (0x3061, "Use a spare Ether that you tucked away."), // Ether
    (0x3062, "Use a spare Elixir that you tucked away."), // Elixir
    (0x3063, "Cast Berserk, Haste, Shell, and Protect on the party."), // Assault
    (0x3064, "Take less physical damage until next turn."), // Sentinel
    (0x3065, "Damage one enemy and lower its Strength."), // Power Break
    (0x3066, "Damage one enemy and lower its Defense."), // Armor Break
    (0x3067, "Damage one enemy and lower its Magic."), // Magic Break
    (0x3068, "Damage one enemy and lower its Magic Defense."), // Mental Break
    (0x3069, "Deal fire damage to one enemy."), // Flametongue
    (0x306A, "Deal ice damage to one enemy."), // Ice Brand
    (0x306B, "Deal lightning damage to one enemy."), // Thunder Blade
    (0x306C, "Deal water damage to one enemy."), // Liquid Steel
    (0x306D, "Deal gravity damage to one enemy."), // Demi Sword
    (0x306E, "Deal holy damage to one enemy."), // Excalibur
    (0x306F, "Damage one enemy and delay its action."), // Delay Attack
    (0x3070, "Damage one enemy and greatly delay its action."), // Delay Buster
    (0x3071, "Attack one enemy, dealing greater damage when HP is low."), // Mirror of Equity
    (0x3072, "Inflict MP damage on one enemy."), // Magicide
    (0x3073, "Halt the pending action of one enemy."), // Dismissal
    (0x3074, "Revert one enemy's attributes to normal levels."), // Fingersnap
    (0x3075, "Damage one enemy."), // Sparkler
    (0x3076, "Damage all enemies."), // Fireworks
    (0x3077, "Deal increasing damage as you defeat more enemies."), // Momentum
    (0x3078, "Instantly defeat all enemies. Sometimes fails."), // Shin-Zantetsu
    (0x3079, "Raise the user's Strength and Accuracy."), // Nonpareil
    (0x307A, "Cast Shell and Protect on the user."), // No Fear
    (0x307B, "Restore HP and cure user of status ailments."), // Clean Slate
    (0x307C, "Raise Evasion and cast Haste on the user."), // Hayate
    (0x307D, "Attack by throwing gil."), // Spare Change
    (0x307E, "Instantly defeat one enemy. Sometimes fails."), // Zantetsu
    (0x307F, "Sacrifice HP to damage all enemies."), // Darkness
    (0x3080, "Sacrifice life to heavily damage one enemy."), // Charon
    (0x3081, "Absorb HP from one enemy."), // Drain
    (0x3082, "Reduce the HP of all enemies by 1/4."), // Demi
    (0x3083, "Confuse one enemy."), // Confuse
    (0x3084, "Petrify one enemy."), // Break
    (0x3085, "Poison all enemies."), // Bio
    (0x3086, "Doom one enemy. Enemy is KO'd when the count reaches 0."), // Doom
    (0x3087, "Instantly defeat one enemy. Sometimes fails."), // Death
    (0x3088, "Damage all enemies."), // Black Sky
    (0x3089, "Boost the user's Strength but lose control of her actions."), // Berserk
    (0x308A, "Double the user's max HP."), // Howl
    (0x308B, "Halve one enemy's HP."), // Cripple
    (0x308C, "Heavily damage one enemy. Often fails."), // Mad Rush
    (0x308D, "Damage one enemy and nullify Shell, Protect, and Reflect."), // Crackdown
    (0x308E, "Instantly defeat one enemy. Sometimes fails."), // Eject
    (0x308F, "Damage one enemy and lower its Accuracy and Evasion."), // Unhinge
    (0x3090, "Inflict damage and Slow on one enemy."), // Intimidate
    (0x3091, "Inflict damage and Poison on one enemy."), // Envenom
    (0x3092, "Damage one enemy according to the user's current HP."), // Hurt
    (0x3093, "Inflict Darkness on all enemies while dancing."), // Darkness Dance
    (0x3094, "Inflict Silence on all enemies while dancing."), // Samba of Silence
    (0x3095, "Reduce the party's MP cost to 0 while dancing."), // MP Mambo
    (0x3096, "Nullify magical attacks against the party while dancing."), // Magical Masque
    (0x3097, "Inflict Sleep on all enemies while dancing."), // Sleepy Shuffle
    (0x3098, "Double the party's max HP while dancing."), // Carnival Cancan
    (0x3099, "Inflict Slow on all enemies while dancing."), // Slow Dance
    (0x309A, "Inflict Stop on all enemies while dancing."), // Brake-dance
    (0x309B, "Sustain a Haste effect on the party while dancing."), // Jitterbug
    (0x309C, "The party inflicts critical hits while you dance."), // Dirty Dancing
    (0x309D, "Raise the party's Strength."), // Battle Cry
    (0x309E, "Raise the party's Defense."), // Cantus Firmus
    (0x309F, "Raise the party's Magic."), // Esoteric Melody
    (0x30A0, "Raise the party's Magic Defense."), // Disenchant
    (0x30A1, "Raise the party's Accuracy."), // Perfect Pitch
    (0x30A2, "Raise the party's Evasion."), // Matador's Song
    (0x30A3, "Raise the user's Magic."), // Focus
    (0x30A4, "Absorb MP from one enemy."), // MP Absorb
    (0x30A5, "Deal fire damage to one or all enemies."), // Fire
    (0x30A6, "Deal ice damage to one or all enemies."), // Blizzard
    (0x30A7, "Deal lightning damage to one or all enemies."), // Thunder
    (0x30A8, "Deal water damage to one or all enemies."), // Water
    (0x30A9, "Deal fire damage to one or all enemies."), // Fira
    (0x30AA, "Deal ice damage to one or all enemies."), // Blizzara
    (0x30AB, "Deal lightning damage to one or all enemies."), // Thundara
    (0x30AC, "Deal water damage to one or all enemies."), // Watera
    (0x30AD, "Deal fire damage to one or all enemies."), // Firaga
    (0x30AE, "Deal ice damage to one or all enemies."), // Blizzaga
    (0x30AF, "Deal lightning damage to one or all enemies."), // Thundaga
    (0x30B0, "Deal water damage to one or all enemies."), // Waterga
    (0x30B1, "Restore a little HP to the party."), // Pray
    (0x30B2, "Restore some HP to the user."), // Vigor
    (0x30B3, "Restore a little HP to one or all party members."), // Cure
    (0x30B4, "Restore some HP to one or all party members."), // Cura
    (0x30B5, "Restore a lot of HP to one or all party members."), // Curaga
    (0x30B6, "Gradually restore one character's HP over time."), // Regen
    (0x30B7, "Cure one character's status ailments."), // Esuna
    (0x30B8, "Negate all spell effects on one enemy."), // Dispel
    (0x30B9, "Revive one KO'd character."), // Life
    (0x30BA, "Revive one KO'd character and fully restore HP."), // Full-Life
    (0x30BB, "Reduce magical damage inflicted on the party."), // Shell
    (0x30BC, "Reduce physical damage inflicted on the party."), // Protect
    (0x30BD, "Deflect spells cast at the party back at the enemy."), // Reflect
    (0x30BE, "Fully restore one character's HP and cure status ailments."), // Full-Cure
    (0x30BF, "Steal items from one enemy."), // Steal
    (0x30C0, "Steal gil from one enemy."), // Pilfer Gil
    (0x30C1, "Inflict Stop on one enemy."), // Borrowed Time
    (0x30C2, "Steal HP from one enemy."), // Pilfer HP
    (0x30C3, "Steal MP from one enemy."), // Pilfer MP
    (0x30C4, "Always steal items from one enemy."), // Sticky Fingers
    (0x30C5, "Steal rare items from one enemy."), // Master Thief
    (0x30C6, "Inflict Berserk on one enemy."), // Soul Swipe
    (0x30C7, "Cause one enemy to flee from battle."), // Steal Will
    (0x30C8, "Aid the party's escape from battle."), // Flee
    (0x30C9, "Inflict fire damage and sometimes Darkness on one enemy."), // Kogoro Blaze
    (0x30CA, "Inflict ice damage and sometimes Stop on one enemy."), // Kogoro Freeze
    (0x30CB, "Inflict lightning dmg. and sometimes Berserk on one enemy."), // Kogoro Shock
    (0x30CC, "Inflict water damage and sometimes Sleep on one enemy."), // Kogoro Deluge
    (0x30CD, "Instantly defeat one enemy. Sometimes fails."), // Kogoro Strike
    (0x30CE, "Inflict damage and Doom on one enemy."), // Doom Kogoro
    (0x30CF, "Restore HP to one character."), // Kogoro Cure
    (0x30D0, "Cure one character of all status ailments."), // Kogoro Remedy
    (0x30D1, "Deal holy damage to one enemy."), // Holy Kogoro
    (0x30D2, "Call Kogoro's friends to gang up on one enemy."), // Pound!
    (0x30D3, "Inflict damage and Darkness on one enemy."), // Ghiki Gouge
    (0x30D4, "Inflict damage and Silence on one enemy."), // Ghiki Gag
    (0x30D5, "Steal items and damage one enemy."), // Mugger Ghiki
    (0x30D6, "Inflict damage and Berserk on one enemy."), // Pesky Ghiki
    (0x30D7, "Inflict damage and delay the actions of one enemy."), // Bully Ghiki
    (0x30D8, "Restore HP to one character."), // Ghiki Pep
    (0x30D9, "Cure one character of all status ailments."), // Ghiki Meds
    (0x30DA, "Raise one character's Strength and Defense."), // Ghiki Cheer
    (0x30DB, "Steal gil and damage one enemy."), // Sneaky Ghiki
    (0x30DC, "Call Ghiki's friends to gang up on one enemy."), // Swarm, Swarm!
    (0x30DD, "Inflict damage and Poison on one enemy."), // Poison Flurry
    (0x30DE, "Inflict damage and Petrification on one enemy."), // Stone Flurry
    (0x30DF, "Instantly defeat one enemy. Sometimes fails."), // Death Flurry
    (0x30E0, "Restore one character's HP and cast Protect."), // Flurry Guard
    (0x30E1, "Restore one character's HP and cast Haste."), // Flurry Speed
    (0x30E2, "Restore one character's HP and cast Shell."), // Flurry Shield
    (0x30E3, "Restore some HP to the party."), // HP Flurry
    (0x30E4, "Cure one character of all status ailments."), // Recovery Flurry
    (0x30E5, "Instantly defeat one enemy. Sometimes fails."), // Carrier Flurry
    (0x30E6, "Call Flurry's friends to gang up on one enemy."), // Maulwings!
    (0x30E7, "Spin slots to deal physical damage."), // Attack Reels
    (0x30E8, "Spin slots to deal magical damage."), // Magic Reels
    (0x30E9, "Spin slots to trigger various item skills."), // Item Reels
    (0x30EA, "Spin slots to trigger various skills."), // Random Reels
    (0x30EB, "Damage one enemy by rolling two dice."), // Two Dice
    (0x30EC, "Damage all enemies by rolling four dice."), // Four Dice
    (0x30ED, "Raise the user's Luck."), // Luck
    (0x30EE, "Raise the party's Luck."), // Felicity
    (0x30EF, "Inflict Confusion on all enemies."), // Tantalize
    (0x30F0, "Offer gil to persuade one enemy to leave the battle."), // Bribe
    (0x30F1, "Cure one character of status ailments and restore HP."), // Moogle Cure
    (0x30F2, "Cast Haste and Regen on one character."), // Moogle Regen
    (0x30F3, "Cast Shell and Protect on one character."), // Moogle Wall
    (0x30F4, "Revive one KO'd character and fully restore HP and MP."), // Moogle Life
    (0x30F5, "Restore HP and cure the party's status ailments."), // Moogle Cureja
    (0x30F6, "Cast Haste and Regen on the party."), // Moogle Regenja
    (0x30F7, "Cast Shell and Protect on the party."), // Moogle Wallja
    (0x30F8, "Revive all party members and fully restore HP and MP."), // Moogle Lifeja
    (0x30F9, "Restore MP to one character."), // Moogle Jolt
    (0x30FA, "Damage one enemy."), // Moogle Beam
    (0x30FB, "Fire damage to enemies. Sometimes Poison/Petrification."), // Cait Fire
    (0x30FC, "Ice damage to enemies. Sometimes Poison/Petrification."), // Cait Blizzard
    (0x30FD, "Lightning dmg. to enemies. Sometimes Poison/Petrification."), // Cait Thunder
    (0x30FE, "Water damage to enemies. Sometimes Poison/Petrification."), // Cait Water
    (0x30FF, "Lower Strength of all enemies."), // Power Eraser
    (0x3100, "Lower Defense of all enemies."), // Armor Eraser
    (0x3101, "Lower Magic of all enemies."), // Magic Eraser
    (0x3102, "Lower Magic Defense of all enemies."), // Mental Eraser
    (0x3103, "Lower Evasion of all enemies."), // Speed Eraser
    (0x3104, "Instantly defeat all enemies. Sometimes fails."), // PuPu Platter
    (0x3105, "Inflict damage and Sleep on one enemy."), // Sleep Knife
    (0x3106, "Inflict damage and Darkness on one enemy."), // Dark Knife
    (0x3107, "Inflict damage and Silence on one enemy."), // Silence Knife
    (0x3108, "Inflict damage and Poison on one enemy."), // Poison Knife
    (0x3109, "Inflict damage and Berserk on one enemy."), // Berserk Knife
    (0x310A, "Inflict damage and Stop on one enemy."), // Stop Knife
    (0x310B, "Inflict damage and Petrification on one enemy."), // Stone Knife
    (0x310C, "Instantly defeat one enemy. Sometimes fails."), // Arsenic Knife
    (0x310D, "Lower one enemy's Strength, Defense, Magic and Magic Def."), // Quartet Knife
    (0x310E, "Inflict heavy damage on one enemy."), // Cactling Gun
    (0x310F, "Unleash a chain of fire attacks on all enemies."), // Heat Whirl
    (0x3110, "Unleash a chain of ice attacks on all enemies."), // Ice Whirl
    (0x3111, "Unleash a chain of lightning attacks on all enemies."), // Electric Whirl
    (0x3112, "Unleash a chain of water attacks on all enemies."), // Aqua Whirl
    (0x3113, "Guard fully against physical attacks."), // Shield
    (0x3114, "Guard fully against magical attacks."), // Barrier
    (0x3115, "View detailed information about one enemy."), // Libra
    (0x3116, "Unleash a chain of non-elemental attacks on all enemies."), // Flare Whirl
    (0x3117, "Revive the party from KO."), // All-Life
    (0x3118, "Inflict heavy damage on all enemies."), // Great Whirl
    (0x3119, "Restore the party's HP."), // White Pollen
    (0x311A, "Gradually restore the party's HP over time."), // White Honey
    (0x311B, "Reduce magical damage inflicted on the party."), // Hard Leaves
    (0x311C, "Reduce physical damage inflicted on the party."), // Tough Nuts
    (0x311D, "Deflect spells cast at the party back at the enemy."), // Mirror Petals
    (0x311E, "Cast Haste on the party."), // Floral Rush
    (0x311F, "Damage all enemies and lower their Strength."), // Floral Bomb
    (0x3120, "Damage all enemies and lower their Defense."), // Fallal Bomb
    (0x3121, "Damage all enemies and lower their Magic."), // Floral Magisol
    (0x3122, "Damage all enemies and lower their Magic Defense."), // Fallal Magisol
    (0x3123, "Damage one enemy."), // Right Stigma
    (0x3124, "Inflict damage and Sleep on all enemies."), // Dream Pollen
    (0x3125, "Inflict damage and Berserk on all enemies."), // Mad Seeds
    (0x3126, "Inflict damage and Slow on all enemies."), // Sticky Honey
    (0x3127, "Halve the HP of all enemies."), // Halfdeath Petals
    (0x3128, "Inflict damage and Poison on all enemies."), // Poison Leaves
    (0x3129, "Instantly defeat one enemy. Sometimes fails."), // Death Petals
    (0x312A, "Inflict damage and Petrification on all enemies."), // Ash Floralysis
    (0x312B, "Inflict damage and Confusion on all enemies."), // Panic Floralysis
    (0x312C, "Inflict damage and Stop on all enemies."), // Congealed Honey
    (0x312D, "Inflict damage, Silence, and Darkness on all enemies."), // Silent White
    (0x312E, "Damage one enemy."), // Left Stigma
    (0x312F, "Attack one enemy."), // Attack
    (0x3130, "Instantly defeat one enemy. Sometimes fails."), // Death Missile
    (0x3131, "Inflict damage and Poison on one enemy."), // Bio Missile
    (0x3132, "Inflict damage and Petrification on one enemy."), // Break Missile
    (0x3133, "Inflict damage and Berserk on one enemy."), // Berserk Missile
    (0x3134, "Inflict damage and Stop on one enemy."), // Stop Missile
    (0x3135, "Inflict damage and Confusion on one enemy."), // Confuse Missile
    (0x3136, "Damage all enemies."), // Shockwave
    (0x3137, "Damage all enemies and delay their actions."), // Shockstorm
    (0x3138, "Revive one KO'd character."), // Revival
    (0x3139, "Damage all enemies."), // Vajra
    (0x313A, "Damage one enemy."), // Homing Ray
    (0x313B, "Restore HP to one character."), // HP Repair
    (0x313C, "Restore MP to one character."), // MP Repair
    (0x313D, "Damage one enemy."), // Howitzer
    (0x313E, "Inflict damage and Sleep on one enemy."), // Sleep Shell
    (0x313F, "Inflict damage and Slow on one enemy."), // Slow Shell
    (0x3140, "Damage one enemy and lower its Strength."), // Anti-Power Shell
    (0x3141, "Damage one enemy and lower its Defense."), // Anti-Armor Shell
    (0x3142, "View detailed information about one enemy."), // Scan
    (0x3143, "Cast Shell on the party."), // Shellter
    (0x3144, "Cast Protect on the party."), // Protector
    (0x3145, "Damage one enemy."), // Homing Ray
    (0x3146, "Restore HP to one character."), // HP Repair
    (0x3147, "Restore MP to one character."), // MP Repair
    (0x3148, "Damage one enemy."), // Howitzer
    (0x3149, "Inflict damage and Darkness on one enemy."), // Blind Shell
    (0x314A, "Inflict damage and Silence on one enemy."), // Silence Shell
    (0x314B, "Damage one enemy and lower its Magic."), // Anti-Magic Shell
    (0x314C, "Damage one enemy and lower its Magic Defense."), // Anti-Mental Shell
    (0x314D, "Cast Haste on the party."), // Booster
    (0x314E, "Raise one character's Strength."), // Offense
    (0x314F, "Raise one character's Defense."), // Defense
    (0x3150, "Deal fire damage to one enemy."), // Aestus
    (0x3151, "Deal ice damage to one enemy."), // Winterkill
    (0x3152, "Deal lightning damage to one enemy."), // Levin
    (0x3153, "Deal water damage to one enemy."), // Whelmen
    (0x3154, "Reduce one enemy's HP by 3/4."), // Wisenen
    (0x3155, "Deal critical damage to one enemy."), // Fiers
    (0x3156, "Instantly defeat one enemy. Sometimes fails."), // Deeth
    (0x3157, "Deal holy damage to one enemy."), // Assoil
    (0x3158, "Damage and confuse one enemy, plus delay its actions."), // Fright
    (0x3159, "Damage all enemies."), // Sword Dance
    (0x315A, "Inflict damage and Poison on one enemy."), // Venom Wing
    (0x315B, "Inflict damage and Darkness on one enemy."), // Blind Wing
    (0x315C, "Inflict damage and Silence on one enemy."), // Mute Wing
    (0x315D, "Inflict damage and Petrification on one enemy."), // Rock Wing
    (0x315E, "Inflict damage and Sleep on one enemy."), // Lazy Wing
    (0x315F, "Inflict damage and Berserk on one enemy."), // Violent Wing
    (0x3160, "Inflict damage and Stop on one enemy."), // Still Wing
    (0x3161, "Inflict damage and Confusion on one enemy."), // Crazy Wing
    (0x3162, "Restore HP to one character."), // Stamina
    (0x3163, "Restore MP to one character."), // Mettle
    (0x3164, "Revive one KO'd character."), // Reboot
    (0x3165, "Raise the party's Strength."), // Steel Feather
    (0x3166, "Raise the party's Defense."), // Diamond Feather
    (0x3167, "Cast Haste on the party."), // Pumice Feather
    (0x3168, "View detailed information about one enemy."), // Ma'at's Feather
    (0x3169, "Lower the Strength of all enemies."), // White Feather
    (0x316A, "Lower the Defense of all enemies."), // Buckle Feather
    (0x316B, "Lower the Magic of all enemies."), // Cloudy Feather
    (0x316C, "Lower the Magic Defense of all enemies."), // Pointed Feather
    (0x316D, "Restore HP to one character."), // Stamina
    (0x316E, "Restore MP to one character."), // Mettle
    (0x316F, "Revive one KO'd character."), // Reboot
    (0x3170, "Deal non-elemental damage to one enemy."), // Flare
    (0x3171, "Deal non-elemental damage to all enemies."), // Ultima
    (0x3174, "Steal items and damage one enemy."), // Mug
    (0x3176, "Speed up one character."), // Haste
    (0x3177, "Speed up the party."), // Hastega
    (0x3178, "Inflict Darkness on one enemy."), // Blind
    (0x3179, "Inflict Silence on one enemy."), // Silence
    (0x317A, "Inflict Sleep on one enemy."), // Sleep
    (0x317B, "Absorb MP from one enemy."), // Osmose
    (0x31E6, "Damage all enemies."), // Psychic Bomb
    (0x31E7, "Instantly defeat one enemy. Sometimes fails."), // Telekinesis
    (0x31E8, "Damage one enemy."), // Maser Eye
    (0x31E9, "Inflict Silence and Confusion on all enemies."), // Brainstorm
    (0x31EA, "Stop time for everyone except user."), // Time Trip
    (0x31EB, "Raise Accuracy, Evasion and cast Haste on the user."), // Express
    (0x31EC, "Nullify magical attacks against user."), // Magic Guard
    (0x31ED, "Nullify physical attacks against user."), // Physics Guard
    (0x31EE, "Instantly move behind enemy."), // Teleport
    (0x31EF, "Nullify physical and magical attacks against user."), // Excellence
    (0x31F4, "Inflict damage and Confusion on one enemy."), // Spinner
    (0x31F5, "Inflict damage and Confusion on one enemy."), // Spinner
    (0x31F6, "Inflict damage and Confusion on one enemy."), // Spinner
    (0x31F7, "Damage one enemy."), // Popper
    (0x31F8, "Damage one enemy."), // Popper
    (0x31F9, "Damage one enemy."), // Popper
    (0x31FA, "Cure user of status ailments and restore HP."), // Twinkler
    (0x31FB, "Cure user of status ailments and restore HP."), // Twinkler
    (0x31FC, "Cure user of status ailments and restore HP."), // Twinkler
    (0x31FD, "Damage all enemies."), // Fountain
    (0x31FE, "Damage all enemies."), // Fountain
    (0x31FF, "Damage all enemies."), // Fountain
    (0x3200, "Sandals that inflict fire damage."), // Fire Sandals
    (0x3201, "Sandals that inflict ice damage."), // Ice Sandals
    (0x3202, "Sandals that inflict lightning damage."), // Ltng. Sandals
    (0x3203, "Sandals that inflict water damage."), // Water Sandals
    (0x3204, "Sandals that cast Flare and/or cause status ailments."), // Flare Sandals
    (0x3205, "Sandals that cast Ultima and/or cause status ailments."), // Ultima Sandals
    (0x3206, "Inflict fire damage on one enemy."), // Fire Fish
    (0x3207, "Inflict ice damage on one enemy."), // Ice Fish
    (0x3208, "Inflict lightning damage on one enemy."), // Ltng. Fish
    (0x3209, "Inflict water damage on one enemy."), // Water Fish
    (0x320A, "Inflict gravity damage on one enemy."), // Gravity Fish
    (0x320B, "Inflict holy damage on one enemy."), // Holy Fish
    (0x320C, "Inflict damage and Silence on one enemy."), // Silence Mask
    (0x320D, "Inflict damage and Darkness on one enemy."), // Blind Mask
    (0x320E, "Inflict damage and Poison on one enemy."), // Poison Mask
    (0x320F, "Inflict damage and Sleep on one enemy."), // Sleep Mask
    (0x3210, "Inflict damage and Stop on one enemy."), // Stop Mask
    (0x3211, "Inflict damage and Petrification on one enemy."), // Petro Mask
    (0x4010, "Absorb HP from one enemy."), // Drain Attack
    (0x4016, "Inflict damage and Sleep on one enemy."), // Sleep Needle
    (0x4017, "Inflict damage, Sleep and Poison on one enemy."), // Poison Needle
    (0x4018, "Inflict damage, Sleep, Poison and Darkness on one enemy."), // Triple Shock
    (0x4019, "Damage one enemy."), // Seed Cannon
    (0x401B, "Damage one enemy."), // Seed Burst
    (0x401F, "Inflict damage and Darkness on one enemy."), // Umbral Gaze
    (0x4021, "Inflict damage and Slow on one enemy."), // Lingering Gaze
    (0x4022, "Inflict damage and Stop on one enemy."), // Halting Gaze
    (0x4024, "Damage all enemies."), // Sonic Boom
    (0x4025, "Damage all enemies."), // Sonic Storm
    (0x4028, "Inflict damage and Poison on one enemy."), // Supersonic Wave
    (0x4032, "Damage all enemies."), // Pyroplexy
    (0x4034, "Damage one enemy."), // Support Fire
    (0x4036, "Damage all enemies."), // Support Bombardment
    (0x4037, "Inflict damage and remove beneficial effects from all enemies."), // Distortion Wave
    (0x403D, "Damage one enemy."), // Skewer
    (0x4044, "Inflict damage and Berserk and Poison, and lower Str./Def./Mag./Mag. Def. on one enemy."), // Madness
    (0x4045, "Inflict Petrification on all enemies."), // Stone Breath
    (0x4048, "Damage all enemies."), // Reaper
    (0x404F, "Inflict damage and Poison on all enemies."), // Nausea Powder
    (0x4050, "Inflict status ailments on all enemies."), // Pernicious Powder
    (0x4053, "Damage one enemy."), // 1000 Needles
    (0x4056, "Inflict damage and delay the actions of one enemy."), // Blast Punch
    (0x4057, "Damage one enemy."), // Haymaker
    (0x4058, "Inflict Petrification on one enemy."), // Stony Glare
    (0x406C, "Inflict Slow on one enemy."), // Slow
    (0x4077, "Inflict status ailments on all enemies."), // Bad Breath
    (0x4078, "Inflict status ailments on all enemies."), // Really Bad Breath
    (0x4079, "Inflict damage and lower Str./Def./Mag./Mag. Def. of one enemy."), // Gastric Juice
    (0x407A, "Damage one enemy."), // Chomp
    (0x407B, "Inflict damage and lower Str./Def./Mag./Mag. Def. of all enemies."), // Staccato
    (0x407D, "Damage one enemy."), // Blade Rondo
    (0x4081, "Damage one enemy."), // Uppercut
    (0x4082, "Damage all enemies."), // Tyrant Tail
    (0x408F, "Damage one enemy."), // Gatling Seed
    (0x4090, "Inflict fire damage on all enemies."), // Fire Burst
    (0x40AC, "Inflict dmg. and lower Str./Def./Mag./Mag. Def./Acc. and Luck of all enemies."), // Heaven's Cataract
    (0x40B7, "Inflict water damage on all enemies."), // Aqua Breath
    (0x40B8, "Inflict fire damage on one enemy."), // Chaos Flame
    (0x40B9, "Inflict MP damage and Poison on one enemy."), // Gunk
    (0x40BF, "Damage one enemy."), // Full-Auto
    (0x40C0, "Inflict damage and K.O. one enemy."), // Killer Fang
    (0x40C1, "Inflict damage and Petrification on one enemy."), // Poison Fang
    (0x40C2, "Inflict damage and Poison on one enemy."), // Stone Fang
    (0x40C4, "Inflict MP damage on one enemy."), // Mind Fang
    (0x40C7, "Damage one enemy."), // Spider Attack
    (0x40C9, "Inflict dmg./Psn./Stop and lower Str./Mag. of one enemy."), // Gooey End
    (0x40CA, "Damage one enemy."), // Spider Bite
    (0x40CB, "Inflict MP damage on one enemy."), // Mind Pecker
    (0x40CC, "Damage one enemy."), // Impale
    (0x40CD, "Inflict damage and Darkness on one enemy."), // Blackout
    (0x40CE, "Inflict damage and Silence on one enemy."), // Mute
    (0x40CF, "Inflict damage and Poison on one enemy."), // Pollute
    (0x40D0, "Inflict damage and Stop on one enemy."), // Cease and Desist
    (0x40D3, "Damage one enemy."), // Thundering Wave
    (0x40D4, "Inflict damage and Stop on one enemy."), // Beguiling Mire
    (0x40D8, "Deal fire damage on all enemies."), // Flame Breath
    (0x40E4, "Damage one enemy."), // Pirouette Pitch
    (0x40E8, "Damage all enemies."), // Hail of Bullets
    (0x40F3, "Damage all enemies."), // Sonic Fan
    (0x40F4, "Inflict damage and delay the actions of one enemy."), // Mach Fan
    (0x40FF, "Inflict damage and Doom on one enemy."), // Harbinger
    (0x4102, "Inflict MP damage and Stop on one enemy."), // Looming Glacier
    (0x4106, "Inflict damage and Sleep on one enemy."), // Benchwarmer
    (0x4107, "Inflict damage and Darkness on one enemy."), // Night Game
    (0x4108, "Inflict damage and Silence on one enemy."), // Bite the Bullet
    (0x4112, "Damage all enemies."), // Mortar
    (0x4113, "Damage one enemy."), // Grinder
    (0x4115, "Damage one enemy."), // Rippling Chroma
    (0x4117, "Damage all enemies."), // Lightfall
    (0x411D, "Inflict MP damage on one enemy."), // MP Blowout
    (0x4120, "Restore 2000 HP to all allies."), // Mega-Potion
    (0x4150, "Damage all enemies."), // Storm Cannon
    (0x41A4, "Attack one enemy."), // Quick Attack
    (0x41AC, "Inflict damage and nullify magic effects on one enemy."), // Bated Breath
    (0x41AF, "Damage all enemies."), // Bombardment
    (0x41B5, "Inflict lightning damage on all enemies."), // Thunder Breath
    (0x41B7, "Inflict fire damage on all enemies."), // Flame Breath
    (0x41B8, "Inflict ice damage on all enemies."), // Ice Breath
    (0x41C7, "Damage all enemies."), // Sorcery Ray
    (0x41C8, "Damage all enemies."), // Gatling Gun
    (0x41CF, "Damage one enemy."), // Samurai Payback
    (0x41DB, "Raise the user's Strength."), // Strength Up
    (0x41DC, "Raise the user's Defense."), // Defense Up
    (0x41DD, "Raise the user's Magic."), // Magic Up
    (0x41FE, "Damage one enemy."), // Stormin'
    (0x41FF, "Damage all enemies."), // Partyin'
    (0x4201, "Damage one enemy."), // Guess I'll hit ya
    (0x4202, "Damage one enemy."), // Sorry about that
    (0x4203, "Damage one enemy."), // Spiral Cut
    (0x4204, "Raise the user's Str., cast Haste and recover HP."), // Machismo
    (0x4205, "Damage one enemy."), // Blitz Ace
    (0x4206, "Inflict damage and lower Str./Def./Mag./Mag. Def. of one enemy."), // Full Break
    (0x4207, "Inflict damage and delay the actions of all enemies."), // Dragon Fang
    (0x4208, "Defeat one enemy. Sometimes fails."), // Shooting Star
    (0x4209, "Deal fire damage on all enemies."), // T. Fire
    (0x420A, "Deal ice damage on all enemies."), // T. Blizzard
    (0x420B, "Deal lightning damage on all enemies."), // T. Thunder
    (0x420C, "Deal water damage on all enemies."), // T. Water
    (0x420D, "Damage one enemy."), // Jump
    (0x420E, "Damage all enemies."), // Sunshine
    (0x420F, "Damage all enemies."), // Requiem
    (0x4210, "Damage all enemies."), // Clione
    (0x4212, "Inflict water damage and Slow on one enemy."), // Squirt Gun
    (0x4213, "Damage one enemy."), // HEEL Drop
    (0x4214, "Damage all enemies."), // Punishment
    (0x4215, "Damage all enemies."), // Supernova
    (0x4217, "Restore HP to all party members."), // White Wind
    (0x4218, "Cast Protect and Shell on all party members."), // Mighty Guard
    (0x4221, "Damage all enemies."), // Meteor
    (0x4222, "Damage one enemy."), // Blaster
    (0x4225, "Damage one enemy."), // Skullcracker
    (0x4226, "Inflict damage and Confusion on all enemies."), // Ochu Jiggle
    (0x4227, "Inflict MP damage and Sleep on all enemies."), // Ochu Dance
    (0x4228, "Inflict HP and MP damage on all enemies."), // La Niña
    (0x4229, "Inflict HP and MP damage on all enemies."), // Greedy Aura
    (0x422A, "Inflict dmg. and lower Str./Def./Mag./Mag. Def./Acc. and Evasion of all enemies."), // Thanatos Emblem
    (0x422B, "Damage one enemy."), // Body Splash
    (0x422C, "Deal fire damage on all enemies."), // Adamant Breath
    (0x422D, "Damage all enemies."), // Tremor
    (0x422E, "Damage all enemies."), // Triple Play!
    (0x422F, "Damage all enemies."), // Tail Smash
    (0x4230, "Damage all enemies."), // Damocles Photon
    (0x4231, "Damage one enemy."), // Supercollider
    (0x8000, "Act at the beginning of battle."), // First Strike
    (0x8001, "Raises the party's chance of a preemptive strike."), // Initiative
    (0x8002, "Strike back after being physically attacked."), // Counterattack
    (0x8003, "Evade physical attacks and strike back."), // Evade & Counter
    (0x8004, "Strike back after being attacked with magic."), // Magic Counter
    (0x8005, "Strengthens spells but doubles their MP cost."), // Magic Booster
    (0x8006, "Doubles the potency of recovery items."), // Chemist
    (0x8007, "Doubles the potency of elemental items."), // Elementalist
    (0x8008, "Doubles the potency of non-elemental items."), // Physicist
    (0x800B, "Allows max HP to exceed 9999."), // Break HP Limit
    (0x800D, "Allows max damage to exceed 9999."), // Break Dmg. Limit
    (0x800F, "Doubles the amount of gil earned after battle."), // Gillionaire
    (0x8010, "Doubles the number of items earned after battle."), // Double Items
    (0x8011, "Doubles the amount of EXP earned after battle."), // Double EXP
    (0x8012, "Improves the odds of enemies dropping items."), // Item Hunter
    (0x8013, "Cast spells unaffected by enemies' Reflect."), // Piercing Magic
    (0x8014, "Automatically restores HP while walking."), // HP Stroll
    (0x8015, "Automatically restores MP while walking."), // MP Stroll
    (0x8018, "Extends the time allotted for Trigger Happy."), // Trigger Happy Lv.2
    (0x8019, "Extends the time allotted for Trigger Happy."), // Trigger Happy Lv.3
    (0x801A, "Allows user to rotate targets when casting Scan."), // Scan Lv.2
    (0x801B, "Allows user to target party members with Scan."), // Scan Lv.3
    (0x801C, "Reduces MP cost by 1/2."), // Half MP Cost
    (0x801D, "Reduces MP cost to 1."), // One MP Cost
    (0x801E, "Cuts the time required for Fiend Hunter by 40%."), // Fiend Hunter Lv.2
    (0x801F, "Cuts the time required to use Items by 80%."), // Items Lv.2
    (0x8020, "Cuts the time required for Black Magic by 30%."), // Black Magic Lv.2
    (0x8021, "Cuts the time required for Black Magic by half."), // Black Magic Lv.3
    (0x8022, "Cuts the time required for White Magic by 30%."), // White Magic Lv.2
    (0x8023, "Cuts the time required for White Magic by half."), // White Magic Lv.3
    (0x8024, "Cuts the time required for Kogoro to attack by 30%."), // Kogoro Lv.2
    (0x8025, "Cuts the time required for Kogoro to attack by half."), // Kogoro Lv.3
    (0x8026, "Cuts the time required for Ghiki to attack by 30%."), // Ghiki Lv.2
    (0x8027, "Cuts the time required for Ghiki to attack by half."), // Ghiki Lv.3
    (0x8028, "Cuts the time required for Flurry to attack by 30%."), // Flurry Lv.2
    (0x8029, "Cuts the time required for Flurry to attack by half."), // Flurry Lv.3
    (0x802C, "Grants immunity to fire attacks."), // Fireproof
    (0x802D, "Converts fire damage to HP."), // Fire Eater
    (0x8031, "Converts ice damage to HP."), // Ice Eater
    (0x8033, "Reduces lightning damage by half."), // Lightning Ward
    (0x8035, "Converts lightning damage to HP."), // Lightning Eater
    (0x8038, "Grants immunity to water attacks."), // Waterproof
    (0x8039, "Converts water damage to HP."), // Water Eater
    (0x803D, "Converts gravity damage to HP."), // Gravity Eater
    (0x8041, "Converts fire and ice damage to HP."), // Fire/Ice Eater
    (0x8043, "Converts lightning and water damage to HP."), // Ltg./Water Eater
    (0x8045, "Reduces fire, ice, lightning, and water damage by half."), // Tetra Ward
    (0x8046, "Grants immunity to fire, ice, lightning, and water attacks."), // Tetraproof
    (0x8047, "Converts fire, ice, lightning, and water damage to HP."), // Tetra Eater
    (0x8049, "Adds Death to attacks and skills."), // Deathtouch
    (0x804A, "Guards against Death."), // Deathproof
    (0x804B, "Adds Petrification to attacks and skills."), // Stonetouch
    (0x804C, "Guards against Petrification."), // Stoneproof
    (0x804D, "Adds Sleep to attacks and skills."), // Sleeptouch
    (0x804E, "Guards against Sleep."), // Sleepproof
    (0x804F, "Adds Silence to attacks and skills."), // Silencetouch
    (0x8050, "Guards against Silence."), // Silenceproof
    (0x8051, "Adds Darkness to attacks and skills."), // Darktouch
    (0x8052, "Guards against Darkness."), // Darkproof
    (0x8053, "Adds Poison to attacks and skills."), // Poisontouch
    (0x8054, "Guards against Poison."), // Poisonproof
    (0x8055, "Adds Confusion to attacks and skills."), // Confusetouch
    (0x8056, "Guards against Confusion."), // Confuseproof
    (0x805B, "Guards against Curse."), // Curseproof
    (0x805C, "Guards against Pointless."), // Pointlessproof
    (0x805D, "Guards against Itchy."), // Itchproof
    (0x805E, "Adds Slow to attacks and skills."), // Slowtouch
    (0x805F, "Guards against Slow."), // Slowproof
    (0x8060, "Adds Stop to attacks and skills."), // Stoptouch
    (0x8061, "Guards against Stop."), // Stopproof
    (0x8062, "Guards against Silence and Darkness."), // Sense Preserver
    (0x8063, "Guards against Poison and Sleep."), // Health Preserver
    (0x8064, "Guards against Confusion and Berserk."), // Sanity Preserver
    (0x8066, "Guards against Petrification and Death."), // Life Preserver
    (0x8067, "Guards against all status ailments."), // Ribbon
    (0x8068, "Guards against all status ailments."), // Ribbon
    (0x806A, "Automatically casts Shell."), // Auto-Shell
    (0x806B, "Automatically casts Protect."), // Auto-Protect
    (0x806C, "Automatically casts Shell and Protect."), // Auto-Wall
    (0x806E, "Automatically casts Regen."), // Auto-Regen
    (0x806F, "Automatically casts Haste."), // Auto-Haste
    (0x8070, "Always inflict critical hits."), // Critical
    (0x8071, "Cast spells in battle without consuming MP."), // Spellspring
    (0x8072, "Doubles max HP."), // Double HP
    (0x8073, "Triples max HP."), // Triple HP
    (0x8074, "Casts Shell when HP is low."), // SOS Shell
    (0x8075, "Casts Protect when HP is low."), // SOS Protect
    (0x8077, "Casts Regen when HP is low."), // SOS Regen
    (0x8078, "Casts Haste when HP is low."), // SOS Haste
    (0x8079, "Reduces MP cost to 0 when HP is low."), // SOS Spellspring
    (0x807B, "Always inflict critical hits when HP is low."), // SOS Critical
    (0x8080, "Cuts the time required for Black Magic by 40%."), // Turbo Black Magic
    (0x809B, "Casts Shell and Protect when HP is low."), // SOS Wall
    (0x809F, "Guards against all status ailments."), // Ailment Def.
    (0x80A0, "Fire/Ice/Lightning attacks recover HP."), // Tetra Absorb
    (0x80A1, "Damage dealt and HP can exceed 9999."), // Total Limit Break
];
