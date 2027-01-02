//! Everything the editor knows about Final Fantasy X-2 HD Remaster saves, without any user interface.
//!
//! Start with `format::SaveFile`, which opens and writes a file, and `save::Save`, the data in it. `layout`
//! lists every part of that data. `docs/DEVELOPMENT.md` describes the save and how each part was checked.

pub mod abilities;
pub mod about;
pub mod auto_build;
pub mod bestiary;
pub mod blitzball;
pub mod changes;
pub mod checks;
pub mod chocobos;
pub mod coins;
pub mod compare;
pub mod copying;
pub mod crc;
pub mod creatures;
pub mod experiment;
pub mod fields;
pub mod format;
pub mod garment_grids;
pub mod inventory;
pub mod layout;
pub mod names;
pub mod new_save;
pub mod pods;
pub mod raw;
pub mod received;
pub mod save;
pub mod saves_folder;
pub mod settings;
pub mod stats;
pub mod story;
pub mod supplies;
pub mod tales;
pub mod text;
pub mod unmapped;

#[cfg(test)]
mod fixtures;
