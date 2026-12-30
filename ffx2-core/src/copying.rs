//! Copying single things from one save into another, such as an item or a girl's abilities. `compare` says which of its
//! lines can be copied. The story can't: Chapter Skip moves a save through it with all that belongs together.

use crate::bestiary::{self, Known};
use crate::experiment::{self, Side};
use crate::fields::{self, Field, CHARACTERS};
use crate::inventory::{self, ACCESSORIES, ITEMS};
use crate::layout::span;
use crate::save::Save;
use crate::settings::SETTINGS;
use crate::{abilities, blitzball, coins, creatures, garment_grids, stats, tales};

/// The numbers of the General group that mean the same at any point of the story.
const NUMBERS: [&str; 8] = [
    "gil",
    "play_time_seconds",
    "battles",
    "atb_speed",
    "pahsana_greens",
    "mimett_greens",
    "sylkis_greens",
    "gysahl_greens",
];

/// What can be copied. Most have the index in their list in `names`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Number(&'static Field),
    /// Level, stats, equipment and record of Yuna, Rikku or Paine. Apart from each other they wouldn't fit together.
    Girl(usize),
    Item(usize),
    Accessory(usize),
    Dressphere(usize),
    GarmentGrid(usize),
    /// The dresspheres on a garment grid.
    OnGrid(usize),
    KeyItem(usize),
    /// The points that one of the learners has for an ability.
    Ability(usize, u16),
    Setting(usize),
    Monster(usize),
    Person(usize),
    /// A Sphere Break coin.
    Coin(usize),
    /// All trap pods.
    Pods,
    /// What was dug up for one side of the Experiment, and its level.
    Assemblies(Side),
    Tale(usize),
    /// All of blitzball: the players, the teams and what was won.
    Blitzball,
    /// All about the creature in one of the eight places.
    Creature(usize),
}

impl What {
    pub(crate) fn field(f: &'static Field) -> Option<What> {
        if let Some(coin) = f.name.strip_prefix("coins_").and_then(|n| n.parse().ok()) {
            return Some(What::Coin(coin));
        }
        if span!(trap_pod_count).start == f.offset || span!(trap_pods).contains(&f.offset) {
            return Some(What::Pods);
        }
        if let Some(side) = Side::of_field(f) {
            return Some(What::Assemblies(side));
        }
        let girl = CHARACTERS.iter().position(|c| f.name.starts_with(&(c.to_lowercase() + "_")));
        girl.map(What::Girl).or_else(|| NUMBERS.contains(&f.name.as_str()).then_some(What::Number(f)))
    }

    /// Make it the same in `to` as in `from`. `to` stays as it was if that fails.
    pub fn copy(self, from: &Save, to: &mut Save) -> Result<(), String> {
        let mut new = to.clone();
        self.put(from, &mut new)?;
        *to = new;
        Ok(())
    }

    fn put(self, from: &Save, to: &mut Save) -> Result<(), String> {
        match self {
            What::Number(f) => f.write(to, f.read(from)?),
            What::Girl(who) => girl(from, to, who),
            What::Item(i) => ITEMS.set(to, i, count(&ITEMS, from, i)?),
            What::Accessory(i) => ACCESSORIES.set(to, i, count(&ACCESSORIES, from, i)?),
            What::Dressphere(i) => inventory::set_dressphere(to, i, inventory::dressphere(from, i)?),
            What::GarmentGrid(i) => inventory::set_garment_grid(to, i, inventory::garment_grid(from, i)?),
            What::OnGrid(i) => {
                to.grid_spheres[i] = from.grid_spheres[i];
                (0..CHARACTERS.len()).for_each(|who| garment_grids::stand_right(to, who));
                Ok(())
            }
            What::KeyItem(i) => inventory::set_key_item(to, i, inventory::key_item(from, i)?),
            What::Ability(who, id) => abilities::set_points(to, who, id, abilities::points(from, who, id)),
            What::Setting(i) => SETTINGS[i].set(to, SETTINGS[i].get(from)),
            What::Monster(i) => {
                let m = &bestiary::MONSTERS[i];
                m.set_known(to, Known::Met, false)?;
                Known::ALL
                    .into_iter()
                    .try_for_each(|k| if m.known(from, k)? { m.set_known(to, k, true) } else { Ok(()) })
            }
            What::Coin(i) => coins::set_count(to, i, coins::count(from, i)?),
            What::Pods => {
                to.trap_pod_count = from.trap_pod_count;
                to.trap_pods = from.trap_pods;
                Ok(())
            }
            What::Assemblies(side) => {
                experiment::copy(from, to, side);
                Ok(())
            }
            What::Tale(i) => tales::TALES[i].set_complete(to, tales::TALES[i].complete(from)?),
            What::Blitzball => blitzball::copy(from, to),
            What::Creature(slot) => creatures::copy(from, to, slot),
            What::Person(i) => bestiary::set_person(to, i, bestiary::person(from, i)?),
        }
    }

