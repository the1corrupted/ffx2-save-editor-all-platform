# The FFX-2 save format

What `ffx2se-core` knows about saves of *Final Fantasy X-2 HD Remaster*, and how sure each part is.

## Files

| Platform | Size | Contents |
|---|---|---|
| PC (Steam) | 91,808 bytes | save data |
| Switch | 91,816 bytes | Unix time (u32), four zero bytes, save data |

All numbers are little-endian. Offsets below count from the start of the save data.

The save data is a 0x40-byte header for the load screen, then a copy of the game's own `SaveData` structure. So an
offset in Fahrenheit's `savedata.cs` plus 0x40 is the offset here. The structure's size, 0x16660, plus 0x40 is exactly the
size of a PC file.

## Header

| Offset | Size | Contents |
|---|---|---|
| 0x00 | 4 | a running number of the save, not the one in the file name |
| 0x05 | 3 × 1 | the party |
| 0x08 | 3 × 1 | levels of Yuna, Rikku and Paine |
| 0x0B | 1 | chapter, with 1 for the prologue |
| 0x0C | 1 | story completion in percent |
| 0x0D | 3 × 1 | their dresspheres |
| 0x10 | 4 | play time in seconds |
| 0x14 | 4 | gil |
| 0x1A | 2 | checksum |
| 0x20 | 4 | how often the game was finished |

These are copies. The game's own values are further down, and the editor changes both. ffxx2-save-tool changes the play
time only here and gil only further down.

## Checksum

CRC-16/CCITT over 0x40 to 0x1626B, stored at 0x1A and 0x16268. See `crc.rs` for its quirk. The header isn't covered.

## Contents

| Offset | Contents | Checked |
|---|---|---|
| 0x40 | room, last room, spawn points | agrees with Fahrenheit |
| 0xFC | play time in seconds | same as in the header |
| 0xFA, 0x100 | the room, for the item map and four times when saving | the same as the room in new saves |
| 0x178 | number of scenes, always 525 | |
| 0x222C | scenes not seen yet, 0x4000 bytes of bits. A bit has the number of the voice line that marks the scene | the completion they give is the header's, and the event scripts play all 525 lines |
| 0x6230 | garment grids: 32 bytes each, a byte for each place with the number of its dressphere, or 0 | consistent in 183 saves |
| 0x6A30 | where each of 23 characters stands on each of the 64 garment grids: a byte, the place counted from 0 | the place on the worn grid has the worn dressphere for all three girls in 183 saves |
| 0x7810 | settings of the Config menu, see `settings.rs` | the developers' macros, and the values of a new game |
| 0x7814 | Al Bhed primers, one bit each | same as the key items |
| 0x7818 | gil | same as in the header |
| 0x7844 | garment grids, one bit each | First Steps only, as expected |
| 0x784C | number of each dressphere | the ones a new party has |
| 0x7980, 0x7B80 | items (u16) and their counts (u8), 68 slots | names agree with Fahrenheit |
| 0x7C80 | one bit for each item. A new game has those the party has | a new save |
| 0x7CC0, 0x7DC0 | accessories (u16) and their counts (u8), 128 slots | **no sample has any** |
| 0x8160 | key items, one bit each | primers agree with 0x7814 |
| 0x81F0 | characters, 0x80 bytes each | agrees with Fahrenheit and the header |
| 0x8D70 | ability points, 0x6A0 bytes per character | agrees with Fahrenheit |
| 0xC910 | what each girl learns next on each dressphere (u16), 30 per girl | one of its own abilities in 183 saves |
| 0xCB2C | names, 40 bytes each, in the game's text encoding (`text.rs`) | they read correctly |

Characters 4 to 9 are the parts beside the special dresspheres, two for each girl. Each has the level of its girl, stats from
the tables times 1.24, ability points of its own and its own ability to learn next. This gives the numbers of 1,056 records
exactly.

