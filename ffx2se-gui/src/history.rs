//! Undo and redo: for each step, the bytes that it changed.

use crate::pop_out::Window;
use crate::App;
use eframe::egui;
use ffx2se_core::changes;
use ffx2se_core::layout;
use ffx2se_core::save::{Save, SAVE_LEN};
use std::cell::RefCell;

/// Unchanged bytes up to this many between two changed ones are kept along with them. A run of its own takes more.
const GAP: usize = 16;

/// The bytes that differ between two states. `swap` turns one state into the other and leaves the way back in here, so the
/// same patch serves to undo and to redo.
struct Patch(Box<[(usize, Box<[u8]>)]>);

impl Patch {
    /// What turns `from` into `to`.
    fn between(from: &Save, to: &Save) -> Patch {
        let (from, to) = (from.bytes(), to.bytes());
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for i in (0..SAVE_LEN).filter(|&i| from[i] != to[i]) {
            match runs.last_mut() {
                Some((_, end)) if i <= *end + GAP => *end = i + 1,
                _ => runs.push((i, i + 1)),
            }
        }
        Patch(runs.into_iter().map(|(start, end)| (start, to[start..end].into())).collect())
    }

    fn swap(&mut self, save: &mut Save) -> Result<(), String> {
        for (start, bytes) in &mut self.0 {
            let old = save.get(*start, bytes.len())?.into();
            save.set(*start, bytes)?;
            *bytes = old;
        }
        Ok(())
    }

    fn applied(&self, save: &Save) -> Option<Save> {
        let mut new = save.clone();
        self.0.iter().try_for_each(|(start, bytes)| new.set(*start, bytes)).ok()?;
        Some(new)
    }
}

/// The steps of one edit: the way back, or forward again, and the window where it was made.
struct Step {
    patch: Patch,
    window: Window,
}

/// What Discard would do in a window.
#[derive(Default)]
pub struct Discard {
    /// The save without the window's changes. None if there is nothing to take back.
    save: Option<Save>,
    /// How many of its steps stay, because something they set was changed elsewhere since.
    left: usize,
}

/// Those of the steps before `at` lead back, one after the other, and those from it on lead forward again.
#[derive(Default)]
pub struct History {
    steps: Vec<Step>,
    at: usize,
    /// How many steps led to the save as it is in the file.
    saved: usize,
    /// The save as last recorded.
    now: Option<Save>,
    /// What Discard would do in each window that asked: whether it has something to take back, and how many steps stay. The
    /// windows ask in every frame, and working it out goes through all unsaved steps. Empty again after each change.
    discards: RefCell<Vec<(Window, bool, usize)>>,
}

impl History {
    pub fn new(save: &Save) -> History {
        History { now: Some(save.clone()), ..Default::default() }
    }

    pub fn record(&mut self, save: &Save, window: Window) {
        let Some(now) = self.now.as_mut().filter(|now| *now != save) else { return };
        self.discards.get_mut().clear();
        self.steps.truncate(self.at);
        self.saved = self.saved.min(self.at);
        self.steps.push(Step { patch: Patch::between(save, now), window });
        self.at = self.steps.len();
        *now = save.clone();
    }

    /// The save is in the file like this. Saving renewed the checksum, which is no step.
    pub fn saved(&mut self, save: &Save) {
        self.discards.get_mut().clear();
        self.now = Some(save.clone());
        self.saved = self.at;
    }

    /// The step that undo or redo would take.
    fn step(&self, undo: bool) -> Option<usize> {
        if undo {
            self.at.checked_sub(1)
        } else {
            Some(self.at).filter(|&at| at < self.steps.len())
        }
    }

    /// What the next undo or redo would take back or do again.
    pub fn next(&self, undo: bool) -> Option<String> {
        let now = self.now.as_ref()?;
        let then = self.steps.get(self.step(undo)?)?.patch.applied(now)?;
        let changes = if undo { changes::between(&then, now) } else { changes::between(now, &then) };
        Some(match changes.as_slice() {
            [] => "edit".into(),
            [one] => one.clone(),
            [one, rest @ ..] => format!("{one}, and {} more", rest.len()),
        })
    }

    fn go(&mut self, undo: bool) -> Option<Save> {
        let step = self.step(undo)?;
        self.discards.get_mut().clear();
        let now = self.now.as_mut()?;
        self.steps.get_mut(step)?.patch.swap(now).ok()?;
        self.at = if undo { step } else { step + 1 };
        Some(now.clone())
    }

    pub fn can(&self, undo: bool) -> bool {
        self.step(undo).is_some()
    }

    /// Whether the latest unsaved change was made in this window.
    fn is_latest(&self, window: Window) -> bool {
        self.at > self.saved && self.steps.get(self.at - 1).is_some_and(|s| s.window == window)
    }

