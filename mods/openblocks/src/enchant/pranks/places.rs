//! The pranks with the place a player is in: snow from above, a pearl of theirs, a box of dirt and
//! some ice high up (`SnowballsFlimFlam`, `TeleportFlimFlam`, `EncaseFlimFlam`,
//! `SkyblockFlimFlam`).

pub const SNOWBALLS: u32 = 200;
/// How far over the player's feet they start.
pub const SNOW_OVER: f64 = 4.0;
/// How far over the player's feet the pearl starts.
pub const PEARL_OVER: f64 = 1.0;

/// How a snowball flies, for two random numbers from a normal distribution.
pub fn snowball([x, z]: [f64; 2]) -> [f64; 3] {
    [x * 0.05, 1.0, z * 0.05]
}

pub fn pearl([x, z]: [f64; 2]) -> [f64; 3] {
    [x, 0.5, z]
}

/// The cells of the box around a player with the feet in `feet`, in the order they are filled.
pub fn encased([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    let cells = (-1..=2)
        .flat_map(|up| (-1..=1).flat_map(move |east| (-1..=1).map(move |south| [east, up, south])));
    cells
        .filter(|&[east, up, south]| up == 2 || east != 0 || south != 0)
        .map(move |[east, up, south]| [x + east, y + up, z + south])
}

/// The cell for the torch: the player's head.
pub fn torch([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y + 1, z]
}

/// The ways a torch can hang on a wall, in the order the game tries them.
pub const TORCH_FACES: [&str; 4] = ["east", "west", "south", "north"];

/// The middle of the ice for a player with the feet in `feet`; `top` is the first height nothing
/// can be built at. The original counts from 256.
pub fn platform([x, y, z]: [i32; 3], top: i32) -> [i32; 3] {
    [x, (y + 150).min(top - 6), z]
}

/// The ice: a bowl of five, with its middle free.
pub fn ice([x, y, z]: [i32; 3]) -> [[i32; 3]; 5] {
    [
        [x, y - 1, z],
        [x + 1, y, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x - 1, y, z],
    ]
}

/// Where the player is put, over the middle.
pub fn over([x, y, z]: [i32; 3]) -> [f64; 3] {
    [f64::from(x) + 0.5, f64::from(y) + 1.0, f64::from(z) + 0.5]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_has_33_cells_and_leaves_the_player_free() {
        let feet = [10, 64, -3];
        let mut cells: Vec<_> = encased(feet).collect();
        assert_eq!(cells.len(), 33);
        for free in [[10, 63, -3], feet, torch(feet)] {
            assert!(!cells.contains(&free));
        }
        assert!(cells.contains(&[10, 66, -3]));
        assert!(cells.iter().all(|cell| (63..=66).contains(&cell[1])));
        assert_eq!(cells.iter().filter(|cell| cell[1] == 66).count(), 9);
        cells.sort_unstable();
        cells.dedup();
        assert_eq!(cells.len(), 33);
    }

    #[test]
    fn the_ice_is_150_up_or_just_under_the_top() {
        assert_eq!(platform([1, 64, 2], 320), [1, 214, 2]);
        assert_eq!(platform([1, 164, 2], 320), [1, 314, 2]);
        assert_eq!(platform([1, 318, 2], 320), [1, 314, 2]);
        assert_eq!(platform([1, 200, 2], 256), [1, 250, 2]);
    }

    #[test]
    fn the_player_falls_on_the_ice() {
        let middle = [0, 100, 0];
        assert_eq!(over(middle), [0.5, 101.0, 0.5]);
        assert!(!ice(middle).contains(&middle));
        assert!(ice(middle).contains(&[0, 99, 0]));
    }

    #[test]
    fn snow_goes_up_and_the_pearl_far() {
        assert_eq!(snowball([2.0, -1.0]), [0.1, 1.0, -0.05]);
        assert_eq!(pearl([2.0, -1.0]), [2.0, 0.5, -1.0]);
    }
}
