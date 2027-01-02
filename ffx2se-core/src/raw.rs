//! The bytes behind what a screen shows, with their names from `layout`. For the "Raw bytes" part of each screen, which only
//! shows them.

use crate::layout::{self, span, Character, GRID_ROOM};
use crate::{abilities, fields};
use std::ops::Range;

/// Most bytes in one line.
const LINE: usize = 16;

/// Bytes that belong together, at most a line of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub bytes: Range<usize>,
    /// Empty if nobody knows.
    pub name: String,
}

/// The lines for some parts of the save.
pub fn rows(parts: &[Range<usize>]) -> Vec<Row> {
    let mut out = Vec::new();
    for part in parts {
        for e in
            layout::entries().iter().filter(|e| e.offset < part.end && e.offset + e.kind.size() * e.count > part.start)
        {
            let size = e.kind.size();
            let end = (e.offset + size * e.count).min(part.end);
            let mut at = e.offset.max(part.start);
            while at < end {
                let next = (at + LINE).min(end);
                let first = layout::place(at).name;
                let name = match () {
                    _ if e.gap => String::new(),
                    _ if first.is_empty() => plain(&e.name, e.count, (at - e.offset) / size),
                    _ if next - at > size && size > 1 => format!("{first} and on"),
                    _ => first,
                };
                out.push(Row { bytes: at..next, name });
                at = next;
            }
        }
    }
    out
}

fn plain(name: &str, count: usize, index: usize) -> String {
    let name = name.replace('_', " ");
    if count > LINE {
        format!("{name}, from {}", index + 1)
    } else {
        name
    }
}

fn nth(all: Range<usize>, size: usize, i: usize) -> Range<usize> {
    all.start + size * i..all.start + size * (i + 1)
}

/// One of the three girls.
pub fn character(who: usize) -> Vec<Range<usize>> {
    vec![nth(span!(party), size_of::<Character>(), who)]
}

pub fn bag() -> Vec<Range<usize>> {
    vec![span!(items), span!(item_counts), span!(accessories), span!(accessory_counts), span!(key_items)]
}

pub fn coins() -> Vec<Range<usize>> {
    vec![span!(coins), span!(coin_numbers), span!(coins_known)]
}

pub fn pods() -> Vec<Range<usize>> {
    vec![span!(trap_pod_count), span!(trap_pods)]
}

pub fn dresspheres() -> Vec<Range<usize>> {
    vec![span!(garment_grids), span!(dresspheres)]
}

/// The places of a garment grid.
pub fn garment_grid(grid: usize) -> Vec<Range<usize>> {
    vec![nth(span!(grid_spheres), GRID_ROOM, grid)]
}

/// The ability points for the abilities of a dressphere.
pub fn learned(who: usize, sphere: usize) -> Vec<Range<usize>> {
    let record = abilities::record(who, sphere);
    let mut all: Vec<_> =
        abilities::tree(sphere).iter().filter_map(|s| abilities::points_at(record, s.lesson.ability)).collect();
    all.sort_unstable();
    all.into_iter().map(|(at, size)| at..at + size).collect()
}

pub fn scenes() -> Vec<Range<usize>> {
    vec![span!(scenes_unseen)]
}

fn one(range: Range<usize>) -> Vec<Range<usize>> {
    std::iter::once(range).collect()
}

/// The flags and counters of the event scripts.
pub fn story_flags() -> Vec<Range<usize>> {
    one(span!(scenario_list).start..span!(chapter).end)
}

pub fn monsters() -> Vec<Range<usize>> {
    one(span!(monsters_met).start..span!(monsters_defeated_oversoul).end)
}

pub fn people() -> Vec<Range<usize>> {
    vec![span!(people_met)]
}

pub fn tales() -> Vec<Range<usize>> {
    vec![span!(tales_complete), span!(tales_count)]
}

pub fn ranch() -> Vec<Range<usize>> {
    one(span!(ranch_chocobos).start..span!(chocobo_hearts).end)
}

pub fn machina() -> Vec<Range<usize>> {
    vec![span!(machina_parts)]
}

pub fn config() -> Vec<Range<usize>> {
    vec![span!(config)]
}

pub fn blitzball() -> Vec<Range<usize>> {
    vec![crate::blitzball::REGION]
}

pub fn creature(slot: usize) -> Vec<Range<usize>> {
    crate::creatures::parts(slot).to_vec()
}

/// Plain numbers, by their names.
pub fn of_fields(names: &[&str]) -> Vec<Range<usize>> {
    names.iter().filter_map(|n| fields::find(n).ok()).map(|f| f.offset..f.offset + f.kind.size()).collect()
}

/// Where the save is in the story, and what Chapter Skip goes by.
pub fn progress() -> Vec<Range<usize>> {
    of_fields(&["chapter", "story_progress", "room", "spawn_point", "last_room", "last_spawn_point"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_of_a_screen_is_in_one_line() {
        let all = [
            character(2),
            bag(),
            coins(),
            pods(),
            dresspheres(),
            garment_grid(63),
            learned(1, 1),
            scenes(),
            story_flags(),
            monsters(),
            people(),
            tales(),
            ranch(),
            machina(),
            config(),
            blitzball(),
            creature(7),
            progress(),
        ];
        for parts in all {
            let rows = rows(&parts);
            let bytes: Vec<usize> = rows.iter().flat_map(|r| r.bytes.clone()).collect();
            assert_eq!(bytes, parts.iter().flat_map(|p| p.clone()).collect::<Vec<_>>());
            assert!(!rows.is_empty() && rows.iter().all(|r| r.bytes.len() <= LINE));
        }
        assert_eq!(progress().len(), 6);
        assert_eq!(rows(&character(1))[0].name, "Character record: Rikku, start of the name");
    }
}
