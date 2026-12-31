//! What a mini me does of its own (`EntityAIPickupPlayer`, `EntityAIBreakBlock`): it goes to its
//! owner and lifts them, and it breaks flowers and torches.

pub const SPEED: f64 = 1.0;
/// The game asked a mob's tasks to start every third tick.
const TASKS: i32 = 3;
/// The break is tried at every fourth tick of the world.
const TRIES_AT: i64 = 4;
pub const TRIES: usize = 20;
/// How far from its own box it finds its owner.
const SIGHT: f64 = 10.0;
/// Nearer than this it lifts, or breaks.
const REACH: f64 = 1.0;
/// Ticks it may take from the end of its path to what it wants: the game's path ends in the block
/// before; the original's went on to the very block.
pub const LAST_STEPS: i32 = 40;

const TORCHES: [&str; 2] = ["minecraft:torch", "minecraft:wall_torch"];
/// The original's `BlockFlower`: every flower one block high.
pub const FLOWERS: &str = "minecraft:small_flowers";

pub fn may_start(age: i32) -> bool {
    age % TASKS == 0
}

/// Whether it looks for a block in this tick of the world.
pub fn may_look(time: i64, id: u32) -> bool {
    (time + i64::from(id % 10)).rem_euclid(TRIES_AT) == 0
}

/// Whether it breaks such a block.
pub fn breaks(id: &str, is_flower: bool) -> bool {
    is_flower || TORCHES.contains(&id)
}

/// A cell around it. `roll` gives a number from 0 to below its argument.
pub fn cell(at: [f64; 3], mut roll: impl FnMut(i32) -> i32) -> [i32; 3] {
    let [x, y, z] = at.map(|c| c.floor() as i32);
    [x + roll(16) - 8, y + roll(3) - 1, z + roll(16) - 8]
}

type Bounds = [[f64; 3]; 2];

/// Whether a player's box is near enough to its own to be found.
pub fn sees(own: Bounds, player: Bounds) -> bool {
    (0..3).all(|i| player[1][i] > own[0][i] - SIGHT && player[0][i] < own[1][i] + SIGHT)
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}

pub fn reaches(from: [f64; 3], to: [f64; 3]) -> bool {
    distance_squared(from, to) < REACH * REACH
}

/// Whether what it wants is so close to its path's end that it walks straight on.
pub fn walks_on(from: [f64; 3], to: [f64; 3]) -> bool {
    distance_squared(from, to) <= 2.5 * 2.5
}

/// Where a cell's block is reached, and where the way to it leads.
pub fn block_middle(cell: [i32; 3]) -> [f64; 3] {
    cell.map(|c| f64::from(c) + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_looks_every_fourth_tick_of_its_own() {
        let looks = |id| (0..40).filter(|&time| may_look(time, id)).count();
        assert!((0..20).all(|id| looks(id) == 10));
        assert!(may_look(0, 0) && !may_look(0, 1) && may_look(3, 1));
        assert!(may_start(0) && !may_start(1) && may_start(3));
    }

    #[test]
    fn a_cell_is_eight_blocks_away_at_most() {
        assert_eq!(cell([0.5, 64.0, -0.5], |_| 0), [-8, 63, -9]);
        assert_eq!(cell([0.5, 64.0, -0.5], |below| below - 1), [7, 65, 6]);
    }

    #[test]
    fn breaks_flowers_and_torches_only() {
        assert!(breaks("minecraft:poppy", true));
        assert!(breaks("minecraft:torch", false) && breaks("minecraft:wall_torch", false));
        assert!(!breaks("minecraft:redstone_torch", false));
        assert!(!breaks("minecraft:short_grass", false));
    }

    #[test]
    fn finds_its_owner_ten_blocks_from_its_box() {
        let own = [[-0.3, 0.0, -0.3], [0.3, 0.95, 0.3]];
        let at = |x: f64| [[x - 0.3, 0.0, -0.3], [x + 0.3, 1.8, 0.3]];
        assert!(sees(own, at(10.5)) && !sees(own, at(10.7)));
        assert!(sees(own, at(-10.5)) && !sees(own, at(-10.7)));
    }

    #[test]
    fn has_to_stand_in_the_block_to_break_it() {
        let middle = block_middle([2, 0, 0]);
        assert!(reaches([2.0, 0.0, 0.5], middle) && !reaches([1.5, 0.0, 0.5], middle));
        assert!(walks_on([1.5, 0.0, 0.5], middle));
    }
}
