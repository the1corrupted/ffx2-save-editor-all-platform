# Development notes

For people who build or maintain FFX-2 Save Editor (ffx2se). The [README](../README.md) and the app's Help are for people who
use it. What the bytes of a save mean, and how sure each part is, belongs here.

* [Getting started](#getting-started): building, which file holds what, tests, screenshots
* [Working on the app](#working-on-the-app): names, layout, text, the list of values, warnings, comparing, undo, tables
* [Releases](#releases)
* [The save file](#the-save-file): files, checksum, byte map, limits, and what is still unknown
* [Characters](#characters), [Equipment](#equipment), [Items](#items), [Misc](#misc), [Dresspheres and garment
  grids](#dresspheres-and-garment-grids), [Creatures](#creatures), [Story](#story), [Blitzball](#blitzball), [Chapter Skip and
  new saves](#chapter-skip-and-new-saves): the rules each part follows, and why

## Getting started

### Workspace

Two crates share one Cargo workspace:

* `ffx2se-core` knows everything about saves, and has no user interface. The command-line tool `ffx2se-cli` is part of it.
* `ffx2se-gui` is the desktop app, made with egui. It draws, and leaves every change to `ffx2se-core`.

```
cargo run --release -p ffx2se-gui -- [save-file]       # the app
cargo run --release -p ffx2se-core -- info ffx2_001    # the command-line tool
cargo clippy --workspace --all-targets
cargo test
```

On Linux the app needs the usual X11 or Wayland libraries, such as `libxkbcommon-x11-0` and `libgl1`.

`Cargo.toml` holds the rules for both crates: `unsafe` is forbidden, and `unwrap()` is an error outside of tests.

### Which file holds what

Each file says at its top what it is for. `format.rs` opens and writes a file, and the app's state is in
`ffx2se-gui/src/main.rs`.

| `ffx2se-core/src/` | What it holds |
|---|---|
| `format`, `crc`, `save`, `text` | the file and its platform, the checksum, the 91,808 bytes, and the game's letters |
| `layout` | every part of the save, once (see [The list of values](#the-list-of-values)) |
| `fields`, `settings` | the plain numbers, and the switches of the Config menu |
| `inventory`, `supplies`, `coins`, `pods` | items, accessories and key items; ready-made sets; Sphere Break coins; trap pods |
| `abilities`, `stats`, `garment_grids`, `creatures` | what the characters and creatures can do, wear and are |
| `story` | scenes, story paths, goals, chests, and the points of Chapter Skip |
| `auto_build`, `new_save` | catching a party up, and saves made from nothing |
| `blitzball`, `chocobos`, `experiment`, `tales`, `bestiary` | the minigames and the lists of Shinra's computer |
| `checks`, `received` | warnings with their fixes, and the flags for things the game gives once |
| `changes`, `compare`, `copying`, `unmapped`, `raw` | what differs between two saves, the values without a field, and the bytes behind each screen |
| `about` | what things do and how stats are worked out, in words: the texts of each (?) |
| `names`, `saves_folder` | the game's names by number, and where the game keeps its saves |

| `ffx2se-gui/src/` | What it holds |
|---|---|
| `main`, `startup` | the app's state and each frame; opening the window |
| `files` | open, save, export, the first screen, and the questions about unsaved changes |
| `top_bar`, `status_bar`, `warnings` | the parts of the main window around the tabs |
| `characters`, `items`, `dresspheres`, `story_tab`, `misc_tab` | the tabs |
| `chains_view`, `records_view`, `side_views` | pages of the Story, Items and Misc tabs |
| `pop_out` | the windows beside the main one. Their contents are in `grid_window`, `blitzball_window`, `creatures_window`, `chapter_window`, `compare_window`, `unmapped_window`, `help` and `about` |
| `raw_bytes` | the fold at the bottom of each screen |
| `history` | undo, redo and Discard |
| `widgets` | small parts used everywhere |

### Windows, Wayland and renderers

* Window system: on Linux, `startup.rs` opens a Wayland window if the desktop has Wayland, and an X11 one if not or if that
  fails. `WAYLAND_DISPLAY= ./ffx2se-gui` chooses X11. winit 0.30 doesn't report files that are dropped on a Wayland window, so
  the first screen only offers dropping where it works.
* Renderer: Windows starts with Direct3D 12 through wgpu, everything else with OpenGL through glow. If one fails, the app
  starts over with the other. `FFX2SE_RENDERER=glow` or `FFX2SE_RENDERER=wgpu` chooses.
* If both fail, a message says so. It is also in `ffx2se-gui-error.log` in the temp folder.

### Tests

Tests are at the end of the file they test, or in a `tests.rs` beside it. `ffx2se-core/src/fixtures.rs` opens the two saves in
`ffx2se-core/tests/fixtures`. Only those are in the repository: saves that people send in stay private.

Write tests only for:

* keeping the save file intact: opening, writing, checksums, and edits that change nothing else
* linked fields, such as level and experience, or an accessory that moves between the bag and a character
* conditional flows, such as chapter locks, Chapter Skip, warnings with their Fix, undo, and questions before something is lost

Looks, wording, names and plain lists of data get none. Check those by eye. Test one rule once, with a table of cases if it
has many.

Two tests take random files and damaged saves, which are new in each run. If one fails, it prints a seed, and
`FFX2SE_SEED=… cargo test` repeats it.

A few tests of the app draw it without a window, click a button, and read what is on screen.

### README screenshots

The pictures in `docs/screenshots` come from a release build at 1180 x 800, or the size a window opens with. Words in their
names are joined with `_`. Take them again when a screen changes.

They show a sample that nobody played, never somebody's own save: a new save, skipped with Auto-Build to point 64, with a few
creatures, a blitzball team and minigame points added. `warnings.png` is a copy of it with odd values.

    ffx2se-cli new sample
    ffx2se-cli skip sample 64 build -o ffx2_001

## Working on the app

### Names

`ffx2se` is the only short name of ours, so that nobody takes the editor for another tool. Programs, crates, folders,
downloads, the error log and environment variables start with it. The full name is FFX-2 Save Editor. `ffx2_001` and the like
are the game's names.

Where the FFX editor has the same thing, this one calls and places it the same way. What only FFX-2 has follows FFX-2.

### Layout

The main window has a row for files, one for the open save, and one for the tabs. Dresspheres' garment grids, blitzball,
creatures, Chapter Skip, file details, unmapped values, Help and About are windows of their own. Point at a value to see its
address, or open Raw bytes at the bottom of a screen for all of them.

* Windows: each belongs to one value of `pop_out::Window`, whose name is also its title and its topic in Help.
  `App::save_window` draws the row of buttons at the top and the message bar at the bottom. `pop_out::button` and
  `pop_out::link` open it from anywhere.
* Colors: all are in `palette.rs`, from the Mocha palette of Catppuccin, and no other file makes one. Text is neutral. Blue
  text opens a window or a link (`window_text`), and nothing else is blue text. Green, yellow and red tell a state: done, needs
  a look, lost. Color never says something alone, and never marks what is only important.
* Lists get `widgets::search` at the top, and `widgets::nothing_matches` if it finds nothing.
* What can't be seen again at a glance asks first, through `widgets::confirm`: clearing a bag, going back in the story.
* Nothing may overlap in the smallest window, 900 x 600. Look at each tab you change in that size.

### One way for each thing

These keep the app coherent. Follow them for everything new, and add to them when a case comes up that they don't cover.

* One place for each value. Another screen may show it, or link to where it is edited, but never has a second field for it.
  What the party owns is on the Items and Dresspheres tabs. A window edits what is done with it, such as the places of a
  garment grid.
* One order of buttons at the top right: Undo, Redo, Discard, Save, Help. Discard is for the changes of that window. In the main
  window and in File Details it is Discard All, for the whole save. They are grey when there is nothing to take back or to save.
* One wording for changing many at once. Get All adds what is lacking, Max All raises numbers to their highest, Learn All is
  for abilities, and Mark All as … is for ticks. With a search or filter on, it is Mark Listed as …, and only changes those.
* An Actions menu from three such buttons on. One or two are plain buttons. Both stand at the top of the card that they
  change, under its title.
* Explanations go into a (?) behind the name, with `widgets::hint` or `card_with_hint`. A line that is always visible is
  for a warning, for a state, or for what someone must know first. Beside the title of a card there is only a count or a state.
* What hasn't been tried in the game says so with `widgets::untried`, always in the same words.
* A right click is only a shortcut. What it does is also behind something visible, such as a button or three dots. The
  same goes for what shows only when pointed at.
* In lists the name comes first and then the number. A field stands right of its name, a checkbox left of it.
* Names that give the story away are hidden until Show spoilers is ticked. There is one such switch for the whole app,
  `widgets::spoilers`, and each page that hides something has the box.
* Capitals: Title Case for names, which are tabs, pages, cards, columns, fields, buttons and menu entries. Sentence case for
  checkboxes, notes, questions and everything else that reads as a sentence. The two long buttons of the opening screen
  are sentences too.

### Text sizes and emphasis

Headings stand out by their size, not by a color: `widgets::heading` for a page or window, and `widgets::subheading`, a little
darker, within one. These roles, and blue for links, follow the
[style guide of Catppuccin](https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md).

Bold is only for terms of the game, where a text explains them first, such as **dressphere**. Names of buttons and pages and
the starts of list entries are plain. Never make a whole sentence bold, and add no bold to wording that somebody else gave. In the
app, `widgets::bold` has a bold font, and the texts of Help and `widgets::hint` take `**` for it. egui's own `strong` only
changes the color.

There are three sizes, 13, 10 and 8 points, set in `startup::style` from the constants in `widgets.rs`. Write `.heading()`,
nothing, or `.small()`, and never `.size(…)`.

### The list of values

`layout/data.rs` lists every part of the save exactly once: address, type, name, limits and where its copy is. The `layout!`
macro makes a struct and a table from it. The struct is what the code reads and writes. The table drives the fields, the
comparison, the unmapped values, the warnings about limits and the tests. The compiler refuses a list in which two parts
overlap or leave a hole.

So a new value is one new row in a gap. Never write an address anywhere else: take it from the list with `span!`.

Rows with a `place` that nothing else uses are names from Fahrenheit alone. They are leads for comparing saves, not facts.

### Reading and writing values

`fields.rs` turns rows into numbers to show and edit, and keeps the load screen's copies equal. What belongs together has
functions of its own, such as `inventory` or `garment_grids`, and both the app and the command-line tool call those. Opening a
file, or drawing it, never changes a value. So each `DragValue` with a range has `.clamp_existing_to_range(false)`, or it would
lower a number that is above its limit just by showing it.

`format.rs` opens a file of the right size if the number of scenes is right or two of the three wear a dressphere that exists.
A wrong checksum is only a warning, so a damaged save opens, but a program or random data doesn't.

### Warnings

`checks.rs` compares a save with the limits in the list and with the rules in [Limits](#limits). Yellow is for what
contradicts something the game relies on, and makes Save ask first. Grey is for what a normal game doesn't have. Every warning
says how the editor knows, and a Fix is offered where one is safe. `checks/side_games.rs` has creatures, blitzball and the minigames.
A new `Place` opens the page or window where the value is. A feature isn't finished until its warnings, its flags and
its Help are too.

### Unsaved changes and comparing

`changes.rs` says in words what differs between two states, for the unsaved changes and the names of undo steps. `compare.rs`
is the full version for two files, with addresses. `copying.rs` says which of its lines can be copied. All of them go through
the list, so a new row is in them by itself.

### Undo and redo

`history.rs` keeps only the bytes that each step changed, never a copy of the save. Undoing swaps them with what is in the
save, and the same step then serves to redo. One action is one step, and the history has no limit.

Each step knows the window it was made in. Discard takes back the steps of one window since the last save, newest first. A
step has all that the edit changed, such as an ability in both places where the save has it, so all of that goes back together.
If a later step of another window changed some of the same bytes, the earlier one stays, and the message says so. A skip changes
nearly everything, so Chapter Skip's Discard only takes back the latest step. Discard is itself a step that Undo takes back.

### Lookup tables and generators

The `data.rs` files and `names.rs` were made from the game's own tables and event scripts, and are edited by hand where
needed. The descriptions in `about/data.rs` are the English texts of the game's tables in `new_uspc/battle/kernel`, without the
codes for colors. Where such a text only tells a story, `about/mod.rs` adds what the thing does. The one script in `tools` is `gen_licenses.py`, for the licenses of the libraries.

## Releases

GitHub Actions (`.github/workflows/rust.yml`) runs the tests and builds release binaries for pushes to `main` and pull
requests that change code: `ffx2se-core/`, `ffx2se-gui/`, `Cargo.toml`, `Cargo.lock`, `tools/` or the workflow itself. README,
licence and other doc-only changes skip it. Version tags always build, and *Run workflow* on the Actions tab builds on demand.
Builds from pushes and pull requests can be downloaded from the "Artifacts" section of the workflow run.

* Windows: `ffx2se-gui-<version>-windows-x86_64.exe`, the GUI only, built with MSVC and the C runtime linked statically.
* Linux: `ffx2se-<version>-linux-x86_64.tar.gz` with both binaries, the README and the licence files, built on Ubuntu 22.04
  (so it needs glibc 2.35 or newer).
* `THIRD_PARTY_LICENSES.txt`: the library and font licences, also in the Linux archive. Made by `tools/gen_licenses.py` with
  [cargo-about](https://github.com/EmbarkStudios/cargo-about). The build fails if a new library has a licence that isn't in
  `tools/about.toml`.

To prepare a release, bump `version` in both crates' `Cargo.toml` and run `cargo build`, which updates `Cargo.lock` to match
(the workflow builds with `--locked` and fails if it doesn't). The About window shows this version.

Then rewrite the two texts for the new version. There is one copy of each, and git history keeps the old ones:

* [`RELEASE_NOTES.md`](RELEASE_NOTES.md): the notes for the GitHub release. Paste them there, since the workflow doesn't read
  this file.
* [`description.bbcode`](description.bbcode): the description of the Nexus Mods page.

Nexus Mods takes `.zip` files. Pack the release's files again for it, the license files with the `.exe` too. Make the Linux
one on Linux with `zip -r`, so that the programs stay executable.

Once that is on `main`, push a version tag:

```
git tag v0.1.1
git push origin v0.1.1
```

Creating the release (with a new tag) on GitHub's website works too. The workflow builds the files and attaches them to the
release. If the release doesn't exist yet, it creates one with auto-generated notes, so to publish written notes, create the
release on the website with them. This takes about six minutes, so a release made on the website shows only the source
archives until the build finishes.

## The save file

All numbers are little-endian. Offsets count from the start of the save data.

### Saves and sources we compare with

* The game's own tables and event scripts, which are not in the repository.
* "183 saves" are the developers' 180, which come with the game's files, a played Steam save, and the two samples in the
  repository. None of them gives a yellow warning. Some checks could only use 181 of them.
* [ffxx2-save-tool](https://github.com/p4thw4yz/ffxx2-save-tool) for most offsets, and
  [Fahrenheit](https://github.com/EvelynTSMG/fahrenheit) for further names and the letters. Both are MIT.
* Guides, such as those on GameFAQs, for what the player sees.

### Where the game keeps its saves

`saves_folder.rs` looks in the Documents folder, also where OneDrive has taken it over. On Linux it looks in Proton's folder
for app 359870 in each Steam library. Saves are named `ffx2_` and three digits, and `ffx2_000` is the game's autosave.

The autosave: `saves_folder::is_autosave` takes a file for it only if it is called `ffx2_000` and is in one of the folders
found. A copy elsewhere is a save like any other. Nothing inside the file tells an autosave from a manual save. Opening it shows a
pop-up once, a grey warning stays, and no new file is ever given the number 000.

### Platforms

| Platform | Size | Contents |
|---|---|---|
| PC (Steam) | 91,808 bytes | save data |
| Switch | 91,816 bytes | Unix time (u32), four zero bytes, save data |

The save data is a 0x40-byte header for the load screen, then a copy of the game's own `SaveData` structure. So an offset in
Fahrenheit's `savedata.cs` plus 0x40 is the offset here. The structure's size, 0x16660, plus 0x40 is exactly the size of a PC
file.

### Header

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

These are copies. The game's own values are further down, and the editor changes both. ffxx2-save-tool changes the play time
only here and gil only further down.

### CRC

CRC-16/CCITT over 0x40 to 0x1626B, stored at 0x1A and 0x16268. See `crc.rs` for its quirk. The header isn't covered.

### Save language

The save data doesn't say its language as far as we know. Names are in the letters of the game's language, and `text.rs` knows
the table of the English version. That is why the app calls Yuna, Rikku and Paine by those names in every save.

### Byte map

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
| 0x7CC0, 0x7DC0 | accessories (u16) and their counts (u8), 128 slots | names agree with Fahrenheit |
| 0x8160 | key items, one bit each | primers agree with 0x7814 |
| 0x81F0 | characters, 0x80 bytes each | agrees with Fahrenheit and the header |
| 0x8D70 | ability points, 0x6A0 bytes per character | agrees with Fahrenheit |
| 0xC910 | what each girl learns next on each dressphere (u16), 30 per girl | one of its own abilities in 183 saves |
| 0xCB2C | names, 40 bytes each, in the game's text encoding (`text.rs`) | they read correctly |

The names of items, accessories, garment grids, dresspheres and key items were compared with the game's own English tables.
Rikku and Paine wear Trainer, Mascot and Festivalist under numbers of their own: 0x5018 and 0x5019, 0x501A and 0x501B, 0x501E
and 0x501F. The party owns them, and garment grids hold them, under Yuna's number.

The game's event scripts declare the hover rides (0x4C1) as one byte and the Gunner's Gauntlet score (0x3B0) as two, and they
cap the score at 9,999.

The rest of the fields (minigames, factions, O'aka's debt and so on) come from ffxx2-save-tool alone and are 0 or at their
starting value in both samples.

### Limits

The rows of `layout/data.rs` say what each number can be: `valid` is what the game itself stores, and `usual` what a normal
game stays within.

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
| blitzball (0x122C to 0x1F8F) | see [Blitzball](#blitzball) | scripts, and 26 saves where it had started |

No value of the 183 saves shows what the game does with a broken rule. That those are dangerous is inferred from the rule
alone, until someone tries one in the game.

### Unmapped values

`unmapped.rs` lists what no other part of the editor covers, for experiments. A value that gets a field leaves it by itself.

To find out what a value does, save in the game, do one thing, save in another slot, and compare. First compare two saves with
nothing done in between: what differs there, such as play time, is noise in every other pair.

### Still to find out

* Nothing has been loaded in the game yet.
* Whether the kinds of creatures that aren't caught in traps work in the party, and which equipment each kind may wear.
* Which garment grids add 10 to the stats of a creature.
* When the game works out a character's stats again. An edit to a total alone may be undone then.
* Whether the bonuses of the girls for HP and MP count before the percentages of accessories, as those of creatures do. The
  editor takes it that they do.
* Which part of the save, if any, records that an ending was seen or that this is a New Game Plus.

## Characters

### Stats and totals

A character's record has current HP and MP, and next to them the totals of all ten stats: maximum HP and MP, Strength and so
on. The totals follow from other values, and `stats` works them out:

| Stat | From level `L` and the dressphere's numbers `a` to `e` | Accessories and garment grid | Limit |
|---|---|---|---|
| HP | `L×a − 10×L²/b + c` | percent | 9,999, or 99,999 with Break HP Limit |
| MP | `L×a/10 − L²/b + c` | percent | 999 |
| the rest | `L×a/10 + L/b + c − L²/(16×d×e)` | points | 1 to 255 |

Each division is rounded down, and a term that would divide by 0 is left out. The numbers come from the game's tables
`job.bin`, `accessory.bin` and `plate.bin`. The bonuses in the record (0x04 to 0x13) are added on top. They are 0 in all saves
but one, where the developers had set them to the maximum.

This gives the stored totals in 292 of the 304 different character states in 180 saves of the developers and a played one. In
the other 12, the developers had raised the level and the totals are still those of a lower one.

The level ends at `L² × (a×(L+1) + b) / 10` experience, with 14 and 20 for Yuna, 13 and 14 for Rikku, 12 and 30 for Paine. At
level 99 the save has 0 there.

### The parts of special dresspheres

Characters 4 to 9 are the parts beside the special dresspheres, two for each girl. Each has the level of its girl, stats from
the tables times 1.24, ability points of its own and its own ability to learn next. This gives the numbers of 1,056 records
exactly.

## Equipment

The party's bag doesn't count the accessories that are worn. What a character puts on comes out of the bag, and what it
replaces goes back.

## Items

The game holds 99 of an item at most. Adding suggested items compares the bag with what the developers had at the same point
of the story.

## Misc

The minigames without a window of their own are in the table under [Limits](#limits). Their counters come from the event
scripts.

The guide that differs says that matchmaking gives the better prize from 70 points. The script says 30. The prizes of the
Gunner's Gauntlet go by the score at 0x11A8, and 0x11C5 counts how many were given.

## Dresspheres and garment grids

From the game's tables: who can wear each dressphere, the 16 abilities of each, what an ability costs and what has to be
learned or owned before it (`abilities`). The number of a dressphere is a signed byte.

Rikku and Paine's own numbers for some dresspheres are under [Byte map](#byte-map), and what has to fit together for a grid
under [Limits](#limits). Learning an ability also learns what it needs, and forgetting one forgets what needs it.

## Creatures

The party's creatures are characters 15 to 22, with the same records of 128 bytes as the girls, from 0x8970. Bit 0x10 at 0x2C
says that one is there. The tables `mon_get.bin`, `monster.bin` and `job.bin` give the rest:

* 0x58 has 16 affinities, 16 times the numbers of the table for a new creature. Fights raise them. 0x78 is the species, 0x1000
  and up, and 0x7A its size.
* Stats go by level with the formula of the girls. A dressphere adds to them, HP and MP in percent. What a
  garment grid adds is [below](#what-a-garment-grid-adds). What is added for good counts before the percentages.
* A level ends at level² × (a × (level + 1) + b) / 10, with two numbers of the species.
* From 0xD5B0, 0xE38 bytes for each: four commands and four auto-abilities in use, 0xFF for none, then a bit for each known
  ability from 0x10 (0x3000 and up), 0x5A (0x4000 and up) and 0xA4 (0x8000 and up).
* From 0xC4 in there, 8 × 0x180 bytes and one for each monster at 0xCC4 change with fights. What they mean isn't known.
* 0xD588 is the order of everyone in the party, 0xFF for nobody.

### Which creatures can be added

The window offers 191 kinds: the 127 that the game lists as caught, and 64 that it has data for but doesn't list, such as bosses
and people from the story. Three more, 0x153, 0x16F and 0x170, have no abilities and are left out. 0x134 to 0x148 are people
from the story. The game gives those for what the party does, and players report that it doesn't give them again after a release.

### What a garment grid adds

Without one, and with First Steps (number 0), 5 are added to Strength, Defense, Magic and Magic Defense. Tricks of the Trade (47)
adds 0 and Abominable (61) 20, both from a player's finished save. Guides say that some add 10, but not which. With a grid that
isn't known, the editor doesn't call the stats wrong. Total Limit Break (0x80A1) lifts the limit of HP like Break HP Limit.

### Equipment, names and releasing

* The save holds what a creature wears, but no table is known that says what each kind may wear. The editor offers what the party
  owns, takes accessories out of the bag, and warns about what the game isn't known to allow.
* A name has up to 16 letters, in the same form as the girls' names.
* A released creature leaves its place as it is in a new game. Its accessories go back to the bag.

In the 180 saves of the developers, the stats of all creatures come out right whose level fits their experience and who
weren't changed by hand. New ones put together like this are the same as theirs byte for byte, but for the experience and a
counter at 0x48.

## Story

`story/chains.rs` has the choices that decide how each place ends, `story/goals.rs` the counts with prizes, and
`story/chests.rs` the treasure chests. All come from the event scripts.

Four chests in Zanarkand are missing from the list. In chapter 5 the game looks at a flag of their own to see whether they are
empty, but sets the one of another chest (0x285 bit 4 or 0x286 bit 4) when they are opened. So by the scripts they are never
empty, and opening one empties that other chest near the entrance if it is still full. Nobody has tried it yet.

The good ending of Bevelle is in none of the saves. The ending clears 0xC2C to 0x118B, so a finished save has no results.

## Blitzball

The scripts of the stadium own 0x122C to 0x1F8F, and `layout` names nearly all of it. They set it up when 0x1F8E is 0, on the
first visit to the menu. The names of the attributes follow from three places in the scripts that agree: what each training
raises and lowers, which prize sets which bit at +0x10, and the menu's own help.

* 100 players of 18 bytes from 0x12A4. Player 0 isn't used, and 100 stands for an empty place in a team.
* The highest each attribute gets is in the scripts, not in the save. A bit at +0x10 doubles it, up to 99, or 255 for range
  and receiving.
* 8 teams of 12 places from 0x1D3D, the party's at 0x1D79, and the number of players in each from 0x1E03.
* Training of the party's team by place, 51 bytes each from 0x19AC. Teamwork from 0x1E0B is a table of places by places.
* The team level is half the wins (0x1238) plus one. At 5, 10, 20 and 30 the scout level (0x1F8C) goes up, and a pair of
  numbers at 0x1F3C that kept better players away is cleared. The most command points (0x1230) are 80 + 20 × team level.
* 0x1234 is the play time at the last visit, in tens of seconds. One command point comes with each ten seconds since then.
* 0x3E5 turns on the developers' blitzball menu if it is 1. The editor has no field for it.

## Chapter Skip and new saves

### Chapter Skip

`story/points` can move a save to 152 points of the story. Its data says at which point each flag and counter of the event
scripts (0x22C to 0x118B) changes in one playthrough of the developers, which sides with New Yevon. Put together again, it
gives the same values there as their 152 saves, byte for byte, except for what belongs to the player. It leaves alone:

* levels, gil, items, abilities, clothes and garment grids,
* treasure chests that were not opened, so that their contents can still be taken,
* credits, publicity and matchmaking points, greens, digs, the best scores of the towers and of the Gunner's Gauntlet,
* O'aka's debt, Al Bhed primers, captured creatures, Sphere Break and blitzball (0x1194 to 0x222B).

That the game plays on well from a save moved like this is untested.

A save from before the first point, such as the first autosave (story progress 554), counts as being at the first one. A finished
save is at none.

### A new save

`new_save.rs` puts a save together at the first place where the game lets you save. It starts from zeros and sets each known
value. Tests compare it with the two real early saves in the repository. These values have no explanation, or only a guess. New
saves have what all real saves from the same save sphere have:

| Offset | Value | What it may be |
|---|---|---|
| 0x04 | 1, and 0 in the developers' save | |
| 0x28 | 1 | |
| 0x2A | the room, as at 0x40 | |
| 0xDC, 0xE0, 0xE4 | 6.01, -2.25, 191.06 | where the party stands. Real saves are within a few steps of it |
| 0xE8 | 0xFFFFFFFF | |
| 0xF8 | 4 | the entrance or save sphere used last. It is 0, 1 and 11 elsewhere |
| 0x15C, 0x164 | 182, the room, and 12 | the last skipped scene |
| 0x168 | 12 | light. Real saves have 0, 12 and 19 here |
| 0x25F bit 2 | off | a flag of the opening, which only the developers' save has on |
| 0x1198 | 1 | the number of playthroughs |
| 0x7870 to 0x7872 | 0, and 0x7C 0x02 0x40 in the developers' save | it may go with the language |
| 0x89B8, 0x8A38, 0x8AB8, 0x8B38 | 13, 13, 8, 8 | deaths of characters the party never has. They grow with the battles |

The names of the characters in the developers' save are Japanese.
