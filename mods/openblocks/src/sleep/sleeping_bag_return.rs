//! Out of the sleeping bag: where it goes, what comes back to the chest, where the player stands.

/// The slots a bag remembers: the hotbar, and the off hand the original did not have.
pub const HOTBAR: u32 = 9;
pub const OFF_HAND: u32 = 40;

/// A saved slot, when there is such a one.
pub fn slot(saved: i32) -> Option<u32> {
    u32::try_from(saved)
        .ok()
        .filter(|&slot| slot < HOTBAR || slot == OFF_HAND)
}

/// What is in the slot the bag came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    Empty,
    /// Something for the chest that is no bag.
    Chestpiece,
    Other,
}

/// Where the bag goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    /// Into its slot, and what was there onto the chest.
    Swap(u32),
    Slot(u32),
    /// To the other items, or at the player's feet.
    Items,
}

pub fn back(slot: Option<u32>, there: There) -> Back {
    match (slot, there) {
        (Some(slot), There::Chestpiece) => Back::Swap(slot),
        (Some(slot), There::Empty) => Back::Slot(slot),
        _ => Back::Items,
    }
}

/// The body of someone who sleeps or crawls: one that stands lies down by itself under a low
/// ceiling.
const HALF_WIDTH: f64 = 0.3;
const HEIGHT: f64 = 0.6;

/// The room a player needs at `feet`, a hair less than their body: they may touch a wall.
pub fn room([x, y, z]: [f64; 3]) -> [f64; 6] {
    const HAIR: f64 = 1.0e-4;
    let half = HALF_WIDTH - HAIR;
    [
        x - half,
        y + HAIR,
        z - half,
        x + half,
        y + HEIGHT - HAIR,
        z + half,
    ]
}

/// Where a player wakes who lay down at `from`: there, but not in a block that came meanwhile.
pub fn wakes_at(from: [f64; 3], is_free: impl Fn([f64; 3]) -> bool) -> [f64; 3] {
    if is_free(from) {
        return from;
    }
    let cell = from.map(f64::floor);
    let beside = [
        (0, 0),
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ];
    (0..=2)
        .flat_map(|up| beside.map(|(x, z)| (x, up, z)))
        .map(|(x, up, z)| {
            [
                cell[0] + 0.5 + f64::from(x),
                cell[1] + f64::from(up),
                cell[2] + 0.5 + f64::from(z),
            ]
        })
        .find(|&at| is_free(at))
        .unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_slot_is_none() {
        assert_eq!(slot(0), Some(0));
        assert_eq!(slot(8), Some(8));
        assert_eq!(slot(40), Some(40));
        assert_eq!(slot(9), None);
        assert_eq!(slot(-1), None);
    }

    #[test]
    fn nothing_in_the_slot_is_lost() {
        assert_eq!(back(Some(3), There::Chestpiece), Back::Swap(3));
        assert_eq!(back(Some(3), There::Empty), Back::Slot(3));
        assert_eq!(back(Some(3), There::Other), Back::Items);
        assert_eq!(back(None, There::Empty), Back::Items);
        assert_eq!(back(None, There::Chestpiece), Back::Items);
    }

    #[test]
    fn wakes_on_the_exact_spot() {
        let from = [10.3, 64.0, -2.7];
        assert_eq!(wakes_at(from, |_| true), from);
    }

    #[test]
    fn never_wakes_in_a_block() {
        let from = [10.3, 64.0, -2.7];
        let above = wakes_at(from, |[_, y, _]| y >= 65.0);
        assert_eq!(above, [10.5, 65.0, -2.5]);
        let beside = wakes_at(from, |[x, _, _]| x > 11.0);
        assert_eq!(beside, [11.5, 64.0, -2.5]);
        // Walled in all round: the engine helps, not another place.
        assert_eq!(wakes_at(from, |_| false), from);
    }
}
