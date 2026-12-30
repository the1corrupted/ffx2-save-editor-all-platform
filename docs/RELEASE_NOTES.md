The first release of FFX-2 Save Editor, a save editor for *Final Fantasy X-2* from *Final Fantasy X/X-2 HD Remaster*. It is the sister of the [FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform), and runs on Windows and Linux.

> [!WARNING]
> **No save changed by this editor has been loaded in the game yet.** Work on a copy, change a little at a time, and keep your original. If you try one, please [say how it went](https://github.com/the1corrupted/ffx2-save-editor-all-platform/issues).

## Download

There is nothing to install.

* **Windows (64-bit):** the `.exe`. It isn't code-signed, so Windows may show "Windows protected your PC" the first time. Choose "More info", then "Run anyway".
* **Linux (64-bit):** the `.tar.gz`. Extract it and run `ffx2-gui`. It needs glibc 2.35 or newer (Ubuntu 22.04, Fedora 36 or later). The command-line tool `ffx2-save-editor` is in there too.

## What it can do

* **Saves:** open Steam and Switch saves, and export from one to the other. Start a new game, or a New Game Plus from a save you have.
* **Characters:** level, stats, accessories and party order.
* **Items:** items, accessories, key items and Al Bhed primers.
* **Garment Grid Editor:** the dresspheres on each grid, who wears it, and the abilities of each dressphere.
* **Story:** completion scenes, the choices that decide how each place ends, chests, and what can be missed. Spoilers stay hidden until you ask for them.
* **Chapter Skip and Auto-Build:** move a save to one of 152 points of the story, then catch the party up to it.
* **Minigames:** blitzball team, creatures, Sphere Break coins, chocobo ranch and more.
* **Compare:** see what differs between two saves, and copy single things over.

## Safety

* The first time you save over a file, the original is kept beside it as `.bak`.
* Warnings list values that could break something in the game, each with a Fix.
* Every change can be undone, and you can review all of them before saving.

Close the game before you edit. If Steam Cloud reports a conflict afterwards, keep the local files.

The Help button explains every tab. You can also [read it here](https://github.com/the1corrupted/ffx2-save-editor-all-platform/blob/main/ffx2-gui/src/help.md).
