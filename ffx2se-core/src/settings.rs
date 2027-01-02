//! The settings of the game's Config menu, which all share one number in the save. The names and the order of the bits
//! come from the macros that the developers read and write it with (`battle/kernel/party.h`).

use crate::save::Save;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    pub name: &'static str,
    /// The lowest bit. There are enough bits for the last choice.
    bit: u32,
    pub choices: &'static [&'static str],
    pub note: &'static str,
}

const OFF_ON: &[&str] = &["Off", "On"];
const ON: &str = "On in a new game.";
const OFF: &str = "Off in a new game.";

pub const SETTINGS: [Setting; 7] = [
    Setting { name: "ATB Mode", bit: 11, choices: &["Active", "Wait"], note: "Active in a new game." },
    Setting { name: "Cursor Memory", bit: 1, choices: OFF_ON, note: OFF },
    Setting { name: "Subtitles", bit: 9, choices: OFF_ON, note: ON },
    Setting { name: "Help", bit: 10, choices: OFF_ON, note: ON },
    Setting { name: "Map", bit: 6, choices: OFF_ON, note: ON },
    Setting { name: "Vibration", bit: 4, choices: OFF_ON, note: OFF },
    Setting {
        name: "Dress-up Effects",
        bit: 14,
        choices: &["Normal", "Short", "None"],
        note: "Normal in a new game. Which number is short and which is none is a guess from the order of the menu.",
    },
];

impl Setting {
    /// The bits it takes up.
    fn mask(&self) -> u32 {
        let highest = self.choices.len() as u32 - 1;
        (u32::MAX >> highest.leading_zeros()) << self.bit
    }

    /// Which of the choices the save has. Two bits can also hold a number without a choice.
    pub fn get(&self, save: &Save) -> usize {
        ((save.config.get() & self.mask()) >> self.bit) as usize
    }

    pub fn set(&self, save: &mut Save, choice: usize) -> Result<(), String> {
        if choice >= self.choices.len() {
            return Err(format!("{} has no choice {choice}", self.name));
        }
        let others = save.config.get() & !self.mask();
        save.config.set(others | (choice as u32) << self.bit);
        Ok(())
    }

    /// The choice in words.
    pub fn text(&self, save: &Save) -> String {
        let n = self.get(save);
        self.choices.get(n).map_or_else(|| n.to_string(), |c| c.to_string())
    }
}

/// The bits of the number that the settings take up.
pub fn known_bits() -> u32 {
    SETTINGS.iter().fold(0, |all, s| all | s.mask())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::pc;

    #[test]
    fn a_new_game_has_the_settings_its_notes_say() {
        let save = pc();
        let now: Vec<_> = SETTINGS.iter().map(|s| s.text(&save)).collect();
        assert_eq!(now, ["Active", "Off", "On", "On", "On", "Off", "Normal"]);
        for (s, text) in SETTINGS.iter().zip(now) {
            assert!(s.note.starts_with(&text), "{}", s.name);
        }
    }

    #[test]
    fn a_setting_changes_only_its_own_bits() {
        for s in SETTINGS {
            for choice in 0..s.choices.len() {
                let mut save = pc();
                s.set(&mut save, choice).unwrap();
                assert_eq!(s.get(&save), choice, "{}", s.name);
                for other in SETTINGS.iter().filter(|o| o.name != s.name) {
                    assert_eq!(other.get(&save), other.get(&pc()), "{} by {}", other.name, s.name);
                }
                assert_eq!(save.config.get() & !known_bits(), pc().config.get() & !known_bits());
            }
            assert!(s.set(&mut pc(), s.choices.len()).is_err());
        }
        assert_eq!(known_bits().count_ones(), 8);
    }
}
