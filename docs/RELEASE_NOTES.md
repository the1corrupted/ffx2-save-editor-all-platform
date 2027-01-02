Version 0.1.1 makes the editor easier to read and use, and adds to creatures, warnings and new saves. FFX-2 Save Editor edits saves of *Final Fantasy X-2* from the *Final Fantasy X/X-2 HD Remaster*. It is the sister of the [FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform), and runs on Windows and Linux.

> [!WARNING]
> No save changed by this editor has been loaded in the game yet. Work on a copy, change a little at a time, and keep your original. If you try one, please [say how it went](https://github.com/the1corrupted/ffx2-save-editor-all-platform/issues).

> [!IMPORTANT]
> The programs have new names: `ffx2-gui` is now `ffx2se-gui`, and the command-line tool `ffx2-save-editor` is now `ffx2se-cli`. Update shortcuts and scripts that use the old ones. `FFX2_RENDERER` is now `FFX2SE_RENDERER`.

## New in 0.1.1

### Easier to use

* Every tab and window has the same look: larger text, one search box, and headings that stand out by size. Blue text opens a window. The colors are the Mocha palette of [Catppuccin](https://catppuccin.com/palette).
* A (?) beside items, accessories, garment grids and creature abilities says what they do, in the game's own words. Beside each stat, it shows how the game works that stat out.
* Undo, Redo, Discard, Save and Help are in every window, in the same order. Discard takes back what you changed in that window only. Discard All, which used to be Revert, takes back everything.
* Each value has one place. The faction and ATB Mode are on the General page of Misc, and the goals of the minigames are on its Minigames page. Which dresspheres and garment grids the party owns is set on the Dresspheres tab.
* One Show spoilers box works for the whole editor, and now also covers scenes, monsters and the people among the creatures.
* Everything that needed a right click also has a button.
* Nothing overlaps anymore when the window is small.
* Details opens with a summary of the save. Raw bytes shows where each value is stored.
* On Linux with Wayland, such as SteamOS, the editor is a Wayland window. Files can't be dropped on it there, so use "Open detected saves folder".

### More to edit

* Creatures can be renamed, dressed and released. 64 kinds that no trap catches can be added too, such as bosses and Kimahri.
* 16 more treasure chests, in Guadosalam, the Floating Ruins, Mt. Gagazet and the Farplane.

### Safer

* A pop-up when you open the game's autosave, which offers to go on under another name.
* Warnings for creatures, blitzball, Sphere Break coins, trap pods, the chocobo ranch and the Experiment.
* Programs and other files that aren't saves are refused, even when they have the size of one. Damaged saves still open.
* The editor asks before it clears a list or skips back in the story.

### Fixed

* Looking at a number above its limit, as in a damaged save, no longer lowers it. Only an edit does.
* New games now match what the game itself writes at the first save sphere.
* Auto-Build and the suggested items also work before the first save sphere.

## Download

There is nothing to install.

* Windows (64-bit): the `.exe`. It isn't code-signed, so Windows may show "Windows protected your PC" the first time. Choose "More info", then "Run anyway".
* Linux (64-bit): the `.tar.gz`. Extract it and run `ffx2se-gui`. It needs glibc 2.35 or newer (Ubuntu 22.04, Fedora 36 or later). The command-line tool `ffx2se-cli` is in there too.

## What it can do

* Saves: open Steam and Switch saves, and export from one to the other. Start a new game, or a New Game Plus from a save you have.
* Characters: level, stats, accessories and party order.
* Items: items, accessories, key items and Al Bhed primers.
* Garment Grid Editor: the dresspheres on each grid, who wears it, and the abilities of each dressphere.
* Story: completion scenes, the choices that decide how each place ends, chests, and what can be missed. Spoilers stay hidden until you ask for them.
* Chapter Skip and Auto-Build: move a save to one of 152 points of the story, then catch the party up to it.
* Creatures: level, stats, abilities, equipment and names of the eight in the party.
* Minigames: blitzball team, Sphere Break coins, chocobo ranch and more.
* Compare: see what differs between two saves, and copy single things over.

## Safety

* The first time you save over a file, the original is kept beside it as `.bak`.
* Warnings list values that could break something in the game, each with a Fix.
* Every change can be undone, and you can review all of them before saving.
* The game's autosave is only edited after you confirm it.

Close the game before you edit. If Steam Cloud reports a conflict afterwards, keep the local files.

The Help button explains every tab. You can also [read it here](https://github.com/the1corrupted/ffx2-save-editor-all-platform/blob/v0.1.1/ffx2se-gui/src/help.md).
