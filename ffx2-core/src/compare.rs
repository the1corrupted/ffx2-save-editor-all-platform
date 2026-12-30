//! Everything that differs between two saves, to find out what an unknown value does: save, do one thing, save in
//! another slot, and compare. `changes` is the short version of this, for unsaved edits.

use crate::bestiary::{self, Known};
use crate::copying::What;
use crate::fields::{self, Kind, Value, CHARACTERS};
use crate::inventory::{self, Bag, ACCESSORIES, ITEMS};
use crate::layout::{self, span, Character};
use crate::save::{Save, SAVE_LEN};
use crate::{abilities, blitzball, crc, creatures, garment_grids, names, settings, stats, story, tales};
use std::mem::offset_of;
use std::ops::Range;

/// Which way a value went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Up,
    Down,
    Other,
}

impl From<std::cmp::Ordering> for Sign {
    fn from(way: std::cmp::Ordering) -> Sign {
        match way {
            std::cmp::Ordering::Greater => Sign::Up,
            std::cmp::Ordering::Less => Sign::Down,
            std::cmp::Ordering::Equal => Sign::Other,
        }
    }
}

impl Sign {
    pub fn mark(self) -> &'static str {
        match self {
            Sign::Up => "+",
            Sign::Down => "−",
            Sign::Other => "~",
        }
    }

    fn of<T: PartialOrd>(old: T, new: T) -> Sign {
        if new > old {
            Sign::Up
        } else if new < old {
            Sign::Down
        } else {
            Sign::Other
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub sign: Sign,
    pub text: String,
    /// What to copy to make the older save like the newer one here. None if that can't be done apart from the rest.
    pub what: Option<What>,
}

/// Changes to one part of the save that the editor knows, such as the items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub title: &'static str,
    pub lines: Vec<Line>,
}

/// A change of a value that the editor has no field for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawChange {
    pub offset: usize,
    /// 1, 2, 4 or 8 bytes.
    pub size: usize,
    pub old: u64,
    pub new: u64,
    /// The bits that differ, without those that a known value explains.
    pub bits: u64,
    /// What it might be. Empty if nobody knows.
    pub name: String,
}

impl RawChange {
    pub fn address(&self) -> String {
        format!("0x{:05X}", self.offset)
    }

    /// "bit 3 on, bit 5 off"
    pub fn switches(&self) -> String {
        let bits = (0..8 * self.size).filter(|b| self.bits >> b & 1 == 1);
        let text = |b: usize| format!("bit {b} {}", if self.new >> b & 1 == 1 { "on" } else { "off" });
        bits.map(text).collect::<Vec<_>>().join(", ")
    }

    /// "8 (0x08)"
    pub fn number(&self, v: u64) -> String {
        format!("{v} (0x{v:0width$X})", width = 2 * self.size)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Comparison {
    /// What the editor has a field for.
    pub known: Vec<Group>,
    /// All the rest, in order of address.
    pub unmapped: Vec<RawChange>,
}

impl Comparison {
    pub fn is_empty(&self) -> bool {
        self.known.is_empty() && self.unmapped.is_empty()
    }

    /// The whole list as plain text, to keep or pass on.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for g in &self.known {
            out += &format!("{}:\n", g.title);
            for l in &g.lines {
                out += &format!("{} {}\n", l.sign.mark(), l.text);
            }
        }
        if !self.unmapped.is_empty() {
            out += "Unmapped values:\n";
        }
        for r in &self.unmapped {
            let name = if r.name.is_empty() { "unknown" } else { &r.name };
            let (old, new) = (r.number(r.old), r.number(r.new));
            out += &format!("{}: {old} to {new}; {}; {name}\n", r.address(), r.switches());
        }
        out
    }
}

/// How well a monster is known, by how many of `Known` it has.
const RANKS: [&str; 4] = ["not met", "met", "defeated", "defeated in Oversoul"];

/// Two saves, and which of their bits a line of the list explains.
struct Diff<'a> {
    old: &'a Save,
    new: &'a Save,
    seen: Vec<u8>,
    known: Vec<Group>,
}

