//! The dresspheres on the garment grids. A grid has up to 10 places, and the save has a byte for each: the number of a
//! dressphere as the party has it, or 0.
//!
//! In all 183 saves looked at, each girl wears a dressphere that is on the grid she wears, the party has both, and no
//! grid holds the same dressphere twice, a special one, or one the party doesn't have.

mod data;

use crate::inventory;
use crate::layout::SaveData;
use crate::names::{self, DRESSPHERES, GARMENT_GRIDS};
use crate::save::Save;

pub use data::EFFECTS;

/// The places that dresspheres can be put in, as far as they were used in the game's own saves.
#[rustfmt::skip]
const PLACES: [&[usize]; 64] = [
    &[0, 1, 2, 3, 4, 5],
    &[0, 1, 2, 3, 8],
    &[0, 1, 2, 3, 8],
    &[0, 1, 2, 3, 8],
    &[0, 1, 2, 3, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 1, 2, 3],
    &[0, 1, 2, 3],
    &[0, 1, 2],
    &[0, 1, 2],
    &[0, 1, 2],
    &[0, 1, 2],
    &[0, 1, 2],
    &[0, 2, 4, 6],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[0, 2, 4, 6, 8],
    &[1, 2, 3, 4],
    &[1, 2, 3, 4],
    &[1, 2, 3, 4],
    &[0, 1, 2],
    &[2, 3, 4, 5, 8],
    &[2, 3, 4, 5, 8],
    &[0, 2, 4],
    &[0, 1, 3],
    &[0, 3, 4, 5],
    &[0, 3, 5, 6],
    &[0, 3, 4, 5, 6],
    &[1, 3, 5, 7],
    &[1, 3, 5, 7],
    &[1, 3, 5, 7],
    &[1, 3, 5, 7],
    &[1, 3, 5, 7],
    &[1, 3, 6, 7, 8, 9],
    &[0, 1, 4, 5, 6, 7],
    &[0, 1, 4, 5, 6, 7],
    &[0, 1, 4, 5, 6, 7],
    &[0, 2, 4, 6, 8, 9],
    &[0, 2, 4, 6, 8, 9],
    &[0, 2, 4, 6, 8, 9],
    &[0, 1, 2, 3, 6, 8],
    &[0, 1, 2, 3, 4, 6],
    &[0, 1, 2, 3, 4],
    &[0, 1, 2, 3, 4],
    &[1, 2, 3, 4, 5],
    &[0, 1, 2, 3, 4],
    &[0, 2, 4, 5],
    &[1, 2, 3, 6],
    &[1, 2, 3, 4, 5],
    &[2, 3, 4, 5, 7],
    &[0, 1],
    &[1, 4, 5, 6],
    &[0, 2, 4, 6, 8],
    &[0, 1, 2, 3, 8],
    &[0, 3, 4],
    &[0, 1, 2, 3, 4],
    &[0, 2, 4, 6],
    &[0, 2, 4, 6, 8],
];

/// Whether a grid can hold this dressphere, by its number as the party has it.
fn fits(sphere: usize) -> bool {
    (1..DRESSPHERES.len()).contains(&sphere) && names::party_number(sphere) == sphere && !names::is_special(sphere)
}

/// The dresspheres on a grid, without empty places.
pub fn spheres(save: &SaveData, grid: usize) -> impl Iterator<Item = usize> + '_ {
    save.grid_spheres.get(grid).into_iter().flatten().map(|&s| usize::from(s)).filter(|&s| s > 0)
}

/// The places of a grid that can hold a dressphere, by their number in the save.
pub fn places(grid: usize) -> &'static [usize] {
    PLACES.get(grid).copied().unwrap_or_default()
}

/// The dressphere in a place of a grid, by its number as the party has it. None if the place is empty.
pub fn sphere_at(save: &SaveData, grid: usize, place: usize) -> Option<usize> {
    save.grid_spheres.get(grid)?.get(place).map(|&s| usize::from(s)).filter(|&s| s > 0)
}

/// The dresspheres that the party has and that can be put on a grid.
pub fn placeable(save: &SaveData) -> impl Iterator<Item = usize> + '_ {
    (1..DRESSPHERES.len()).filter(|&s| fits(s) && save.dresspheres[s] > 0)
}

