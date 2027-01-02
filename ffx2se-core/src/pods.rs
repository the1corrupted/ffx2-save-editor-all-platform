//! Trap pods, which catch creatures for the Fiend Arena.

use crate::save::Save;

/// How the game's scripts write the sizes, and what they are called.
pub const SIZES: [(u8, &str); 4] = [(20, "S"), (30, "M"), (50, "L"), (80, "SP")];

/// How many the party can carry.
pub const ROOM: usize = 8;

/// The sizes of the pods the party has.
pub fn list(save: &Save) -> Vec<u8> {
    save.trap_pods.iter().copied().filter(|&p| p != 0).collect()
}

/// The game adds a new pod behind the ones it has counted, so there is no gap between them.
pub fn set(save: &mut Save, pods: &[u8]) -> Result<(), String> {
    if pods.len() > ROOM {
        return Err(format!("the party can carry {ROOM} trap pods"));
    }
    if let Some(p) = pods.iter().find(|p| !SIZES.iter().any(|s| s.0 == **p)) {
        return Err(format!("there is no trap pod of size {p}"));
    }
    save.trap_pods = [0; ROOM];
    save.trap_pods[..pods.len()].copy_from_slice(pods);
    save.trap_pod_count = pods.len() as u8;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::switch;

    #[test]
    fn pods_are_counted_and_have_no_gaps() {
        let mut s = switch();
        set(&mut s, &[80, 20, 50]).unwrap();
        assert_eq!((list(&s), s.trap_pod_count), (vec![80, 20, 50], 3));
        s.trap_pods = [0, 20, 0, 80, 0, 0, 0, 0];
        let left = list(&s);
        set(&mut s, &left).unwrap();
        assert_eq!((s.trap_pods, s.trap_pod_count), ([20, 80, 0, 0, 0, 0, 0, 0], 2));
        assert!(set(&mut s, &[20; 9]).is_err() && set(&mut s, &[21]).is_err());
        assert_eq!(s.trap_pod_count, 2);
    }
}