    /// Whether `without` has something to take back, and how many steps stay.
    fn can_take_out(&self, window: Window) -> (bool, usize) {
        let known = self.discards.borrow().iter().find(|d| d.0 == window).map(|d| (d.1, d.2));
        known.unwrap_or_else(|| {
            let d = self.without(window);
            self.discards.borrow_mut().push((window, d.save.is_some(), d.left));
            (d.save.is_some(), d.left)
        })
    }

    /// Take the unsaved steps of one window out of the save, the latest first. A step is taken back whole or not at all: all that
    /// one edit changed belongs together. It stays if any of that was changed since by a step that stays.
    pub fn without(&self, window: Window) -> Discard {
        let Some(now) = self.now.as_ref() else { return Discard::default() };
        let unsaved = self.steps.get(self.saved..self.at).unwrap_or_default();
        if !unsaved.iter().any(|s| s.window == window) {
            return Discard::default();
        }
        // The save as it was after the step in question, and as it is with what was taken back.
        let (mut then, mut out) = (now.bytes().to_vec(), now.bytes().to_vec());
        let mut stays = vec![0u8; SAVE_LEN];
        let mut left = 0;
        for step in unsaved.iter().rev() {
            let bytes = step.patch.0.iter().flat_map(|(start, old)| (*start..).zip(old.iter().copied()));
            let changed: Vec<(usize, u8)> = bytes.filter(|&(at, old)| then[at] != old).collect();
            let mut mask: Vec<(usize, u8)> = Vec::new();
            for &(at, old) in &changed {
                match layout::number_at(at) {
                    Some(number) => mask.extend(number.map(|i| (i, 0xFF))),
                    None => mask.push((at, then[at] ^ old)),
                }
            }
            for &(at, old) in &changed {
                then[at] = old;
            }
            if step.window == window && mask.iter().all(|&(at, bits)| stays[at] & bits == 0) {
                for &(at, bits) in &mask {
                    out[at] = (out[at] & !bits) | (then[at] & bits);
                }
            } else {
                left += usize::from(step.window == window);
                mask.iter().for_each(|&(at, bits)| stays[at] |= bits);
            }
        }
        Discard { save: Save::from_bytes(&out).ok().filter(|save| save != now), left }
    }
}

impl App {
    /// Make a step of what was edited. A drag is one step, so this waits for its end.
    pub fn record(&mut self, ctx: &egui::Context) {
        if !self.busy && !ctx.input(|i| i.pointer.any_down()) {
            self.record_now();
        }
    }

    pub fn record_now(&mut self) {
        if let Some(s) = self.session.as_ref() {
            self.history.record(&s.file.save, self.edited_in);
        }
        self.edited_in = Window::Main;
    }

    pub fn undo(&mut self) {
        self.go(true);
    }

    pub fn redo(&mut self) {
        self.go(false);
    }

    fn go(&mut self, undo: bool) {
        self.record_now();
        let Some(s) = self.session.as_mut() else { return };
        let name = self.history.next(undo);
        if let (Some(save), Some(name)) = (self.history.go(undo), name) {
            s.file.save = save;
            self.status = format!("{}: {name}", if undo { "Undone" } else { "Redone" });
        }
    }

