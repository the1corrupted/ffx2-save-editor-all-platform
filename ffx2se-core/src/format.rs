//! Save files: which platform they are from, reading, writing and converting them.
//!
//! | Platform   | File size | Contents                                                       |
//! |------------|-----------|----------------------------------------------------------------|
//! | PC (Steam) | 91,808    | save data                                                      |
//! | Switch     | 91,816    | Unix time (little-endian u32), four zero bytes, then save data |

use crate::save::{Save, SAVE_LEN};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const SWITCH_HEADER_LEN: usize = 8;
/// Every FFX save of the HD Remaster is about this long, on all platforms.
const FFX_LENS: [usize; 3] = [25848, 26872, 26880];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Pc,
    Switch,
}

impl Platform {
    pub fn name(self) -> &'static str {
        match self {
            Platform::Pc => "PC (Steam)",
            Platform::Switch => "Nintendo Switch",
        }
    }

    /// For a button.
    pub fn short(self) -> &'static str {
        match self {
            Platform::Pc => "Steam",
            Platform::Switch => "Switch",
        }
    }

    pub fn parse(s: &str) -> Option<Platform> {
        match s.to_ascii_lowercase().as_str() {
            "pc" | "steam" => Some(Platform::Pc),
            "switch" | "ns" => Some(Platform::Switch),
            _ => None,
        }
    }
}

/// An open save file: the save data and what surrounds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    pub save: Save,
    platform: Platform,
    /// The bytes before the save data, kept as they were.
    header: Vec<u8>,
}

impl SaveFile {
    /// Read a save file. The size tells the platform. A wrong checksum is no error here: see `Save::crc_status`.
    pub fn parse(raw: &[u8]) -> Result<SaveFile, String> {
        const SWITCH_LEN: usize = SAVE_LEN + SWITCH_HEADER_LEN;
        let platform = match raw.len() {
            SAVE_LEN => Platform::Pc,
            SWITCH_LEN => Platform::Switch,
            n if FFX_LENS.contains(&n) => return Err("this looks like a Final Fantasy X save, not X-2".into()),
            n => {
                return Err(format!("not an FFX-2 save: {n} bytes, expected {SAVE_LEN} (PC) or {SWITCH_LEN} (Switch)"))
            }
        };
        let (header, data) = raw.split_at(raw.len() - SAVE_LEN);
        Ok(SaveFile { save: Save::from_bytes(data)?, platform, header: header.to_vec() })
    }

    /// A file for the PC version.
    pub fn for_pc(save: Save) -> SaveFile {
        SaveFile { save, platform: Platform::Pc, header: Vec::new() }
    }

    pub fn open(path: &Path) -> Result<SaveFile, String> {
        let raw = std::fs::read(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
        SaveFile::parse(&raw)
    }

    pub fn platform(&self) -> Platform {
        self.platform
    }

    /// The whole file, with a fresh checksum. An unedited save with a valid checksum comes back byte for byte.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut save = self.save.clone();
        save.update_crc();
        [&self.header, save.bytes()].concat()
    }

    /// The same save for another platform.
    pub fn convert(&self, to: Platform) -> SaveFile {
        let header = match to {
            _ if to == self.platform => self.header.clone(),
            Platform::Pc => Vec::new(),
            Platform::Switch => {
                let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32);
                [now.to_le_bytes(), [0; 4]].concat()
            }
        };
        SaveFile { save: self.save.clone(), platform: to, header }
    }

    /// Write the file. The first time a file is replaced, the original is kept next to it as `<name>.bak`, whose path
    /// is returned. The new file is written in full before it takes the old one's place.
    pub fn write(&self, path: &Path) -> Result<Option<PathBuf>, String> {
        let beside = |ext: &str| {
            let mut p = path.as_os_str().to_owned();
            p.push(ext);
            PathBuf::from(p)
        };
        let (bak, tmp) = (beside(".bak"), beside(".tmp"));
        let mut kept = None;
        if path.exists() && !bak.exists() {
            std::fs::copy(path, &bak).map_err(|e| format!("backup failed, nothing written: {e}"))?;
            kept = Some(bak);
        }
        std::fs::write(&tmp, self.to_bytes()).and_then(|()| std::fs::rename(&tmp, path)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("can't write {}: {e}", path.display())
        })?;
        Ok(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{PC, SWITCH};
    use crate::save::CrcStatus;

    #[test]
    fn real_saves_are_recognised_and_written_back_unchanged() {
        for (raw, platform) in [(PC, Platform::Pc), (SWITCH, Platform::Switch)] {
            let f = SaveFile::parse(raw).unwrap();
            assert_eq!(f.platform(), platform);
            assert!(matches!(f.save.crc_status(), CrcStatus::Valid(_)));
            assert!(f.to_bytes() == raw);
        }
    }

    #[test]
    fn converting_there_and_back_changes_nothing() {
        let pc = SaveFile::parse(PC).unwrap();
        let switch = pc.convert(Platform::Switch);
        let raw = switch.to_bytes();
        assert_eq!((raw.len(), &raw[4..8]), (SWITCH.len(), &[0u8; 4][..]));
        assert!(SaveFile::parse(&raw).unwrap().convert(Platform::Pc).to_bytes() == PC);
        assert!(SaveFile::parse(SWITCH).unwrap().convert(Platform::Pc).to_bytes() == SWITCH[8..]);
    }

    #[test]
    fn other_files_are_refused() {
        assert!(SaveFile::parse(&[0; 26880]).unwrap_err().contains("Final Fantasy X save"));
        assert!(SaveFile::parse(&[]).is_err());
        assert!(SaveFile::parse(&PC[1..]).is_err());
    }

    #[test]
    fn writing_keeps_the_first_original() {
        let dir = std::env::temp_dir().join(format!("ffx2se-core-write-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ffx2_001");
        std::fs::write(&path, PC).unwrap();
        let mut f = SaveFile::open(&path).unwrap();
        f.save.set_uint(0x7818, 4, 5).unwrap();
        let bak = f.write(&path).unwrap().unwrap();
        assert!(f.write(&path).unwrap().is_none());
        assert!(std::fs::read(bak).unwrap() == PC);
        assert!(std::fs::read(&path).unwrap() == f.to_bytes());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
