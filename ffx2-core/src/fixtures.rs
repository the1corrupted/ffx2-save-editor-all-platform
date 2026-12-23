//! Two real saves for the unit tests. `THIRD_PARTY_NOTICES.md` says where they come from.

use crate::format::SaveFile;
use crate::save::Save;

pub const PC: &[u8] = include_bytes!("../tests/fixtures/pc_ffx2_001");
pub const SWITCH: &[u8] = include_bytes!("../tests/fixtures/switch_ffx2_main_001");

pub fn pc() -> Save {
    SaveFile::parse(PC).unwrap().save
}

pub fn switch() -> Save {
    SaveFile::parse(SWITCH).unwrap().save
}