    /// Whether Discard has something to do in this window, and if not, why.
    pub fn can_discard(&self, window: Window) -> Result<(), &'static str> {
        if window == Window::Chapters {
            return match self.history.is_latest(window) {
                true => Ok(()),
                false => Err("Nothing to discard, or something else was changed since. Undo goes back step by step."),
            };
        }
        match self.history.can_take_out(window) {
            (true, _) => Ok(()),
            (_, 0) => Err("Nothing changed here since the last save"),
            _ => Err("What was changed here was changed again elsewhere since. Undo goes back step by step."),
        }
    }

    /// Take back the unsaved changes that were made in one window. That is a step to undo like any other.
    pub fn discard(&mut self, window: Window) {
        if window == Window::Chapters {
            if self.history.is_latest(window) {
                self.undo();
            }
            return;
        }
        self.record_now();
        let d = self.history.without(window);
        let (Some(save), Some(s)) = (d.save, self.session.as_mut()) else { return };
        s.file.save = save;
        self.edited_in = window;
        self.record_now();
        self.status = format!("Discarded the changes made in {}. Undo brings them back.", window.name());
        if d.left > 0 {
            let edits = if d.left == 1 { "1 edit stays".into() } else { format!("{} edits stay", d.left) };
            self.status += &format!(" {edits}, because something in it was changed elsewhere since.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_lead_back_and_forth_and_stay_small() {
        let mut states = vec![Save::from_bytes(&vec![0; SAVE_LEN]).unwrap()];
        let mut history = History::new(&states[0]);
        // More steps than could be kept as copies of the save, with changes at both ends and across each other.
        for n in 1..600usize {
            let mut s = states[n - 1].clone();
            s.set(n * 151, &(n as u32).to_le_bytes()).unwrap();
            s.set([0, 100, SAVE_LEN - 1][n % 3], &[n as u8]).unwrap();
            history.record(&s, Window::Main);
            history.record(&s, Window::Main);
            states.push(s);
        }
        let kept: usize = history.steps.iter().flat_map(|s| s.patch.0.iter()).map(|(_, b)| b.len()).sum();
        assert!(kept < 600 * 40, "{kept} bytes");
        for n in (0..599).rev() {
            assert!(history.go(true).unwrap() == states[n], "undo {n}");
        }
        assert!(!history.can(true) && history.go(true).is_none());
        for state in &states[1..] {
            assert!(history.go(false).unwrap() == *state);
        }
        assert!(!history.can(false) && history.go(false).is_none());
        // A new edit drops what could be redone.
        history.go(true);
        history.record(&states[0], Window::Main);
        assert!(!history.can(false));
        assert!(history.go(true).unwrap() == states[598]);
    }

    fn save() -> Save {
        Save::from_bytes(&vec![0; SAVE_LEN]).unwrap()
    }

    /// Change the save and record that as a step of a window.
    fn step(h: &mut History, s: &mut Save, window: Window, edits: &[(usize, &[u8])]) {
        for (at, bytes) in edits {
            s.set(*at, bytes).unwrap();
        }
        h.record(s, window);
    }

    const GIL: usize = 0x7818;
    const GRIDS: usize = 0x7844;
    const SPHERE: usize = 0x784C;

    #[test]
    fn discard_takes_back_the_changes_of_one_window_only() {
        let mut s = save();
        let mut h = History::new(&s);
        step(&mut h, &mut s, Window::Grids, &[(GRIDS, &[1])]);
        // Another bit of the same byte, and another number.
        step(&mut h, &mut s, Window::Main, &[(GRIDS, &[3]), (GIL, &[7])]);
        step(&mut h, &mut s, Window::Grids, &[(SPHERE, &[5])]);
        let d = h.without(Window::Grids);
        let new = d.save.unwrap();
        assert_eq!((new.u8(GRIDS), new.u8(SPHERE), new.u8(GIL), d.left), (Ok(2), Ok(0), Ok(7), 0));
        assert!(h.without(Window::Blitzball).save.is_none());
        // Discarding is a step, and there is nothing left to discard after it.
        h.record(&new, Window::Grids);
        assert!(h.without(Window::Grids).save.is_none());
        assert!(h.go(true).unwrap() == s);
        // What is saved isn't taken back.
        h.saved(&s);
        assert!(h.without(Window::Grids).save.is_none() && !h.is_latest(Window::Grids));
    }

    #[test]
    fn what_one_edit_changed_goes_back_together_or_not_at_all() {
        let mut s = save();
        let mut h = History::new(&s);
        step(&mut h, &mut s, Window::Grids, &[(SPHERE, &[5]), (GIL, &[1, 1])]);
        let d = h.without(Window::Grids);
        assert!(d.save.unwrap() == save());
        // The other window changes only the upper byte of gil, but it is one number.
        step(&mut h, &mut s, Window::Main, &[(GIL + 1, &[2])]);
        step(&mut h, &mut s, Window::Grids, &[(SPHERE + 1, &[6])]);
        let d = h.without(Window::Grids);
        let new = d.save.unwrap();
        assert_eq!((new.u8(SPHERE), new.u8(SPHERE + 1), new.uint(GIL, 2), d.left), (Ok(5), Ok(0), Ok(0x201), 1));
    }

    #[test]
    fn a_shared_value_goes_back_only_as_far_as_the_window_changed_it_last() {
        let mut s = save();
        let mut h = History::new(&s);
        for (window, gil) in [(Window::Grids, 1), (Window::Main, 2), (Window::Grids, 3), (Window::Grids, 4)] {
            step(&mut h, &mut s, window, &[(GIL, &[gil])]);
        }
        let d = h.without(Window::Grids);
        assert_eq!((d.save.unwrap().u8(GIL), d.left), (Ok(2), 1));
    }

    #[test]
    fn undone_past_the_saved_state_there_is_nothing_to_discard() {
        let mut s = save();
        let mut h = History::new(&s);
        step(&mut h, &mut s, Window::Grids, &[(GIL, &[1])]);
        h.saved(&s);
        s = h.go(true).unwrap();
        assert!(h.without(Window::Grids).save.is_none());
        step(&mut h, &mut s, Window::Grids, &[(SPHERE, &[1])]);
        assert!(h.without(Window::Grids).save.unwrap() == save());
    }
}