The names of items, accessories, garment grids, dresspheres and key items were compared with the game's own English
tables. Rikku and Paine wear Trainer, Mascot and Festivalist under numbers of their own: 0x5018 and 0x5019, 0x501A and
0x501B, 0x501E and 0x501F. The party owns them, and garment grids hold them, under Yuna's number.

The game's event scripts declare the hover rides (0x4C1) as one byte and the Gunner's Gauntlet score (0x3B0) as two, and
they cap the score at 9,999.

The rest of the fields (minigames, factions, O'aka's debt and so on) come from ffxx2-save-tool alone and are 0 or at
their starting value in both samples.

## Stats

A character's record has current HP and MP, and next to them the totals of all ten stats: maximum HP and MP, Strength and so
on. The totals follow from other values, and `stats` works them out:

| Stat | From level `L` and the dressphere's numbers `a` to `e` | Accessories and garment grid | Limit |
|---|---|---|---|
| HP | `L×a − 10×L²/b + c` | percent | 9,999, or 99,999 with Break HP Limit |
| MP | `L×a/10 − L²/b + c` | percent | 999 |
| the rest | `L×a/10 + L/b + c − L²/(16×d×e)` | points | 1 to 255 |

Each division is rounded down, and a term that would divide by 0 is left out. The numbers come from the game's tables
`job.bin`, `accessory.bin` and `plate.bin`. The bonuses in the record (0x04 to 0x13) are added on top. They are 0 in all
saves but one, where the developers had set them to the maximum.

This gives the stored totals in 292 of the 304 different character states in 180 saves of the developers and a played one.
In the other 12, the developers had raised the level and the totals are still those of a lower one.

The level ends at `L² × (a×(L+1) + b) / 10` experience, with 14 and 20 for Yuna, 13 and 14 for Rikku, 12 and 30 for Paine.
At level 99 the save has 0 there.

The party's bag doesn't count the accessories that are worn.

`layout/data.rs` lists every part of the save once, and the editor works from that list. Its rows with a `place` that
nothing else uses are names from Fahrenheit alone. They are leads for comparing saves (`compare.rs`), not facts.

## A new save

`new_save.rs` puts a save together at the first place where the game lets you save. It starts from zeros and sets each
known value. A test compares it with a real early Steam save. Against the developers' first save, these bytes still differ
and nobody knows why:

| Offset | New | Developers' |
|---|---|---|
| 0x04 | 1, as on Steam | 0 |
| 0xF8 | 0 | 0x04 |
| 0x15C, 0x164 | 0 | 0xB6, 0x0C. Leads say it is about skipping scenes |
| 0x168 | 0 | 0x0C. A lead says it is about light |
| 0x1198 | 0 | 1 |
| 0x7870 to 0x7872 | 0, as in English saves | 0x7C 0x02 0x40 |
| 0x89B8, 0x8A38, 0x8AB8, 0x8B38 | 0 | deaths of characters the party never has: 0x0D, 0x0D, 0x08, 0x08 |

The names of the characters differ too, because that save is Japanese.

## Limits

The rows of `layout/data.rs` say what each number can be: `valid` is what the game itself stores, and `usual` what a normal
game stays within. `checks.rs` compares a save with that and with the rules below. "183 saves" are the developers' 180, a
played Steam save and the two samples. None of them gives a yellow warning.

From the game's event scripts:

| Value | Limits |
|---|---|
| chapter (0x118C) | 0 in the prologue, then 1 to 5 |
| story progress (0xC2C) | up to 599 in the prologue, 600 to 1,500 in chapter 1, 2,000 to 2,900 in chapter 2, and so on up to 5,900. 0 in chapter 5 is a save after the ending |
| faction | 0, 1 or 2 |
| credits (0x2EC, 0x2F0, 0x4B4) | −1,000,000 to 999,999,999, and anything else is set to the maximum |
| greens | 9,999 |
| Gunner's Gauntlet score | 9,999 |
| hover rides | they stop counting at 10 |
| O'aka's debt | 100,000 at first, and below 1 once it is paid |

The scripts read most of the four-byte counters as signed, so more than 2,147,483,647 is negative there.

