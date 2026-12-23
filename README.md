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
cargo test
```

On Linux the app needs the usual X11 or Wayland libraries (for example `libxkbcommon-x11-0`, `libgl1`).

[`docs/FORMAT.md`](docs/FORMAT.md) describes the save format and how each part was checked.
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) credits the projects this builds on.

## Where are my saves?

The Steam version keeps them in your Documents folder, under
`SQUARE ENIX/FINAL FANTASY X&X-2 HD Remaster/FINAL FANTASY X-2`, as `ffx2_000`, `ffx2_001` and so on. On Linux and Steam Deck
that Documents folder is
`~/.local/share/Steam/steamapps/compatdata/359870/pfx/drive_c/users/steamuser/Documents`.

Close the game before you edit. If Steam Cloud reports a conflict afterwards, keep the local files.