    /// Whether `to` has it like `from` already, so that a copy would change nothing.
    pub fn same(self, from: &Save, to: &Save) -> bool {
        let mut new = to.clone();
        self.put(from, &mut new).is_ok() && new == *to
    }
}

fn count(bag: &inventory::Bag, save: &Save, item: usize) -> Result<u8, String> {
    Ok(bag.list(save)?.into_iter().find(|e| e.0 == item).map_or(0, |e| e.1))
}

fn girl(from: &Save, to: &mut Save, who: usize) -> Result<(), String> {
    let parts: Vec<_> = (3..abilities::LEARNERS).filter(|&c| abilities::owner(c) == who).collect();
    let agreed: Vec<_> = parts.into_iter().filter(|&c| stats::part_agrees(to, c)).collect();
    for f in fields::all().iter().filter(|f| What::field(f) == Some(What::Girl(who))) {
        f.write(to, f.read(from)?)?;
    }
    to.party[who].previous_dressphere = from.party[who].previous_dressphere;
    // The place she stands on goes by the garment grids of the save she comes to.
    garment_grids::stand_right(to, who);
    agreed.into_iter().for_each(|c| stats::settle_part(to, c));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare::compare;
    use crate::fixtures::{pc, switch};

    #[test]
    fn every_line_that_can_be_copied_is_gone_after_it() {
        let (from, mut to) = (pc(), switch());
        let lines = |to: &Save| -> Vec<_> {
            let c = compare(to, &from).unwrap();
            c.known.into_iter().flat_map(|g| g.lines).filter_map(|l| l.what.map(|w| (w, l.text))).collect()
        };
        let before = lines(&to);
        assert!(before.len() > 20);
        for (what, text) in before {
            what.copy(&from, &mut to).unwrap();
            assert!(what.same(&from, &to), "{text}");
        }
        assert_eq!(lines(&to), []);
    }

    #[test]
    fn everyone_stands_right_on_a_copied_grid() {
        let (mut from, mut to) = (pc(), pc());
        from.grid_spheres[0].swap(0, 1);
        What::OnGrid(0).copy(&from, &mut to).unwrap();
        assert!((0..3).all(|who| garment_grids::stands_right(&to, who)));
        assert!(to.grid_spheres[0] != pc().grid_spheres[0]);
    }

    #[test]
    fn a_coin_comes_with_its_number() {
        let (mut from, mut to) = (pc(), pc());
        coins::set_count(&mut from, 3, 5).unwrap();
        What::Coin(3).copy(&from, &mut to).unwrap();
        assert!(compare(&from, &to).unwrap().is_empty());
    }

    #[test]
    fn pods_assemblies_and_tales_come_whole() {
        let (mut from, mut to) = (pc(), pc());
        crate::pods::set(&mut from, &[80, 20]).unwrap();
        experiment::set_level(&mut from, Side::Defense, 3).unwrap();
        // The level is behind the assemblies until the party visits the machina.
        from.experiment_defense.set(1);
        tales::TALES[4].set_complete(&mut from, true).unwrap();
        let lines = compare(&to, &from).unwrap().known.into_iter().flat_map(|g| g.lines);
        let what: Vec<_> = lines.filter_map(|l| l.what).collect();
        assert!([What::Pods, What::Assemblies(Side::Defense), What::Tale(4)].iter().all(|w| what.contains(w)));
        what.into_iter().for_each(|w| w.copy(&from, &mut to).unwrap());
        assert!(compare(&from, &to).unwrap().is_empty());
    }

    #[test]
    fn a_copy_takes_nothing_else_along() {
        let (from, old) = (pc(), switch());
        let mut to = old.clone();
        What::Item(0).copy(&from, &mut to).unwrap();
        let c = compare(&old, &to).unwrap();
        assert_eq!((c.known.len(), c.known[0].lines.len(), c.unmapped.len()), (1, 1, 0));
        assert_eq!(c.known[0].title, "Items");
        let story = fields::find("story_progress").unwrap();
        assert_eq!(What::field(story), None);
    }
}