From the game's tables: who can wear each dressphere, the 16 abilities of each, what an ability costs and what has to be
learned or owned before it (`abilities`). The number of a dressphere is a signed byte.

What goes together:

| Value | Goes with | Known from |
|---|---|---|
| worn dressphere | owned, on the worn grid, and the same in the record's second copy (+0x56) | 183 saves |
| dressphere on a grid | owned, only once on the grid, never a special one | 183 saves |
| worn garment grid | owned | 183 saves |
| ability points | the dressphere, other abilities, or a key item such as Twilight Rain | the game's tables |
| Al Bhed primers | the bits at 0x7814, the count at 0x11A6, and 0x11A7 once all are found | scripts and 183 saves |
| which primers | the game gives them in one fixed order, by how many the party has | 88 places in the scripts |
| Calm Lands Discount and Free Pass | bits 0 and 1 of 0x4BF. The rides only look at these | scripts |
| some dresspheres, grids and key items | a flag that they were given, see `received.rs` | scripts and 183 saves |
| place saved at (0x4E, and 0x18 for the load screen) | an index into the game's list of 279 places, `names::SAVE_PLACES` | 182 saves |
| how a place ended (0xC33 to 0xC4F) | the choices before it, see `story/chains.rs` | scripts, and all 109 results in 181 of the saves |

