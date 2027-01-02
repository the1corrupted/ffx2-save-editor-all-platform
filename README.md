# FFX-2 Save Editor

FFX-2 Save Editor (ffx2se) edits saves of *Final Fantasy X-2* from the *Final Fantasy X/X-2 HD Remaster*, on Windows and Linux. It is
the sister of the [FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform).

* Edit characters, items, dresspheres, garment grids, creatures, blitzball and the choices of the story.
* Move a save to another point of the story, or start a New Game+.
* Make a new save, compare two saves, or convert a save between Steam and Switch.

![The Characters tab, with level, stats and equipment of Yuna, Rikku and Paine](docs/screenshots/characters.png)

> [!IMPORTANT]
> This is an early version. Copy your save somewhere safe before you edit it, and read the [known limits](#known-limits).

## Credits

The save layout and most addresses come from [ffxx2-save-tool](https://github.com/p4thw4yz/ffxx2-save-tool) by p4thw4yz, which
credits [FFX2SaveEditor](https://github.com/Meth962/FFX2SaveEditor) by Meth962. Further names and the game's letters come from
[Fahrenheit](https://github.com/EvelynTSMG/fahrenheit) by its contributors.

## Download

Get the latest version from the
[Releases page](https://github.com/the1corrupted/ffx2-save-editor-all-platform/releases). There is nothing to install.

* Windows (64-bit): download the `.exe` and run it. It isn't code-signed, so Windows may show "Windows protected
  your PC" the first time. Choose "More info", then "Run anyway".
* Linux (64-bit): extract the `.tar.gz` and run `ffx2se-gui`. It needs glibc 2.35 or newer (Ubuntu 22.04, Fedora 36 or later).

If it doesn't open, see [Troubleshooting](#troubleshooting).

## Getting started

1. Close the game and copy your save.
2. Choose "Open detected saves folder", or Open. No save yet? Choose "Generate me a save".
3. Make your changes. A (?) explains what something does or how it is worked out. Other windows, such as Garment Grid and
   Creatures, open from the blue buttons at the right.
4. Save with Ctrl+S. The first time, the original is kept beside it as a `.bak` file.

The Help button explains every tab and window. You can also [read it here](ffx2se-gui/src/help.md).

## What it can do

| | | |
| --- | --- | --- |
| [![The opening screen](docs/screenshots/opening_screen.png)](docs/screenshots/opening_screen.png) | [![Items, accessories and key items](docs/screenshots/items.png)](docs/screenshots/items.png) | [![The dresspheres and garment grids of the party](docs/screenshots/dresspheres.png)](docs/screenshots/dresspheres.png) |
| [![A garment grid with its dresspheres and who wears it](docs/screenshots/garment_grid.png)](docs/screenshots/garment_grid.png) | [![The abilities of a dressphere](docs/screenshots/abilities.png)](docs/screenshots/abilities.png) | [![Creatures](docs/screenshots/creatures.png)](docs/screenshots/creatures.png) |
| [![Story paths](docs/screenshots/story_paths.png)](docs/screenshots/story_paths.png) | [![Chapter Skip](docs/screenshots/chapter_skip.png)](docs/screenshots/chapter_skip.png) | [![Blitzball](docs/screenshots/blitzball.png)](docs/screenshots/blitzball.png) |
| [![Minigames](docs/screenshots/misc.png)](docs/screenshots/misc.png) | [![The list of warnings](docs/screenshots/warnings.png)](docs/screenshots/warnings.png) | [![Help](docs/screenshots/help.png)](docs/screenshots/help.png) |

### Edit your save

* Characters: level, experience, stats, dressphere, garment grid, accessories and the party order.
* Items: items, accessories, key items, Al Bhed primers and Sphere Break coins. Add ready-made sets, or only what you lack.
* Dresspheres: how many you have, what is on each garment grid, who wears it, and the abilities of each dressphere.
* Story: the scenes that count toward completion, the choices that decide how each place ends, treasure chests, and what can be
  missed. Spoilers stay hidden until you ask for them.
* Creatures: the eight creatures of the party, with level, stats, abilities, equipment and names. Rename them, release them, or
  add any of 191 kinds, also some that no trap catches.
* Blitzball: the party's team, its players and contracts, wins and prizes.
* Misc: gil, play time, the faction, settings, the chocobo ranch and the other minigames with their prizes.

### Change where you are

* Chapter Skip: go forward or back to one of 152 points of the story. You keep the party, its items and its gil. If the
  party is behind, Auto-Build catches it up, and never takes anything away.
* New Game+: start the story over in a copy of your save.
* New game: a new Steam save at the first place where the game lets you save.

### Stay safe

* Undo and redo: every change can be taken back, and each window has a Discard for its own changes. Discard All
  takes back everything.
* Warnings: the ⚠ button lists what looks odd in a save, often with a Fix. Saving asks first if something could break the game, or
  if the file changed since you opened it.
* Autosave: opening the game's own `ffx2_000` offers to go on under another name.
* Details: a summary of the save, a list of what you have changed, and a comparison with another save to copy things from.

## Known limits

* No save changed by this editor has been loaded in the game yet, as far as we know. If you try one, please
  [say how it went](https://github.com/the1corrupted/ffx2-save-editor-all-platform/issues).
* What New Game+ keeps follows guides, not the game itself.
* Only Steam and Switch saves are supported. Switch exports haven't been tried on a console.
* FFX saves need the [FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform).

## Where are my saves?

The editor looks in these places for you. Saves are named `ffx2_000`, `ffx2_001` and so on, without an extension.

| Setup | Folder |
|-------|--------|
| Windows | `%USERPROFILE%\Documents\SQUARE ENIX\FINAL FANTASY X&X-2 HD Remaster\FINAL FANTASY X-2` |
| Windows, Documents moved to OneDrive | `%USERPROFILE%\OneDrive\Documents\SQUARE ENIX\FINAL FANTASY X&X-2 HD Remaster\FINAL FANTASY X-2` |
| Linux / Steam Deck (Proton) | `~/.local/share/Steam/steamapps/compatdata/359870/pfx/drive_c/users/steamuser/Documents/SQUARE ENIX/FINAL FANTASY X&X-2 HD Remaster/FINAL FANTASY X-2` |
| Linux, Flatpak Steam | `~/.var/app/com.valvesoftware.Steam/data/Steam/steamapps/compatdata/359870/pfx/drive_c/users/steamuser/Documents/SQUARE ENIX/FINAL FANTASY X&X-2 HD Remaster/FINAL FANTASY X-2` |

* Autosave: `ffx2_000` is the game's own, and the game can overwrite it. The editor offers to save it under another name.
* Steam Cloud: if Steam reports a conflict after you edit, keep the local files.
* Another Steam library or an SD card: the editor looks there too, in `steamapps/compatdata/359870`.
* Hidden folders on Linux: `.local` and `.var` are hidden. Ctrl+H shows them in most file managers.

## Converting between platforms

Export writes a copy for the other platform, Steam or Switch, and leaves the open file alone.

## Troubleshooting

* The app doesn't open: it needs Direct3D 12, Vulkan or OpenGL. Set `FFX2SE_RENDERER=glow` (OpenGL) or `FFX2SE_RENDERER=wgpu` to
  choose one. The error is also in `ffx2se-gui-error.log` in your temp folder (`%TEMP%` on Windows, usually `/tmp` on Linux).
* Linux, missing libraries: install the usual X11 and Wayland ones, such as `libxkbcommon-x11-0` and `libgl1`.
* Linux, dropping a file does nothing: that doesn't work on Wayland. Use Open, or start the editor through X11 with
  `WAYLAND_DISPLAY= ./ffx2se-gui`.

## Command-line tool

The Linux download includes `ffx2se-cli`. Run it without arguments for all of its commands:

    ffx2se-cli info ffx2_001                 # platform, checksum, party and progress
    ffx2se-cli compare ffx2_001 ffx2_002     # everything that differs
    ffx2se-cli set ffx2_001 gil 50000
    ffx2se-cli skip ffx2_001 32 build -o ffx2_101
    ffx2se-cli convert ffx2_001 switch -o ffx2_main_001
    ffx2se-cli new ffx2_010

A change is written to the file itself and the original kept as `.bak`, unless `-o` names another file.

## Building from source

See [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

## License

Copyright 2026 the1corrupted

FFX-2 Save Editor is licensed under the [Apache License, Version 2.0](LICENSE). Contributions are accepted under the same
license. Some parts come from other projects and keep their own terms, listed in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

This is an unofficial tool, not affiliated with or endorsed by Square Enix.
