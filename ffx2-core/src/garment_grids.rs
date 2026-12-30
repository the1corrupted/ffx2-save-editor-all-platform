//! The dresspheres on the garment grids. A grid has up to 10 places, and the save has a byte for each: the number of a
//! dressphere as the party has it, or 0.
//!
//! In all 183 saves looked at, each girl wears a dressphere that is on the grid she wears, the party has both, and no
//! grid holds the same dressphere twice, a special one, or one the party doesn't have.

use crate::inventory;
use crate::layout::SaveData;
use crate::names::{self, DRESSPHERES, GARMENT_GRIDS};
use crate::save::Save;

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

/// The dressphere a girl wears, by its number from 0x5000.
fn worn(save: &SaveData, who: usize) -> Option<usize> {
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
}

#[cfg(test)]
mod tests {
    use super::*;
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