impl Diff<'_> {
    fn add(&mut self, title: &'static str, sign: Sign, text: String, what: Option<What>) {
        let line = Line { sign, text, what };
        match self.known.iter_mut().find(|g| g.title == title) {
            Some(g) => g.lines.push(line),
            None => self.known.push(Group { title, lines: vec![line] }),
        }
    }

    fn see(&mut self, bytes: Range<usize>) {
        self.seen[bytes].fill(0xFF);
    }

    /// Explain one bit. Returns what it is now if it changed.
    fn bit(&mut self, offset: usize, bit: usize) -> Result<Option<bool>, String> {
        self.seen[offset + bit / 8] |= 1 << (bit % 8);
        let new = self.new.bit(offset, bit)?;
        Ok((self.old.bit(offset, bit)? != new).then_some(new))
    }

    /// Explain the copy of a value, if it has the value in both saves. If not, that is worth a line of its own.
    fn copy(&mut self, copy: usize, of: usize, len: usize) -> Result<(), String> {
        if self.old.get(copy, len)? == self.old.get(of, len)? && self.new.get(copy, len)? == self.new.get(of, len)? {
            self.see(copy..copy + len);
        }
        Ok(())
    }

    fn fields(&mut self) -> Result<(), String> {
        // `computer` lists the people and the fiend tales by name.
        let by_name = |at: usize| span!(people_met).contains(&at) || span!(tales_complete).contains(&at);
        for f in fields::all().iter().filter(|f| !by_name(f.offset)) {
            let size = f.kind.size();
            self.see(f.offset..f.offset + size);
            if let Some(copy) = f.header_copy {
                self.copy(copy, f.offset, if f.kind == Kind::U16 { 1 } else { size })?;
            }
            if self.old.get(f.offset, size)? == self.new.get(f.offset, size)? {
                continue;
            }
            let sign = match (f.read(self.old)?, f.read(self.new)?) {
                (Value::Int(a), Value::Int(b)) => Sign::of(a, b),
                (Value::Float(a), Value::Float(b)) => Sign::of(a, b),
                _ => Sign::Other,
            };
            let title = CHARACTERS.into_iter().find(|c| f.name.starts_with(&c.to_lowercase())).unwrap_or("General");
            let show = |v: Value| match v {
                Value::Int(id) if f.name.ends_with("_dressphere") => {
                    names::worn_dressphere(id).map_or(v.to_string(), str::to_string)
                }
                v => v.to_string(),
            };
            let (a, b) = (show(f.read(self.old)?), show(f.read(self.new)?));
            self.add(title, sign, format!("{}: {a} to {b}", f.label()), What::field(f));
        }
        for i in 0..self.old.names.len() {
            let (a, b) = (fields::character_name(self.old, i)?, fields::character_name(self.new, i)?);
            if a != b {
                let (at, len) = (span!(names).start, self.old.names[i].len());
                self.see(at + i * len..at + (i + 1) * len);
                self.add("Names", Sign::Other, format!("Character {}: {a} to {b}", i + 1), None);
            }
        }
        Ok(())
    }

    /// By content, because the place of an item in the list means nothing.
    fn bag(&mut self, bag: &Bag, title: &'static str, what: fn(usize) -> What) -> Result<(), String> {
        let mut moved = false;
        for slot in 0..bag.slots {
            if bag.slot_is_known(self.old, slot)? && bag.slot_is_known(self.new, slot)? {
                for (at, len) in bag.slot_bytes(slot) {
                    moved |= self.old.get(at, len)? != self.new.get(at, len)?;
                    self.see(at..at + len);
                }
            }
        }
        let count = |save| -> Result<Vec<u32>, String> {
            let mut n = vec![0; bag.names.len()];
            for (i, count) in bag.list(save)? {
                n[i] += count as u32;
            }
            Ok(n)
        };
        let (a, b) = (count(self.old)?, count(self.new)?);
        for i in (0..a.len()).filter(|&i| a[i] != b[i]) {
            moved = false;
            self.add(title, Sign::of(a[i], b[i]), format!("{}: {} to {}", bag.names[i], a[i], b[i]), Some(what(i)));
        }
        if moved {
            self.add(title, Sign::Other, "The same things in another order".into(), None);
        }
        Ok(())
    }

    fn switches(
        &mut self,
        title: &'static str,
        offset: usize,
        names: &[&str],
        what: fn(usize) -> What,
    ) -> Result<(), String> {
        for (i, name) in names.iter().enumerate() {
            if let Some(on) = self.bit(offset, i)? {
                self.add(title, Sign::of(!on, on), name.to_string(), Some(what(i)));
            }
        }
        Ok(())
    }

    fn inventory(&mut self) -> Result<(), String> {
        self.bag(&ITEMS, "Items", What::Item)?;
        self.bag(&ACCESSORIES, "Accessories", What::Accessory)?;
        self.see(span!(dresspheres));
        for (i, name) in names::DRESSPHERES.iter().enumerate() {
            let (a, b) = (inventory::dressphere(self.old, i)?, inventory::dressphere(self.new, i)?);
            if a != b {
                self.add(
                    "Dresspheres",
                    Sign::of(a, b),
                    format!("{name}: {a} to {b}"),
                    (i > 0).then_some(What::Dressphere(i)),
                );
            }
        }
        self.switches("Garment Grids", span!(garment_grids).start, &names::GARMENT_GRIDS, What::GarmentGrid)?;
        self.switches("Key items", span!(key_items).start, &names::KEY_ITEMS, What::KeyItem)?;
        // The primers' other two records without a name of their own.
        if inventory::primers_agree(self.old) && inventory::primers_agree(self.new) {
            self.see(span!(primers));
            self.see(span!(primer_count));
        }
        if inventory::wrong_passes(self.old).is_empty() && inventory::wrong_passes(self.new).is_empty() {
            self.seen[span!(hover_passes).start] |= inventory::HOVER_PASS_BITS;
        }
        Ok(())
    }

    fn story(&mut self) -> Result<(), String> {
        let (a, b) = (story::percent(self.old)?, story::percent(self.new)?);
        if (self.old.shown_completion, self.new.shown_completion) == (a, b) {
            self.see(span!(shown_completion));
        }
        if a != b {
            self.add("General", Sign::of(a, b), format!("Story completion: {a}% to {b}%"), None);
        }
        for s in story::SCENES {
            // The bit is set until the scene has been seen.
            if let Some(unseen) = self.bit(story::FLAGS + s.offset, s.bit as usize)? {
                self.add(
                    "Scenes seen",
                    Sign::of(unseen, !unseen),
                    format!("{} {}: {}", s.chapter, s.place, s.text),
                    None,
                );
            }
        }
        for e in story::EVENTS {
            if let Some(on) = self.bit(e.offset, e.bit as usize)? {
                self.add("Events (untested)", Sign::of(!on, on), format!("{}: {}", e.place, e.text), None);
            }
        }
        for c in story::chests::CHESTS {
            if let Some(opened) = self.bit(c.offset, c.bit)? {
                let when = if c.chapter == 0 { String::new() } else { format!("{} ", c.chapter) };
                let text = format!("{when}{}, chest {}", c.place, c.number);
                self.add("Chests opened", Sign::of(!opened, opened), text, None);
            }
        }
        Ok(())
    }

    /// The dresspheres on each garment grid, and the ability points.
    fn grids_and_abilities(&mut self) -> Result<(), String> {
        self.see(span!(grid_spheres));
        for (i, name) in names::GARMENT_GRIDS.iter().enumerate() {
            if self.old.grid_spheres[i] != self.new.grid_spheres[i] {
                let on = |save| -> Vec<_> {
                    garment_grids::spheres(save, i).map(|s| *names::DRESSPHERES.get(s).unwrap_or(&"?")).collect()
                };
                let on = on(self.new);
                let text = format!("{name}: {}", if on.is_empty() { "nothing".into() } else { on.join(", ") });
                self.add("On the garment grids", Sign::Other, text, Some(What::OnGrid(i)));
            }
        }
        for who in 0..abilities::LEARNERS {
            for a in abilities::ABILITIES {
                let Some((at, len)) = abilities::points_at(who, a.id) else { continue };
                self.see(at..at + len);
                let (x, y) = (abilities::points(self.old, who, a.id), abilities::points(self.new, who, a.id));
                if x != y {
                    let text = match (x >= a.cost, y >= a.cost) {
                        (false, true) => "learned".into(),
                        (true, false) => "forgotten".into(),
                        _ => format!("{x} to {y} points"),
                    };
                    let text = format!("{}, {}: {text}", abilities::character_name(who), a.name);
                    self.add("Abilities", Sign::of(x, y), text, Some(What::Ability(who, a.id)));
                }
            }
        }
        for who in 0..self.old.party.len() {
            let follows = |save: &Save| save.party[who].previous_dressphere == save.party[who].dressphere;
            if follows(self.old) && follows(self.new) {
                let at = span!(party).start + who * size_of::<Character>() + offset_of!(Character, previous_dressphere);
                self.see(at..at + 2);
            }
        }
        // The parts of special dresspheres, as long as they follow their girl.
        for c in 3..abilities::LEARNERS {
            let follows = |save: &Save| {
                let g = &save.guests[c - 3];
                stats::part_agrees(save, c) && (g.hp, g.mp) == (g.max_hp, g.max_mp)
            };
            if follows(self.old) && follows(self.new) {
                let start = span!(guests).start + (c - 3) * size_of::<Character>();
                self.see(start + offset_of!(Character, hp)..start + offset_of!(Character, party_flags));
                self.see(start + offset_of!(Character, strength)..start + offset_of!(Character, dressphere));
            }
        }
        Ok(())
    }

    /// The monsters, fiend tales and people that the computer on the airship knows.
    fn computer(&mut self) -> Result<(), String> {
        for (i, m) in bestiary::MONSTERS.iter().enumerate() {
            let rank = |save| -> Result<usize, String> {
                Ok(Known::ALL
                    .iter()
                    .map(|&k| m.known(save, k))
                    .collect::<Result<Vec<_>, _>>()?
                    .iter()
                    .filter(|&&k| k)
                    .count())
            };
            let (a, b) = (rank(self.old)?, rank(self.new)?);
            for k in Known::ALL {
                self.bit(k.offset(), m.id)?;
            }
            if a != b {
                let text = format!("{}: {} to {}", m.name, RANKS[a], RANKS[b]);
                self.add("Monsters", Sign::of(a, b), text, Some(What::Monster(i)));
            }
        }
        for (i, t) in tales::TALES.iter().enumerate() {
            if let Some(on) = self.bit(span!(tales_complete).start, t.bit)? {
                self.add("Fiend tales", Sign::of(!on, on), t.name.into(), Some(What::Tale(i)));
            }
        }
        self.switches("Profiles", span!(people_met).start, &bestiary::PEOPLE, What::Person)
    }

    fn blitzball(&mut self) {
        blitzball::explained(self.old, self.new).into_iter().for_each(|bytes| self.see(bytes));
        blitzball::shot_bytes().for_each(|at| self.seen[at] |= 3);
        for (way, text) in blitzball::lines(self.old, self.new) {
            self.add("Blitzball", Sign::from(way), text, Some(What::Blitzball));
        }
    }

    fn creatures(&mut self) {
        creatures::explained(self.old, self.new).into_iter().for_each(|bytes| self.see(bytes));
        for (way, text, slot) in creatures::lines(self.old, self.new) {
            self.add("Creatures", Sign::from(way), text, slot.map(What::Creature));
        }
    }

    fn settings(&mut self) {
        let at = span!(config).start;
        for (i, bits) in settings::known_bits().to_le_bytes().into_iter().enumerate() {
            self.seen[at + i] |= bits;
        }
        for (i, s) in settings::SETTINGS.iter().enumerate() {
            let (a, b) = (s.text(self.old), s.text(self.new));
            if a != b {
                self.add("Settings", Sign::Other, format!("{}: {a} to {b}", s.name), Some(What::Setting(i)));
            }
        }
    }

    fn unmapped(&self) -> Result<Vec<RawChange>, String> {
        let number = |save: &Save, at, len| -> Result<u64, String> {
            Ok(save.get(at, len)?.iter().rev().fold(0, |n, &b| n << 8 | b as u64))
        };
        let mut out: Vec<RawChange> = Vec::new();
        // Most of two saves is the same, so look closer only where a row of bytes differs.
        const ROW: usize = 64;
        let rows = self.old.bytes().chunks(ROW).zip(self.new.bytes().chunks(ROW)).enumerate();
        let differ = rows.filter(|(_, (a, b))| a != b).map(|(n, _)| n * ROW);
        for i in differ.flat_map(|start| start..(start + ROW).min(SAVE_LEN)) {
            let bits = (self.old.bytes()[i] ^ self.new.bytes()[i]) & !self.seen[i];
            if bits == 0 {
                continue;
            }
            let p = layout::place(i);
            let bits = (bits as u64) << (8 * (i - p.offset));
            match out.last_mut() {
                Some(last) if last.offset == p.offset => last.bits |= bits,
                _ => out.push(RawChange {
                    offset: p.offset,
                    size: p.size,
                    old: number(self.old, p.offset, p.size)?,
                    new: number(self.new, p.offset, p.size)?,
                    bits,
                    name: p.name,
                }),
            }
        }
        Ok(out)
    }
}

