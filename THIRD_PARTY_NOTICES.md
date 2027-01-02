# Licensing and Third-Party Notices

FFX-2 Save Editor (ffx2se) is an unofficial save editor for *Final Fantasy X-2 HD Remaster*. This file says which license its own code
has, and where everything else comes from.

## Project license

Its own code is licensed under the Apache License, Version 2.0, in [`LICENSE`](LICENSE). That license does not extend to the
material in sections 2 to 5, which keeps the terms of its owners.

## 1. Original work

The app, the command-line tool, the list of what a save holds, the warnings, Chapter Skip, Auto-Build and the scene descriptions were
written for this project, from the game's own tables and event scripts and from comparing saves.

The look of the app and its startup code come from
[FFX Save Editor](https://github.com/the1corrupted/ffx-save-editor-all-platform) (Apache-2.0), by the same author.

## 2. Third-party sources

### ffxx2-save-tool (MIT)

The save layout, most field offsets and the two sample saves in `ffx2se-core/tests/fixtures` come from
[p4thw4yz/ffxx2-save-tool](https://github.com/p4thw4yz/ffxx2-save-tool).

> MIT License. Copyright (c) 2026 p4thw4yz

### Fahrenheit (MIT)

The names and offsets of further fields, item and dressphere numbers and the game's text encoding come from
[EvelynTSMG/fahrenheit](https://github.com/EvelynTSMG/fahrenheit).

> MIT License. Copyright (c) 2023-2025 The Fahrenheit contributors

Both are used under these terms:

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
> rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
> persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
> Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
> WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
> COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
> OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

### FFX2SaveEditor (credit only)

ffxx2-save-tool credits [Meth962/FFX2SaveEditor](https://github.com/Meth962/FFX2SaveEditor), which states no license, for
its FFX-2 offsets. This program has none of its code or descriptions. Which bits belong to scenes was checked against the
game's own scripts, the scene descriptions were written for this program, and the names of items, accessories,
dresspheres, garment grids and key items were compared with the game's English tables.

### Ubuntu font (Ubuntu Font Licence 1.0)

The bold text of the app is in Ubuntu Bold, Copyright 2011 Canonical Ltd., unchanged, from
[google/fonts](https://github.com/google/fonts/tree/main/ufl/ubuntu). Its license is in `ffx2se-gui/fonts/UFL.txt`, and in
`THIRD_PARTY_LICENSES.txt` of each release.

### Catppuccin (MIT)

The colors are the Mocha palette of [Catppuccin](https://github.com/catppuccin/catppuccin), Copyright (c) 2021 Catppuccin, used
under the same MIT terms as above.

### Game data

The names, numbers, short descriptions and dialogue of *Final Fantasy X-2* belong to Square Enix. This project contains none of
the game's files.

## 3. Bundled save files

The two saves in `ffx2se-core/tests/fixtures` come from ffxx2-save-tool (section 2). They are only used by the tests.

## 4. Rust dependencies

The libraries in `Cargo.lock`, such as eframe/egui and rfd, belong to their authors and keep their own licenses. Each release has
them in `THIRD_PARTY_LICENSES.txt`.

## 5. Trademarks

*Final Fantasy X-2*, Steam and Nintendo Switch are trademarks of their owners. This project isn't affiliated with or endorsed by
Square Enix or any of them.
