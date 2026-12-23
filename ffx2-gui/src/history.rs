//! Undo and redo: a copy of the save for each step.

use crate::App;
use eframe::egui;
use ffx2_core::changes;
use ffx2_core::save::Save;

/// A copy takes 92 KB, so this is at most 46 MB.
const MAX_STEPS: usize = 500;

/// `states[at]` is the save as last recorded. Those before it can be undone to, those after it redone.
#[derive(Default)]
pub struct History {
    states: Vec<Save>,
    at: usize,
}

impl History {
    pub fn new(save: &Save) -> History {
        History { states: vec![save.clone()], at: 0 }
    }

    pub fn record(&mut self, save: &Save) {
        if self.states.get(self.at).is_none_or(|s| s == save) {
            return;
        }
        self.states.truncate(self.at + 1);
        self.states.push(save.clone());
        if self.states.len() > MAX_STEPS {
            self.states.remove(0);
        }
        self.at = self.states.len() - 1;
    }

    /// Saving renewed the checksum, which is no step.
    pub fn replace(&mut self, save: &Save) {
        if let Some(s) = self.states.get_mut(self.at) {
            *s = save.clone();
        }
    }

    /// What the next undo or redo would take back or do again.
    pub fn next(&self, undo: bool) -> Option<String> {
        let first = if undo { self.at.checked_sub(1)? } else { self.at };
        let changes = changes::between(self.states.get(first)?, self.states.get(first + 1)?);
        Some(match changes.as_slice() {
            [] => "edit".into(),
            [one] => one.clone(),
            [one, rest @ ..] => format!("{one}, and {} more", rest.len()),
        })
    }

    fn go(&mut self, undo: bool) -> Option<Save> {
        let to = if undo { self.at.checked_sub(1)? } else { self.at + 1 };
        let save = self.states.get(to)?.clone();
        self.at = to;
        Some(save)
    }

    pub fn can(&self, undo: bool) -> bool {
        if undo {
            self.at > 0
        } else {
            self.at + 1 < self.states.len()
        }
    }
}

impl App {
    /// Make a step of what was edited. A drag is one step, so this waits for its end.
    pub fn record(&mut self, ctx: &egui::Context) {
        if let Some(s) = self.session.as_ref().filter(|_| !ctx.input(|i| i.pointer.any_down())) {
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