/// The bits that some part of the editor explains. Copies of a value count if they agree with it.
pub(crate) fn covered(save: &Save) -> Result<Vec<u8>, String> {
    Ok(diff(save, save)?.seen)
}

/// Everything that differs, however much it is. Only the checksum is left out, and copies of a value that agree with it.
pub fn compare(old: &Save, new: &Save) -> Result<Comparison, String> {
    let d = diff(old, new)?;
    Ok(Comparison { unmapped: d.unmapped()?, known: d.known })
}

fn diff<'a>(old: &'a Save, new: &'a Save) -> Result<Diff<'a>, String> {
    let mut d = Diff { old, new, seen: vec![0; SAVE_LEN], known: Vec::new() };
    for slot in crc::SLOTS {
        d.see(slot..slot + 2);
    }
    d.fields()?;
    d.inventory()?;
    d.grids_and_abilities()?;
    d.story()?;
    d.computer()?;
    d.blitzball();
    d.creatures();
    d.settings();
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};

    fn lines(c: &Comparison) -> Vec<String> {
        c.known
            .iter()
            .flat_map(|g| g.lines.iter().map(move |l| format!("{} {} {}", g.title, l.sign.mark(), l.text)))
            .collect()
    }

    #[test]
    fn known_changes_are_named() {
        let old = switch();
        let mut new = old.clone();
        assert!(compare(&old, &new).unwrap().is_empty());
        fields::find("gil").unwrap().write(&mut new, Value::Int(900)).unwrap();
        fields::find("yuna_level").unwrap().write(&mut new, Value::Int(3)).unwrap();
        ITEMS.set(&mut new, 0, 20).unwrap();
        inventory::set_garment_grid(&mut new, 1, true).unwrap();
        inventory::set_key_item(&mut new, 10, true).unwrap();
        story::SCENES[20].set_seen(&mut new, true).unwrap();
        story::EVENTS[0].set_happened(&mut new, true).unwrap();
        new.update_crc();
        let c = compare(&old, &new).unwrap();
        assert_eq!(c.unmapped, [], "the copies and the checksum follow");
        let scene = &story::SCENES[20];
        assert_eq!(
            lines(&c),
            [
                "General − Gil: 1140 to 900",
                "General + Story completion: 1% to 2%",
                "Yuna + Yuna Level: 2 to 3",
                "Items + Potion: 14 to 20",
                "Garment Grids + Vanguard",
                "Key items + Al Bhed Primer I",
                &format!("Scenes seen + {} {}: {}", scene.chapter, scene.place, scene.text),
                "Events (untested) + Airship: Slept in airship cabin Chapter 1",
            ]
        );
        let back = compare(&new, &old).unwrap();
        assert_eq!(lines(&back)[0], "General + Gil: 900 to 1140");
        assert!(lines(&back)[6].starts_with("Scenes seen − "));
    }

    #[test]
    fn a_new_level_is_one_girls_change() {
        let old = crate::new_save::create().unwrap();
        let mut new = old.clone();
        stats::set_level(&mut new, 0, 40).unwrap();
        let c = compare(&old, &new).unwrap();
        assert_eq!((c.known.len(), c.unmapped.len()), (1, 0), "{}", c.text());
        What::Girl(0).copy(&old, &mut new).unwrap();
        assert!(compare(&old, &new).unwrap().is_empty());
    }

    #[test]
    fn unmapped_values_have_an_address_and_a_name_if_there_is_one() {
        let old = switch();
        let mut new = old.clone();
        new.set(0x1C, &[0x28]).unwrap();
        // Two bytes of one value make one line.
        new.ability_points[0].commands[0x24F].set(0x0102);
        let c = compare(&old, &new).unwrap();
        assert!(c.known.is_empty() && c.unmapped.len() == 2);
        assert_eq!((c.unmapped[0].address().as_str(), c.unmapped[0].name.as_str()), ("0x0001C", ""));
        assert_eq!((c.unmapped[1].new, c.unmapped[1].size), (0x0102, 2));
        let text = c.text();
        assert!(text.starts_with("Unmapped values:\n0x0001C: 0 (0x00) to 40 (0x28); bit 3 on, bit 5 on; unknown\n"));
        assert!(text.contains("Ability points: Yuna, ability 0x324F"), "{text}");
    }

    /// Whatever byte differs, the list isn't empty. The checksum is the one exception.
    #[test]
    fn no_changed_byte_is_missed() {
        // One thread for each part of the save, because this makes thousands of comparisons.
        let check = |old: &Save, part: usize| {
            let mapped = |i: usize| (0x7800..0x8370).contains(&i) || i < 0x1200;
            for i in (part..SAVE_LEN).step_by(4).filter(|&i| mapped(i) || i % 61 == 0) {
                let mut new = old.clone();
                new.set(i, &[old.u8(i).unwrap() ^ (1 << (i % 8))]).unwrap();
                let checksum = crc::SLOTS.iter().any(|&s| i == s || i == s + 1);
                assert_eq!(compare(old, &new).unwrap().is_empty(), checksum, "{i:#x}");
            }
        };
        let saves = [pc(), switch()];
        std::thread::scope(|s| {
            for (n, old) in saves.iter().enumerate() {
                for part in 0..4 {
                    let check = &check;
                    s.spawn(move || check(old, (part + n) % 4));
                }
            }
        });
    }

    #[test]
    fn a_copy_that_disagrees_is_listed() {
        let old = switch();
        let mut new = old.clone();
        new.set_uint(0x7818, 4, 5).unwrap();
        let c = compare(&old, &new).unwrap();
        assert_eq!(lines(&c), ["General − Gil: 1140 to 5"]);
        assert!(c.unmapped.is_empty() || c.unmapped[0].name == "Load screen: gil");
        new.set_uint(0x14, 4, 6).unwrap();
        assert_eq!(compare(&old, &new).unwrap().unmapped[0].name, "Load screen: gil");
    }

    #[test]
    fn a_moved_item_is_no_new_item() {
        let old = switch();
        let mut new = old.clone();
        for (at, len) in [(0x7980, 2), (0x7B80, 1)] {
            let (a, b) = (old.get(at, len).unwrap(), old.get(at + len, len).unwrap());
            new.set(at, b).unwrap();
            new.set(at + len, a).unwrap();
        }
        assert_eq!(lines(&compare(&old, &new).unwrap()), ["Items ~ The same things in another order"]);
    }

    #[test]
    fn a_comm_sphere_has_its_own_place() {
        for (at, bit, place) in [(0xCA2, 0, "Thunder Plains"), (0xCA2, 4, "Calm Lands"), (0xCA1, 1, "Kilika")] {
            let old = switch();
            let mut new = old.clone();
            new.set_bit(at, bit, true).unwrap();
            let c = compare(&old, &new).unwrap();
            assert_eq!((lines(&c).len(), c.unmapped.len()), (1, 0));
            assert!(lines(&c)[0].contains(place));
        }
    }

    #[test]
    fn a_worn_dressphere_has_a_name() {
        let old = switch();
        let mut new = old.clone();
        let worn = fields::find("rikku_dressphere").unwrap();
        worn.write(&mut new, crate::fields::Value::Int(0x501E)).unwrap();
        assert!(lines(&compare(&old, &new).unwrap())[0].ends_with("Thief to Festivalist (Rikku)"));
    }
}
