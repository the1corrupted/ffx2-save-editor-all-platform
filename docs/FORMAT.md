# The FFX-2 save format

What `ffx2-core` knows about saves of *Final Fantasy X-2 HD Remaster*, and how sure each part is.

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
| 0x08 | 3 × 1 | levels of Yuna, Rikku and Paine |
| 0x0C | 1 | story completion in percent |
| 0x0D | 3 × 1 | their dresspheres |
| 0x10 | 4 | play time in seconds |
| 0x14 | 4 | gil |
| 0x1A | 2 | checksum |

These are copies. The game's own values are further down, and the editor changes both. ffxx2-save-tool changes the play
time only here and gil only further down.

## Checksum

CRC-16/CCITT over 0x40 to 0x1626B, stored at 0x1A and 0x16268. See `crc.rs` for its quirk. The header isn't covered.

## Contents

| Offset | Contents | Checked |
|---|---|---|
| 0x40 | room, last room, spawn points | agrees with Fahrenheit |
| 0xFC | play time in seconds | same as in the header |
| 0x178 | number of scenes, always 525 | |
| 0x222C | scenes not seen yet, 0x4000 bytes of bits | the completion they give is the header's |
| 0x7814 | Al Bhed primers, one bit each | same as the key items |
| 0x7818 | gil | same as in the header |
| 0x7844 | garment grids, one bit each | First Steps only, as expected |
| 0x784C | number of each dressphere | the ones a new party has |
| 0x7980, 0x7B80 | items (u16) and their counts (u8), 68 slots | names agree with Fahrenheit |
| 0x7CC0, 0x7DC0 | accessories (u16) and their counts (u8), 128 slots | **no sample has any** |
| 0x8160 | key items, one bit each | primers agree with 0x7814 |
| 0x81F0 | characters, 0x80 bytes each | agrees with Fahrenheit and the header |
| 0x8D70 | ability points, 0x6A0 bytes per character | agrees with Fahrenheit |
| 0xCB2C | names, 40 bytes each, in FFX's text encoding | they read correctly |

The names of items, accessories, garment grids, dresspheres and key items were compared with the game's own English
tables. Rikku and Paine wear Trainer, Mascot and Festivalist under numbers of their own: 0x5018 and 0x5019, 0x501A and
0x501B, 0x501E and 0x501F. The party owns them, and garment grids hold them, under Yuna's number.

The game's event scripts declare the hover rides (0x4C1) as one byte and the Gunner's Gauntlet score (0x3B0) as two, and
they cap the score at 9,999.

The rest of the fields (minigames, factions, O'aka's debt and so on) come from ffxx2-save-tool alone and are 0 or at
their starting value in both samples.

`layout/data.rs` lists every part of the save once, and the editor works from that list. Its rows with a `place` that
nothing else uses are names from Fahrenheit alone. They are leads for comparing saves (`compare.rs`), not facts.

## Still to find out

* Both samples are from the start of the game. A late save would check accessories, equipment, events and most minigames.
* Nothing has been loaded in the game yet.
* The game may work out a character's stats again from level and dressphere, which would undo edits to them.
* Which part of the save, if any, records that an ending was seen or that this is a New Game Plus.