/// Put a dressphere that the party has in a place of a grid, or empty the place. If the grid has the dressphere already, the
/// two places change contents. Whoever wears the grid and finds her dressphere gone wears another one from it.
pub fn set_sphere(save: &mut Save, grid: usize, place: usize, sphere: Option<usize>) -> Result<(), String> {
    if !places(grid).contains(&place) {
        return Err("the grid has no such place".into());
    }
    if sphere.is_some_and(|s| !placeable(save).any(|p| p == s)) {
        return Err("the party doesn't have this dressphere, or it can't be on a grid".into());
    }
    let mut new = save.clone();
    let row = &mut new.grid_spheres[grid];
    let old = row[place];
    let sphere = sphere.unwrap_or(0) as u8;
    if let Some(other) = row.iter().position(|&s| s == sphere && s > 0) {
        row[other] = old;
    }
    row[place] = sphere;
    for who in 0..3 {
        if worn_grid(&new, who) == Some(grid) && worn_is_placed(save, who) && !worn_is_placed(&new, who) {
            wear_from_grid(&mut new, who).map_err(|_| "someone wears this grid, so it needs a dressphere for her")?;
        }
        stand_right(&mut new, who);
    }
    *save = new;
    Ok(())
}

/// Put dresspheres that the party has, and that the grid lacks, in its empty places.
pub fn fill(save: &mut Save, grid: usize) -> Result<(), String> {
    for &place in places(grid) {
        if sphere_at(save, grid, place).is_none() {
            let next = placeable(save).find(|&s| !spheres(save, grid).any(|on| on == s));
            let Some(next) = next else { break };
            set_sphere(save, grid, place, Some(next))?;
        }
    }
    Ok(())
}

/// Let a girl wear a grid that the party has. She keeps her dressphere if it is on the grid, or else takes the first one there
/// that she can wear. An empty grid gets the one she has on.
pub fn wear_grid(save: &mut Save, who: usize, grid: usize) -> Result<(), String> {
    if !inventory::garment_grid(save, grid)? {
        return Err("the party doesn't have this garment grid".into());
    }
    let mut new = save.clone();
    crate::stats::set_garment_grid(&mut new, who, grid)?;
    if !worn_is_placed(&new, who) && wear_from_grid(&mut new, who).is_err() {
        place_worn(&mut new, who)?;
    }
    *save = new;
    Ok(())
}

/// The dressphere a girl wears, by its number from 0x5000.
pub fn worn(save: &SaveData, who: usize) -> Option<usize> {
    usize::from(save.party.get(who)?.dressphere.get()).checked_sub(0x5000)
}

/// The grid that Yuna, Rikku or Paine (0 to 2) wears.
pub fn worn_grid(save: &SaveData, who: usize) -> Option<usize> {
    save.party.get(who).map(|c| usize::from(c.garment_grid.get())).filter(|&g| g < GARMENT_GRIDS.len())
}

/// Whether she wears one that can be worn outside of battle and is hers.
pub fn can_wear(save: &SaveData, who: usize) -> bool {
    worn(save, who).is_some_and(|s| names::wearable_dresspheres(who).any(|id| id as usize == 0x5000 + s))
}

/// Whether what she wears is on the grid she wears.
pub fn worn_is_placed(save: &SaveData, who: usize) -> bool {
    let sphere = worn(save, who).map(names::party_number);
    worn_grid(save, who).is_some_and(|g| spheres(save, g).any(|s| Some(s) == sphere))
}

/// Where the dressphere that she wears is on the grid that she wears.
fn worn_place(save: &SaveData, who: usize) -> Option<usize> {
    let sphere = worn(save, who).map(names::party_number)?;
    save.grid_spheres.get(worn_grid(save, who)?)?.iter().position(|&s| usize::from(s) == sphere)
}

/// Whether the save has her stand where her dressphere is. The save remembers the place of each girl on each grid. In all 183
/// saves looked at, the one on the grid she wears has her dressphere. True if her dressphere isn't on the grid.
pub fn stands_right(save: &SaveData, who: usize) -> bool {
    match (worn_grid(save, who), worn_place(save, who)) {
        (Some(grid), Some(place)) => usize::from(save.grid_stand[who][grid]) == place,
        _ => true,
    }
}

