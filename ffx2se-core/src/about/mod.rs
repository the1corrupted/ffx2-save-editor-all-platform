//! What things do and how stats come about, in words: what the (?) signs of the app show.

mod data;

use crate::creatures::STAT_NAMES;
use crate::garment_grids::EFFECTS;
use crate::stats::{self, Gear, Growth};

/// What the game's texts about some accessories leave out. They tell a story instead. From the auto-abilities in the same tables,
/// and for the poison and haste of the first two from guides.
const LEFT_OUT: [(usize, &str); 8] = [
    (48, "Always berserk and poisoned."),
    (49, "Always poisoned and hasted. Black Magic can be used very quickly."),
    (117, "Restores HP and MP while walking."),
    (118, "Guards against Death too, but always slowed."),
    (119, "Doubles the AP, EXP, gil and items earned."),
    (120, "Cuts the time required for Black Magic by 40%, but there is no AP or EXP."),
    (121, "Generates constant Shell and Protect effects."),
    (123, "Always inflicts 9999 damage when HP is low."),
];

/// What an accessory does, by its index in `names::ACCESSORIES`.
pub fn accessory(index: usize) -> Option<String> {
    let text = *data::ACCESSORIES.get(index)?;
    let mut lines = vec![text.to_string()];
    lines.extend(LEFT_OUT.iter().filter(|l| l.0 == index).map(|l| l.1.to_string()));
    if !text.starts_with("Raises ") {
        let adds = stats::accessory_adds(index)?;
        let adds = (0..adds.len()).filter(|&i| adds[i] != 0).map(|i| {
            let unit = if i < 2 { "%" } else { "" };
            format!("{} {}{unit}", STAT_NAMES[i], signed(adds[i].into()))
        });
        lines.extend(Some(adds.collect::<Vec<_>>().join(", ")).filter(|t| !t.is_empty()));
    }
    Some(lines.join("\n"))
}

/// What an item does, by its index in `names::ITEMS`.
pub fn item(index: usize) -> Option<String> {
    data::ITEMS.get(index).map(|t| t.to_string())
}

/// What a key item is for, by its index in `names::KEY_ITEMS`.
pub fn key_item(index: usize) -> Option<&'static str> {
    data::KEY_ITEMS.get(index).copied()
}

/// What an ability of the girls or of a creature does. The game says nothing about two that only creatures have.
pub fn ability(id: u16) -> Option<&'static str> {
    data::ABILITIES.binary_search_by_key(&id, |a| a.0).ok().map(|i| data::ABILITIES[i].1)
}

/// What a garment grid gives, with the gates for it.
pub fn garment_grid(index: usize) -> Option<String> {
    let lines: Vec<_> = EFFECTS.get(index)?.iter().map(|(gate, effect)| format!("{}: {effect}", gates(gate))).collect();
    Some(if lines.is_empty() { "Nothing beyond the dresspheres on it.".into() } else { lines.join("\n") })
}

/// The gates in `garment_grids::EFFECTS`, as the start of a line.
pub fn gates(gate: &str) -> String {
    let name = match gate {
        "" => "always".into(),
        "all" => "all gates".into(),
        g if g.contains(" and ") => format!("{g} gates"),
        g => format!("{g} gate"),
    };
    name[..1].to_uppercase() + &name[1..]
}

/// 951459326 as 951,459,326.
pub fn grouped(n: impl Into<u64>) -> String {
    let digits = n.into().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// With a plus or minus in front.
fn signed(n: i64) -> String {
    format!("{}{}", if n < 0 { "−" } else { "+" }, grouped(n.unsigned_abs()))
}

/// What one stat of a girl or a creature is made of.
pub(crate) struct Recipe<'a> {
    pub growth: &'a Growth,
    /// What gives the growth: a dressphere, or the kind of a creature.
    pub kind: &'a str,
    pub level: i64,
    /// Added for good.
    pub bonus: i64,
    /// A creature's dressphere.
    pub dressphere: Option<Gear>,
    pub worn: Vec<Gear>,
    pub limit: i64,
}

