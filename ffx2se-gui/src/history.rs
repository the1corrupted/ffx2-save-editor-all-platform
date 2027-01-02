//! Undo and redo: for each step, the bytes that it changed.

use crate::App;
use eframe::egui;
use ffx2se_core::changes;
use ffx2se_core::save::{Save, SAVE_LEN};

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

/// Those of the steps before `at` lead back, one after the other, and those from it on lead forward again.
#[derive(Default)]
pub struct History {
    steps: Vec<Patch>,
    at: usize,
    /// The save as last recorded.
    now: Option<Save>,
}

impl History {
    pub fn new(save: &Save) -> History {
        History { now: Some(save.clone()), ..Default::default() }
    }

    pub fn record(&mut self, save: &Save) {
        let Some(now) = self.now.as_mut().filter(|now| *now != save) else { return };
        self.steps.truncate(self.at);
        self.steps.push(Patch::between(save, now));
        self.at = self.steps.len();
        *now = save.clone();
    }

    /// Saving renewed the checksum, which is no step.
    pub fn replace(&mut self, save: &Save) {
        self.now = Some(save.clone());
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
        let then = self.steps.get(self.step(undo)?)?.applied(now)?;
        let changes = if undo { changes::between(&then, now) } else { changes::between(now, &then) };
        Some(match changes.as_slice() {
            [] => "edit".into(),
            [one] => one.clone(),
            [one, rest @ ..] => format!("{one}, and {} more", rest.len()),
        })
    }

    fn go(&mut self, undo: bool) -> Option<Save> {
        let step = self.step(undo)?;
        let now = self.now.as_mut()?;
        self.steps.get_mut(step)?.swap(now).ok()?;
        self.at = if undo { step } else { step + 1 };
        Some(now.clone())
    }

    pub fn can(&self, undo: bool) -> bool {
        self.step(undo).is_some()
    }
}

impl App {
    /// Make a step of what was edited. A drag is one step, so this waits for its end.
    pub fn record(&mut self, ctx: &egui::Context) {
        if let Some(s) = self.session.as_ref().filter(|_| !self.busy && !ctx.input(|i| i.pointer.any_down())) {
            self.history.record(&s.file.save);
        }
    }

    pub fn undo(&mut self) {
        self.go(true);
    }

    pub fn redo(&mut self) {
        self.go(false);
    }

    fn go(&mut self, undo: bool) {
        let Some(s) = self.session.as_mut() else { return };
        self.history.record(&s.file.save);
        let name = self.history.next(undo);
        if let (Some(save), Some(name)) = (self.history.go(undo), name) {
            s.file.save = save;
            self.status = format!("{}: {name}", if undo { "Undone" } else { "Redone" });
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
            history.record(&s);
            history.record(&s);
            states.push(s);
        }
        let kept: usize = history.steps.iter().flat_map(|p| p.0.iter()).map(|(_, b)| b.len()).sum();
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
        history.record(&states[0]);
        assert!(!history.can(false));
        assert!(history.go(true).unwrap() == states[598]);
    }
}