/// Let her stand where her dressphere is, and on other grids on a place that isn't empty.
pub fn stand_right(save: &mut Save, who: usize) {
    if let (Some(grid), Some(place)) = (worn_grid(save, who), worn_place(save, who)) {
        save.grid_stand[who][grid] = place as u8;
    }
    for grid in 0..GARMENT_GRIDS.len() {
        let row = &save.grid_spheres[grid];
        if row.get(usize::from(save.grid_stand[who][grid])).is_none_or(|&s| s == 0) {
            let first = row.iter().position(|&s| s > 0).unwrap_or(0) as u8;
            save.grid_stand[who][grid] = first;
        }
    }
}

/// Dress her in the first dressphere on her grid that she can wear.
pub fn wear_from_grid(save: &mut Save, who: usize) -> Result<(), String> {
    let grid = worn_grid(save, who).ok_or("the garment grid is unknown")?;
    let hers = |s: usize| names::wearable_dresspheres(who).find(|&id| names::party_number(id as usize - 0x5000) == s);
    let id = spheres(save, grid).find_map(hers).ok_or("her garment grid has no dressphere she can wear")?;
    crate::stats::set_dressphere(save, who, id)
}

/// Put what she wears on her grid. If the grid is full, she wears something from it instead.
pub fn place_worn(save: &mut Save, who: usize) -> Result<(), String> {
    let grid = worn_grid(save, who).ok_or("the garment grid is unknown")?;
    let sphere = worn(save, who).map(names::party_number).filter(|&s| fits(s)).ok_or("this can't be on a grid")?;
    if worn_is_placed(save, who) {
        return Ok(());
    }
    match PLACES[grid].iter().find(|&&p| save.grid_spheres[grid][p] == 0) {
        Some(&place) => {
            save.grid_spheres[grid][place] = sphere as u8;
            stand_right(save, who);
            Ok(())
        }
        None => wear_from_grid(save, who),
    }
}

