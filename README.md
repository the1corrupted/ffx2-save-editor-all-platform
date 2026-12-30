# FFX-2 Save Editor

A save editor for *Final Fantasy X-2* (from *Final Fantasy X/X-2 HD Remaster*), in Rust. It is the sister of the
[FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform).

![The Characters tab](docs/screenshots/characters.png)

**Early version.** It reads and writes Steam and Switch saves with a correct checksum, but no edited save has been
loaded in the game yet. Keep a copy of your saves. The editor also keeps the first original as `.bak`.

## Download

Get the latest version from the
[Releases page](https://github.com/the1corrupted/ffx2-save-editor-all-platform/releases). There is nothing to install.

* **Windows (64-bit):** download the `.exe` and run it. It isn't code-signed, so Windows may show "Windows protected
  your PC" the first time. Choose "More info", then "Run anyway".
* **Linux (64-bit):** extract the `.tar.gz` and run `ffx2-gui`. It needs glibc 2.35 or newer (Ubuntu 22.04, Fedora 36 or
  later). The command-line tool `ffx2-save-editor` is in there too.

## Build it yourself

* `ffx2-gui`: the desktop app.
* `ffx2-core`: everything that touches bytes, and the command-line tool `ffx2-save-editor`.

```
cargo run --release -p ffx2-gui -- [save-file]
cargo run --release -p ffx2-core -- info ffx2_001
cargo run --release -p ffx2-core -- compare ffx2_001 ffx2_002
cargo run --release -p ffx2-core -- new ffx2_010
cargo test
```

On Linux the app needs the usual X11 or Wayland libraries (for example `libxkbcommon-x11-0`, `libgl1`).

**Help** in the app explains each tab and window. The command-line tool lists its commands when it is run without arguments.

[`docs/FORMAT.md`](docs/FORMAT.md) describes the save format and how each part was checked.
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) credits the projects this builds on.
[`docs/RELEASING.md`](docs/RELEASING.md) says how a release is made.

## Warnings

The ⚠ at the right end of the open save's row lists everything the editor finds odd, each with a **Fix**. A click on the text
shows the value, and undo takes a fix back.

* **Yellow** can break something in the game: a dressphere that isn't on the garment grid, more HP than the maximum, a chapter
  that the story progress doesn't belong to. Saving asks first if there are any.
* **Grey** is fine, but not something the game gives: points for the abilities of a dressphere the party doesn't have, a
  permanent bonus, Al Bhed primers out of order.

![The warnings](docs/screenshots/warnings.png)

`docs/FORMAT.md` has [the limits and how each is known](docs/FORMAT.md#limits).

## Story paths

**Story paths** on the Story tab shows which choices decide how the story of each place ends, and the last chapter in which
each can be made. Changing a choice also changes a result that is recorded already, in every place that hangs on it.
**Side content** is apart: it lists what can be missed, with progress such as "9 of 10", but never decides a story path.

**Goals** lists the counts that give something once they are high enough, such as the best score in the Gunner's Gauntlet
or the runs at the lightning towers, with what each gives and what was given already. **Chests** has the treasure chests
of each place and chapter, and which were opened. **Monsters** and **People** are the
lists that Shinra's computer on the airship keeps, and **Fiend tales** the 184 stories of the Creature Creator.

Some counts have pages of their own: Sphere Break coins and trap pods on the Items tab, the chocobo ranch and the machina
assemblies on the Misc tab. **Blitzball…** there opens a window for the party's team, once the game has set blitzball up:
attributes with the limit of each player, contracts, special shots, teamwork, command points, wins and prizes. Players
without a team can be signed, and others released. **Creatures…** opens one for the eight creatures the party can have:
level, stats, abilities, and adding a new one.

What the steps are stays hidden until you tick **Show spoilers**. The rules come from the game's scripts. How a changed save
plays on is untested.

![The story paths, without spoilers](docs/screenshots/story-paths.png)

## Garment Grid Editor

A window of its own, opened from the Dresspheres tab. One page has the garment grids: the dresspheres on each, who wears it
and what it does. The other has the abilities of each dressphere in tiers, so you see what needs what. Learning an ability
brings what it needs, and forgetting one takes what needs it.

![The Garment Grid Editor](docs/screenshots/garment-grid.png)

## Chapter Skip and Auto-Build

**Chapter Skip** moves a save to one of 152 points of the story, forward or back. The points come from one playthrough by the
developers. The party, its items and its gil stay.

**Auto-Build** then catches the party up to what the developers had there: levels, ability points, gil, healing items,
dresspheres and garment grids. The points go to what guides advise first. It only adds, never takes away, and shows what it
would add before you choose.

![Chapter Skip](docs/screenshots/chapter-skip.png)

## New saves

**New** makes a new file and never replaces one. **New game** is a save at the first place where the game lets you save, put
together from known values. **New Game Plus from this save** is a copy that is back at the start. What stays and what goes is
as guides describe it, not checked in the game.

## File details

**Details…** lists the unsaved changes, where each line can be taken back, and compares the open file with another save. Single
things, such as an item or an ability, can be copied over from it. The other file is never changed.

This is also the way to find out what an unknown value does: save in the game, do one thing, save in another slot, and
compare the two. **Unmapped values** are the parts of the save the editor has no field for, with their address. The names under
"Someone has an idea" are leads from Fahrenheit that no pair of saves has confirmed yet. First compare two saves with nothing
done in between: what differs there, such as play time, is noise in every other pair. The Misc tab has a window to change
unmapped values, for experiments.

## Where are my saves?

The Steam version keeps them in your Documents folder, under
`SQUARE ENIX/FINAL FANTASY X&X-2 HD Remaster/FINAL FANTASY X-2`, as `ffx2_000`, `ffx2_001` and so on. On Linux and Steam Deck
that Documents folder is
`~/.local/share/Steam/steamapps/compatdata/359870/pfx/drive_c/users/steamuser/Documents`.

Close the game before you edit. If Steam Cloud reports a conflict afterwards, keep the local files.

## License

Copyright 2026 the1corrupted

FFX-2 Save Editor is licensed under the [Apache License, Version 2.0](LICENSE). Contributions are accepted under the same
license.

Some parts come from other projects and keep their own terms, and for a few of them no license is known.
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) lists them.
