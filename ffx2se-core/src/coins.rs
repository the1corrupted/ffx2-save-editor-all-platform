//! The 64 coins of Sphere Break.
//!
//! When the game gives the first coin of a kind, it also writes the number on it and what it sells for. A coin that is only
//! counted would be worth nothing in the game and count as 0 on the table.

use crate::layout::span;
use crate::save::Save;

pub const MOST: u8 = 99;

/// What the game's scripts write for a new coin.
const PRICE: u16 = 100;
const NUMBERS: [u8; 64] = [
    1, 5, 3, 2, 3, 5, 2, 6, 5, 3, 2, 8, 7, 1, 4, 3, 4, 9, 3, 7, 2, 5, 1, 6, 8, 3, 9, 7, 1, 5, 2, 4, 3, 7, 4, 9, 3, 1,
    6, 2, 5, 1, 3, 9, 7, 3, 3, 2, 3, 7, 6, 5, 4, 2, 3, 9, 9, 9, 9, 9, 9, 9, 9, 9,
];

pub const COUNT: usize = NUMBERS.len();

/// The number on a coin, by its place in the game's list.
pub fn number(coin: usize) -> Option<u8> {
    NUMBERS.get(coin).copied()
}

pub fn count(save: &Save, coin: usize) -> Result<u8, String> {
    save.coins.get(coin).copied().ok_or_else(|| no_coin(coin))
}

pub fn set_count(save: &mut Save, coin: usize, count: u8) -> Result<(), String> {
    let number = number(coin).ok_or_else(|| no_coin(coin))?;
    save.coins[coin] = count.min(MOST);
    if count > 0 {
        if save.coin_prices[coin].get() == 0 {
            save.coin_prices[coin].set(PRICE);
        }
        save.coin_numbers[coin] = number;
        save.set_bit(span!(coins_known).start, coin, true)?;
    }
    Ok(())
}

/// Whether the game could have this coin as it is in the save.
pub fn is_sound(save: &Save, coin: usize) -> bool {
    let known = save.bit(span!(coins_known).start, coin) == Ok(true);
    let complete = known && save.coin_prices[coin].get() > 0 && Some(save.coin_numbers[coin]) == number(coin);
    save.coins[coin] == 0 || (save.coins[coin] <= MOST && complete)
}

fn no_coin(coin: usize) -> String {
    format!("there is no coin {}", coin + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{pc, switch};

    #[test]
    fn a_new_coin_can_be_played_and_sold() {
        for mut s in [pc(), switch()] {
            for i in 0..COUNT {
                let price = s.coin_prices[i].get();
                set_count(&mut s, i, 5).unwrap();
                assert_eq!(count(&s, i), Ok(5));
                assert_eq!(s.coin_prices[i].get(), if price == 0 { 100 } else { price });
                assert_eq!(Some(s.coin_numbers[i]), number(i));
                assert_eq!(s.bit(span!(coins_known).start, i), Ok(true));
                set_count(&mut s, i, 0).unwrap();
                assert_eq!(count(&s, i), Ok(0));
            }
            set_count(&mut s, 0, 255).unwrap();
            assert_eq!(count(&s, 0), Ok(MOST));
            assert!(set_count(&mut s, COUNT, 1).is_err() && count(&s, COUNT).is_err());
        }
    }
}