| the prizes for counting something | see `story/goals.rs` | scripts, and the guides agree but for one number |
| the clues against each culprit on the Mi'ihen Highroad (0x447 to 0x453, 0x439, 0x444) | see `CULPRITS` in `story/chains.rs` | scripts |
| treasure chests | a flag for each chest and chapter, see `story/chests.rs` | scripts. In 181 saves none was opened before its chapter |
| Sphere Break coins (0x1000 price, 0x1080 how many, 0x10C0 the number on it, 0x1115 a bit for each) | all four are set for a new coin, see `coins.rs` | scripts and 181 saves |
| trap pods (0x113C how many, then eight sizes) | no gap between them, see `pods.rs` | scripts and 181 saves |
| the chocobo ranch (0xD27 how many, 0xD28 levels, 0xD36 highest levels, 0xD4C natures, 0xD5A hearts, 0xCC8 greens fed; the runners' trips at 0xD44) | the first four are runners, see `chocobos.rs` | scripts and 181 saves |
| assemblies for the Experiment (0xDC4, nine numbers) | A, S and Z count 1, 3 and 5, and 4, 10, 20 and 38 make a level, see `experiment.rs` | scripts and 181 saves |
| digger rank (0x46E) | up at 15, 30, 60, 90, 120, 150 and 180 finds, at most 3 | scripts and 181 saves |
| guardians of Via Infinito beaten (0x39C bits 3, 5, 7, 0x39D bits 1, 4) | the lifts in the first room ask for them | scripts and 181 saves |
| fiend tales (0x11F4 one bit each from bit 1, 0x120D how many) | 184 tales, see `tales.rs`; the count is always that of the bits | scripts and 181 saves |
| wins in the ten cups of the Fiend Arena (0x48D to 0x496) | prizes for each win, see `story/goals.rs` | scripts and a guide |
| the list of monsters (0x8060 met, 0x80A0 defeated, 0x80E0 in Oversoul) | a bit for the monster's number. The prize wants an Oversoul of 131 | scripts and 181 saves |
| the profiles of people (0x119C to 0x11A2) | a bit for each of 49, in the order of the list on the airship | scripts |
| blitzball (0x122C to 0x1F8F) | see below | scripts, and 26 saves where it had started |

The guide that differs says that matchmaking gives the better prize from 70 points. The script says 30. The prizes of the
Gunner's Gauntlet go by the score at 0x11A8, and 0x11C5 counts how many were given.

Four chests in Zanarkand are missing from the list. In chapter 5 the game looks at a flag of their own to see whether they
are empty, but sets the one of another chest (0x285 bit 4 or 0x286 bit 4) when they are opened. So by the scripts they are
never empty, and opening one empties that other chest near the entrance if it is still full. Nobody has tried it yet.

The good ending of Bevelle is in none of the saves. The ending clears 0xC2C to 0x118B, so a finished save has no results.

No value of the 183 saves shows what the game does with a broken rule. That those are dangerous is inferred from the rule
alone, until someone tries one in the game.

## Blitzball

The scripts of the stadium own 0x122C to 0x1F8F, and `layout` names nearly all of it. They set it up when 0x1F8E is 0, on
the first visit to the menu. The names of the attributes follow from three places in the scripts that agree: what each
training raises and lowers, which prize sets which bit at +0x10, and the menu's own help.

* 100 players of 18 bytes from 0x12A4. Player 0 isn't used, and 100 stands for an empty place in a team.
* The highest each attribute gets is in the scripts, not in the save. A bit at +0x10 doubles it, up to 99, or 255 for range
  and receiving.
* 8 teams of 12 places from 0x1D3D, the party's at 0x1D79, and the number of players in each from 0x1E03.
* Training of the party's team by place, 51 bytes each from 0x19AC. Teamwork from 0x1E0B is a table of places by places.
* The team level is half the wins (0x1238) plus one. At 5, 10, 20 and 30 the scout level (0x1F8C) goes up, and a pair of
  numbers at 0x1F3C that kept better players away is cleared. The most command points (0x1230) are 80 + 20 × team level.
* 0x1234 is the play time at the last visit, in tens of seconds. One command point comes with each ten seconds since then.
* 0x3E5 turns on the developers' blitzball menu if it is 1. The editor has no field for it.

## Still to find out

* Nothing has been loaded in the game yet.
* When the game works out a character's stats again. An edit to a total alone may be undone then.
* Whether the bonuses of the girls for HP and MP count before the percentages of accessories, as those of creatures do. The
  editor takes it that they do.
* Which part of the save, if any, records that an ending was seen or that this is a New Game Plus.

## Creatures

The party's creatures are characters 15 to 22, with the same records of 128 bytes as the girls, from 0x8970. Bit 0x10 at 0x2C
says that one is there. The tables `mon_get.bin`, `monster.bin` and `job.bin` give the rest:

* 0x58 has 16 affinities, 16 times the numbers of the table for a new creature. Fights raise them. 0x78 is the species, 0x1000
  and up, and 0x7A its size.
* Stats go by level with the formula of the girls. A dressphere adds to them, HP and MP in percent. Without a garment grid, 5 are
  added to Strength, Defense, Magic and Magic Defense. What is added for good counts before the percentages.
* A level ends at level² × (a × (level + 1) + b) / 10, with two numbers of the species.
* From 0xD5B0, 0xE38 bytes for each: four commands and four auto-abilities in use, 0xFF for none, then a bit for each known
  ability from 0x10 (0x3000 and up), 0x5A (0x4000 and up) and 0xA4 (0x8000 and up).
* From 0xC4 in there, 8 × 0x180 bytes and one for each monster at 0xCC4 change with fights. What they mean isn't known.
* 0xD588 is the order of everyone in the party, 0xFF for nobody.

In the 180 saves of the developers, the stats of all creatures come out right whose level fits their experience and who weren't
changed by hand. New ones put together like this are the same as theirs byte for byte, but for the experience and a counter at
0x48.

## Story points

`story/points` can move a save to 152 points of the story. Its data says at which point each flag and counter of the event
scripts (0x22C to 0x118B) changes in one playthrough of the developers, which sides with New Yevon. Put together again, it
gives the same values there as their 152 saves, byte for byte, except for what belongs to the player. It leaves alone:

* levels, gil, items, abilities, clothes and garment grids,
* treasure chests that were not opened, so that their contents can still be taken,
* credits, publicity and matchmaking points, greens, digs, the best scores of the towers and of the Gunner's Gauntlet,
* O'aka's debt, Al Bhed primers, captured creatures, Sphere Break and blitzball (0x1194 to 0x222B).

That the game plays on well from a save moved like this is untested.
