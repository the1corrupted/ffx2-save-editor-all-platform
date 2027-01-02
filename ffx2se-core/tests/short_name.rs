//! Everything of ours is called ffx2se for short, so that nobody takes it for another tool. See "Names" in
//! docs/DEVELOPMENT.md.

use std::path::{Path, PathBuf};

/// The repository keeps its full name, and FandomSpot has a page with such an address.
const NOT_OURS: [&str; 2] = ["ffx2-save-editor-all-platform", "ffx2-best-dresspheres"];

fn text_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if !["target", ".git", "fixtures", "screenshots"].contains(&&*name) {
                text_files(&path, out)?;
            }
        } else if name != "short_name.rs" {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn the_short_name_is_ffx2se_everywhere() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = vec![];
    text_files(root, &mut files).unwrap();
    assert!(files.len() > 50);
    for path in files {
        assert!(!path.strip_prefix(root).unwrap().to_string_lossy().contains("ffx2-"), "{}", path.display());
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let text = NOT_OURS.iter().fold(text, |t, name| t.replace(name, ""));
        // The notes of 0.1.1 say what the programs were called before.
        for (i, line) in text.lines().enumerate().filter(|l| !l.1.contains("The programs have new names")) {
            let old =
                ["ffx2-", "ffx2_core", "ffx2_gui", "FFX2_RENDERER", "FFX2_WINDOW"].iter().find(|n| line.contains(**n));
            assert!(old.is_none(), "{}:{}: {line}", path.display(), i + 1);
        }
    }
}
