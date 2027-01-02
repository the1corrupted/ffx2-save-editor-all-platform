//! Two real saves for the unit tests. `THIRD_PARTY_NOTICES.md` says where they come from.

use crate::format::SaveFile;
use crate::save::Save;
use std::ops::Deref;
use std::path::{Path, PathBuf};

pub const PC: &[u8] = include_bytes!("../tests/fixtures/pc_ffx2_001");
pub const SWITCH: &[u8] = include_bytes!("../tests/fixtures/switch_ffx2_main_001");

pub fn pc() -> Save {
    SaveFile::parse(PC).unwrap().save
}

pub fn switch() -> Save {
    SaveFile::parse(SWITCH).unwrap().save
}

/// A new folder for the files of one test, deleted when the test ends.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("ffx2se-core-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}

impl Deref for Folder {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
