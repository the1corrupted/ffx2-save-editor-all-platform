//! What differs between two states of a save, in words. For the list of unsaved changes and the names of undo steps.

use crate::inventory::{self, Bag, ACCESSORIES, ITEMS};
use crate::save::{Save, SAVE_LEN};
use crate::{crc, fields, names, story};

/// One line for each changed value, such as "Gil: 100 to 5000". Bytes that no line explains are summed up in the last.
pub fn between(old: &Save, new: &Save) -> Vec<String> {
    let mut out = Vec::new();
    if old == new {
        return out;
    }
    // A copy of `old` that gets every change listed. What still differs in the end is unknown.
    let mut known = old.clone();
    for f in fields::all() {
        if let (Ok(a), Ok(b)) = (f.read(old), f.read(new)) {
            if a != b {
                out.push(format!("{}: {a} to {b}", f.label()));
                let _ = f.write(&mut known, b);
            }
        }
    }
    for (bag, what) in [(&ITEMS, "item"), (&ACCESSORIES, "accessory")] {
        bag_changes(bag, what, old, new, &mut out);
    }
    for (i, name) in names::DRESSPHERES.iter().enumerate() {
        if let (Ok(a), Ok(b)) = (inventory::dressphere(old, i), inventory::dressphere(new, i)) {
            if a != b {
                out.push(format!("{name} dressphere: {a} to {b}"));
            }
        }
    }
    let mut switch = |name: &str, a: Result<bool, String>, b: Result<bool, String>| {
        if a != b {
            out.push(format!("{name}: {}", if b == Ok(true) { "on" } else { "off" }));
        }
    };
    for (i, name) in names::GARMENT_GRIDS.iter().enumerate() {
        switch(name, inventory::garment_grid(old, i), inventory::garment_grid(new, i));
    }
    for (i, name) in names::KEY_ITEMS.iter().enumerate() {
        switch(name, inventory::key_item(old, i), inventory::key_item(new, i));
    }
    for e in story::EVENTS {
        switch(e.text, e.happened(old), e.happened(new));
    }
    let seen: Vec<_> = story::SCENES.iter().filter(|s| s.seen(old) != s.seen(new)).collect();
    match seen.as_slice() {
        [] => {}
        [one] => out.push(format!("Scene {}: {}", if one.seen(new) == Ok(true) { "seen" } else { "unseen" }, one.text)),
        many => out.push(format!("{} story scenes", many.len())),
    }
    let other = (0..SAVE_LEN).filter(|&i| known.bytes()[i] != new.bytes()[i] && !explained(i)).count();
    if other > 0 {
        out.push(format!("{other} other byte{}", if other == 1 { "" } else { "s" }));
    }
    out
}

fn bag_changes(bag: &Bag, what: &str, old: &Save, new: &Save, out: &mut Vec<String>) {
    let counts = |save: &Save| {
        let mut n = vec![0u32; bag.names.len()];
        for (i, count) in bag.list(save).unwrap_or_default() {
            n[i] += count as u32;
        }
        n
    };
    let (a, b) = (counts(old), counts(new));
    let changed: Vec<_> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
    if changed.len() > 6 {
        out.push(format!("{} {what} counts", changed.len()));
    } else {
        out.extend(changed.iter().map(|&i| format!("{}: {} to {}", bag.names[i], a[i], b[i])));
    }
}

/// Whether the changes of this byte are listed apart from the fields.
fn explained(i: usize) -> bool {
    crc::SLOTS.iter().any(|&s| i == s || i == s + 1)
        || inventory::RANGES.iter().any(|r| r.contains(&i))
        || story::uses(i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn edits_are_named() {
        let old = switch();
        let mut new = old.clone();
        assert!(between(&old, &new).is_empty());
        fields::find("yuna_magic_defense").unwrap().write(&mut new, fields::Value::Int(40)).unwrap();
        ITEMS.set(&mut new, 0, 20).unwrap();
        inventory::set_dressphere(&mut new, 6, 1).unwrap();
        inventory::set_garment_grid(&mut new, 1, true).unwrap();
        inventory::set_key_item(&mut new, 10, true).unwrap();
        story::SCENES[20].set_seen(&mut new, true).unwrap();
        story::EVENTS[0].set_happened(&mut new, true).unwrap();
        new.set(0x5000 + 0x1000, &[9]).unwrap();
        new.update_crc();
        let lines = between(&old, &new);
        assert_eq!(lines[0], "Yuna Magic Defense: 32 to 40");
        assert_eq!(
            lines[1..5],
            ["Potion: 14 to 20", "Dark Knight dressphere: 0 to 1", "Vanguard: on", "Al Bhed Primer I: on"]
        );
        assert!(lines[6].starts_with("Scene seen: "));
        assert_eq!((lines.len(), lines[7].as_str()), (8, "1 other byte"));
    }
}