/// The dresspheres that are worn or on a grid, but that the party doesn't have.
pub fn unowned(save: &SaveData) -> Vec<usize> {
    let worn = (0..3).filter(|&who| can_wear(save, who)).filter_map(|who| worn(save, who)).map(names::party_number);
    let placed = (0..GARMENT_GRIDS.len()).flat_map(|g| spheres(save, g));
    let mut out: Vec<_> = worn.chain(placed).filter(|&s| fits(s) && save.dresspheres[s] == 0).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The grids that are worn, but that the party doesn't have.
pub fn worn_unowned(save: &Save) -> Vec<usize> {
    let mut out: Vec<_> =
        (0..3).filter_map(|w| worn_grid(save, w)).filter(|&g| inventory::garment_grid(save, g) == Ok(false)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The places of a grid whose dressphere can't be there: it is special, unknown, or on the grid already.
fn wrong_places(save: &SaveData, grid: usize) -> Vec<usize> {
    let row = &save.grid_spheres[grid];
    let wrong = |&p: &usize| row[p] != 0 && (!fits(row[p].into()) || row[..p].contains(&row[p]));
    (0..row.len()).filter(wrong).collect()
}

/// The grids with something on them that can't be there.
pub fn wrong(save: &SaveData) -> Vec<usize> {
    (0..GARMENT_GRIDS.len()).filter(|&g| !wrong_places(save, g).is_empty()).collect()
}

/// Empty the places that `wrong` is about.
pub fn empty_wrong(save: &mut Save) {
    for g in wrong(save) {
        for p in wrong_places(save, g) {
            save.grid_spheres[g][p] = 0;
        }
    }
    (0..3).for_each(|who| stand_right(save, who));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_stands_where_her_dressphere_is() {
        for mut save in [crate::fixtures::pc(), crate::fixtures::switch()] {
            let right = |save: &Save| (0..3).all(|who| stands_right(save, who));
            assert!(right(&save));
            let before = save.clone();
            (0..3).for_each(|who| stand_right(&mut save, who));
            assert!(save == before);

            let (grid, place) = (worn_grid(&save, 0).unwrap(), worn_place(&save, 0).unwrap());
            let other = *places(grid).iter().find(|&&p| p != place).unwrap();
            let sphere = sphere_at(&save, grid, place);
            set_sphere(&mut save, grid, other, sphere).unwrap();
            assert!(right(&save) && save.grid_stand[0][grid] == other as u8);
            crate::stats::set_dressphere(&mut save, 0, 0x5001).unwrap();
            place_worn(&mut save, 0).unwrap();
            assert!(right(&save));
            crate::inventory::set_garment_grid(&mut save, 9, true).unwrap();
            wear_grid(&mut save, 1, 9).unwrap();
            assert!(right(&save));
        }
    }
    use crate::fixtures::{pc, switch};

    #[test]
    fn the_sample_saves_are_right() {
        for s in [pc(), switch()] {
            assert!((0..3).all(|w| can_wear(&s, w) && worn_is_placed(&s, w)));
            assert!(unowned(&s).is_empty() && worn_unowned(&s).is_empty() && wrong(&s).is_empty());
        }
    }

    #[test]
    fn a_dressphere_goes_on_a_free_place_or_is_changed() {
        let mut s = switch();
        crate::stats::set_dressphere(&mut s, 1, 0x501E).unwrap();
        assert!(!worn_is_placed(&s, 1));
        place_worn(&mut s, 1).unwrap();
        // Festivalist is on the grid under Yuna's number.
        assert!(worn_is_placed(&s, 1) && spheres(&s, 0).any(|x| x == 29));
        assert_eq!(unowned(&s), [29]);
        for (i, &p) in PLACES[0].iter().enumerate() {
            s.grid_spheres[0][p] = i as u8 + 1;
        }
        place_worn(&mut s, 1).unwrap();
        assert_eq!(s.party[1].dressphere.get(), 0x5001);
        assert_eq!(s.party[1].previous_dressphere.get(), 0x5001);
    }

    #[test]
    fn spheres_move_on_a_grid_and_the_wearers_follow() {
        let mut s = switch();
        let old = s.clone();
        // A dressphere moves to the empty place beside it, and leaves its own empty.
        let first = sphere_at(&s, 0, 0);
        assert!(first.is_some() && sphere_at(&s, 0, 1).is_none());
        set_sphere(&mut s, 0, 1, first).unwrap();
        assert_eq!((sphere_at(&s, 0, 0), sphere_at(&s, 0, 1)), (None, first));
        assert!((0..3).all(|w| worn_is_placed(&s, w)));
        // One the party lacks, one that is special, and a place that isn't there.
        assert!(set_sphere(&mut s, 0, 0, Some(6)).is_err() && set_sphere(&mut s, 0, 0, Some(15)).is_err());
        assert!(set_sphere(&mut s, 0, 9, None).is_err());
        // Everyone wears this grid, so the last dressphere stays.
        let results: Vec<_> = PLACES[0].iter().map(|&p| set_sphere(&mut s, 0, p, None)).collect();
        assert!(results.iter().any(Result::is_err));
        assert!((0..3).all(|w| can_wear(&s, w) && worn_is_placed(&s, w)));
        assert!(old != s);
    }

    #[test]
    fn a_new_grid_takes_the_worn_dressphere_along() {
        let mut s = switch();
        assert!(wear_grid(&mut s, 0, 1).is_err(), "the party doesn't have it");
        inventory::set_garment_grid(&mut s, 1, true).unwrap();
        let worn = worn(&s, 0);
        wear_grid(&mut s, 0, 1).unwrap();
        assert_eq!((worn_grid(&s, 0), super::worn(&s, 0)), (Some(1), worn));
        assert!(worn_is_placed(&s, 0));
        fill(&mut s, 1).unwrap();
        let mut on: Vec<_> = spheres(&s, 1).collect();
        assert_eq!(on.len(), placeable(&s).count().min(PLACES[1].len()));
        on.sort_unstable();
        on.dedup();
        assert_eq!(on.len(), spheres(&s, 1).count());
        s.grid_spheres[1] = [0; crate::layout::GRID_ROOM];
        place_worn(&mut s, 0).unwrap();
        // The next one finds only that on it.
        wear_grid(&mut s, 1, 1).unwrap();
        assert_eq!(super::worn(&s, 1), worn);
        assert!(EFFECTS.iter().filter(|e| e.is_empty()).count() == 2);
    }

    #[test]
    fn what_cannot_be_on_a_grid_is_taken_off() {
        let mut s = switch();
        let old = s.clone();
        assert_eq!(s.grid_spheres[1], [0; 32]);
        s.grid_spheres[1][..6].copy_from_slice(&[1, 1, 15, 24, 200, 4]);
        assert_eq!(wrong(&s), [1]);
        empty_wrong(&mut s);
        assert_eq!(s.grid_spheres[1][..6], [1, 0, 0, 0, 0, 4]);
        s.grid_spheres[1] = [0; 32];
        assert!(s == old);
    }
}
