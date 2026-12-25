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
