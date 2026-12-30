# FFX-2 Save Editor

A save editor for *Final Fantasy X-2* (from *Final Fantasy X/X-2 HD Remaster*), in Rust. It is the sister of the
[FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform).

![The Characters tab](docs/screenshots/characters.png)

**Early version.** It reads and writes Steam and Switch saves with a correct checksum, but no edited save has been
loaded in the game yet. Keep a copy of your saves. The editor also keeps the first original as `.bak`.

* `ffx2-gui`: the desktop app.
* `ffx2-core`: everything that touches bytes, and the command-line tool `ffx2-save-editor`.

```
cargo run --release -p ffx2-gui -- [save-file]
cargo run --release -p ffx2-core -- info ffx2_001
cargo run --release -p ffx2-core -- compare ffx2_001 ffx2_002
cargo test
```

On Linux the app needs the usual X11 or Wayland libraries (for example `libxkbcommon-x11-0`, `libgl1`).

[`docs/FORMAT.md`](docs/FORMAT.md) describes the save format and how each part was checked.
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) credits the projects this builds on.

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
lists that Shinra's computer on the airship keeps.

What the steps are stays hidden until you tick **Show spoilers**. The rules come from the game's scripts. How a changed save
plays on is untested.

![The story paths, without spoilers](docs/screenshots/story-paths.png)

## Comparing two saves

**Compare…** in the top bar lists what differs between the open file and another save, from the one with less play time to
the one with more. Neither file is changed, and unsaved edits aren't counted.

This is the way to find out what an unknown value does: save in the game, do one thing, save in another slot, and compare
the two. **Unmapped values** are the parts of the save the editor has no field for, with their address. The names under
"Someone has an idea" are leads from Fahrenheit that no pair of saves has confirmed yet. First compare two saves with nothing
done in between: what differs there, such as play time, is noise in every other pair.

## Where are my saves?

The Steam version keeps them in your Documents folder, under
`SQUARE ENIX/FINAL FANTASY X&X-2 HD Remaster/FINAL FANTASY X-2`, as `ffx2_000`, `ffx2_001` and so on. On Linux and Steam Deck
that Documents folder is
`~/.local/share/Steam/steamapps/compatdata/359870/pfx/drive_c/users/steamuser/Documents`.

Close the game before you edit. If Steam Cloud reports a conflict afterwards, keep the local files.
