# Releases

GitHub Actions (`.github/workflows/rust.yml`) runs the tests and builds release binaries for pushes
to `main` and pull requests that change code: `ffx2-core/`, `ffx2-gui/`, `Cargo.toml`, `Cargo.lock`,
`tools/` or the workflow itself. README, licence and other doc-only changes skip it. Version tags always build,
and *Run workflow* on the Actions tab builds on demand. Builds from pushes and pull requests can be
downloaded from the "Artifacts" section of the workflow run.

* Windows: `ffx2-save-editor-<version>-windows-x86_64.exe`, the GUI only, built with MSVC and the C
  runtime linked statically.
* Linux: `ffx2-save-editor-<version>-linux-x86_64.tar.gz` with both binaries, the README and the
  licence files, built on Ubuntu 22.04 (so it needs glibc 2.35 or newer).
* `THIRD_PARTY_LICENSES.txt`: the library and font licences, also in the Linux archive. Made by
  `tools/gen_licenses.py` with [cargo-about](https://github.com/EmbarkStudios/cargo-about). The build
  fails if a new library has a licence that isn't in `tools/about.toml`.

To prepare a release, bump `version` in both crates' `Cargo.toml` and run `cargo build`, which updates
`Cargo.lock` to match (the workflow builds with `--locked` and fails if it doesn't). The About window
shows this version.

Then rewrite the two texts for the new version. There is one copy of each, and git history keeps the old ones:

* [`RELEASE_NOTES.md`](RELEASE_NOTES.md): the notes for the GitHub release. Paste them there, since the workflow doesn't read this file.
* [`NEXUSMODS.bbcode`](NEXUSMODS.bbcode): the description of the Nexus Mods page.

Nexus Mods takes `.zip` files. Pack the release's files again for it, the license files with the `.exe` too. Make the
Linux one on Linux with `zip -r`, so that the programs stay executable.

Once that is on `main`, push a version tag:

```
git tag v0.1.0
git push origin v0.1.0
```

Creating the release (with a new tag) on GitHub's website works too. The workflow builds the
files and attaches them to the release. If the release doesn't exist yet, it creates one with
auto-generated notes, so to publish written notes, create the release on the website with them. This takes
about six minutes, so a release made on the website shows only the source archives until the build
finishes.