impl Recipe<'_> {
    /// How one stat comes about, a line for each step, and the total.
    pub fn explain(&self, stat: usize) -> (String, i64) {
        let mut sum = self.growth.at(self.level)[stat];
        let formula = self.growth.formula(self.level, stat);
        let mut lines =
            vec![format!("Level {} as {}: {formula} = {}", self.level, self.kind, grouped(sum.unsigned_abs()))];
        if self.bonus != 0 {
            sum += self.bonus;
            lines.push(format!("Added for good: {}", signed(self.bonus)));
        }
        let adds = |gear: &[&Gear], sum: &mut i64, lines: &mut Vec<String>| {
            let gear: Vec<_> = gear.iter().filter(|g| g.adds[stat] != 0).collect();
            if stat > 1 {
                lines.extend(gear.iter().map(|g| format!("{}: {}", g.name, signed(g.adds[stat].into()))));
                *sum += gear.iter().map(|g| i64::from(g.adds[stat])).sum::<i64>();
                return;
            }
            // Percent of everything worn is added up first.
            let percent: i64 = gear.iter().map(|g| i64::from(g.adds[stat])).sum();
            let names: Vec<_> = match gear.as_slice() {
                [] => return,
                [one] => vec![one.name.to_string()],
                all => all.iter().map(|g| format!("{} {}%", g.name, signed(g.adds[stat].into()))).collect(),
            };
            let more = *sum * percent / 100;
            let of = grouped(sum.unsigned_abs());
            lines.push(format!("{}: {percent}% of {of} = {}", names.join(", "), signed(more)).replace(": -", ": −"));
            *sum += more;
        };
        adds(&self.dressphere.iter().collect::<Vec<_>>(), &mut sum, &mut lines);
        adds(&self.worn.iter().collect::<Vec<_>>(), &mut sum, &mut lines);
        let total = sum.clamp(1, self.limit);
        if total < sum {
            lines.push(format!(
                "Total: {}, over the limit of {}",
                grouped(sum.unsigned_abs()),
                grouped(total.unsigned_abs())
            ));
        } else if total > sum {
            lines.push("Total: 1, the least that a stat can be".into());
        } else if lines.len() > 1 {
            lines.push(format!("Total: {}", grouped(total.unsigned_abs())));
        }
        (lines.join("\n"), total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::{ACCESSORIES, ITEMS, KEY_ITEMS};
    use crate::{abilities, creatures};

    #[test]
    fn everything_that_can_be_picked_has_a_description() {
        assert_eq!((data::ACCESSORIES.len(), data::ITEMS.len()), (ACCESSORIES.len(), ITEMS.len()));
        assert_eq!(data::KEY_ITEMS.len(), KEY_ITEMS.len());
        let lessons = abilities::LESSONS.iter().flat_map(|l| l.iter().map(|l| l.ability));
        assert_eq!(lessons.filter(|&id| ability(id).is_none()).count(), 0);
        let silent: Vec<_> = creatures::all_abilities().into_iter().filter(|&id| ability(id).is_none()).collect();
        assert_eq!(
            silent.iter().map(|&id| creatures::ability_name(id)).collect::<Vec<_>>(),
            ["Electrocute", "Thundara"]
        );
        assert!(data::ABILITIES.windows(2).all(|w| w[0].0 < w[1].0));
        let all = data::ACCESSORIES.iter().chain(&data::ITEMS).chain(&data::KEY_ITEMS);
        for text in all.chain(data::ABILITIES.iter().map(|a| &a.1)) {
            assert!(text.len() > 4 && !text.contains(['{', '\n', '*', '`']) && *text != "UNUSED", "{text}");
        }
    }

    #[test]
    fn accessories_say_what_they_add() {
        assert_eq!(accessory(0).unwrap(), "Raises max HP by 20%.");
        let text = accessory(48).unwrap();
        assert!(
            text.contains("berserk")
                && text.ends_with("Maximum HP −40%, Maximum MP −40%, Strength +60, Magic −50, Magic Defense −50")
        );
        assert!(accessory(110).unwrap().ends_with("Agility +10"));
        assert_eq!(accessory(ACCESSORIES.len()), None);
        // Where the game already names the stats, its numbers are those that the editor uses.
        for (i, text) in data::ACCESSORIES.iter().enumerate().filter(|(_, t)| t.starts_with("Raises ")) {
            let adds = stats::accessory_adds(i).unwrap();
            let most = adds.iter().max().unwrap();
            assert!(text.contains("frequency") || text.contains(&format!(" by {most}")), "{text}");
        }
    }

    #[test]
    fn garment_grids_say_which_gates_to_pass() {
        assert_eq!(garment_grid(0).unwrap(), "Nothing beyond the dresspheres on it.");
        assert!(garment_grid(9).unwrap().starts_with("Always: First Strike\nGreen gate: Slowproof"));
        assert!(garment_grid(10).unwrap().contains("Yellow and blue gates: Hastega\nAll gates: Auto-Haste"));
    }

    #[test]
    fn digits_are_grouped() {
        assert_eq!([0u32, 999, 1000, 951_459_326].map(grouped), ["0", "999", "1,000", "951,459,326"]);
    }
}
