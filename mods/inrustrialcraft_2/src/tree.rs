//! `WorldGenRubTree`: the rubber tree, grown from a sapling or with the world.

/// What the tree asks of the place it grows in.
pub trait Ground {
    fn air(&mut self, pos: [i32; 3]) -> bool;
    /// A random number under `n`.
    fn roll(&mut self, n: u32) -> u32;
    /// Rubber wood, with a hole full of resin on one of the four sides.
    fn wood(&mut self, pos: [i32; 3], hole: Option<&'static str>);
    /// Leaves so many blocks from the wood.
    fn leaves(&mut self, pos: [i32; 3], distance: u32);
}

/// The sides a hole can be on, as the original numbers them.
const SIDES: [&str; 4] = ["north", "south", "west", "east"];
/// The room a tree looks for.
const TALLEST: i32 = 8;

/// `grow`, from the place of the lowest wood. The caller has seen to the soil, and that the
/// place itself is free or the sapling's.
pub fn grow(ground: &mut dyn Ground, [x, y, z]: [i32; 3]) -> bool {
    let mut room = 1;
    while room < TALLEST && ground.air([x, y + room, z]) {
        room += 1;
    }
    if room < 2 {
        return false;
    }
    let half = room / 2;
    let height = half + ground.roll((room - half + 1) as u32) as i32;
    let mut chance = 25;
    for i in 0..height {
        let mut hole = None;
        if ground.roll(100) as i32 <= chance {
            chance -= 10;
            hole = SIDES.get(ground.roll(4) as usize).copied();
        }
        ground.wood([x, y + i, z], hole);
        if height < 4 || (height < 7 && i > 1) || i > 2 {
            crown(ground, [x, y + i, z], (i + 4 - height).max(1) as u32);
        }
    }
    let top = height / 4 + ground.roll(2) as i32 + 1;
    for i in 0..top {
        let at = [x, y + height + i, z];
        if ground.air(at) {
            ground.leaves(at, i as u32 + 1);
        }
    }
    true
}

/// The leaves around one piece of the trunk: never at the corners, at the edge with luck.
fn crown(ground: &mut dyn Ground, [x, y, z]: [i32; 3], odds: u32) {
    for dx in -2_i32..=2 {
        for dz in -2_i32..=2 {
            let (inner_x, inner_z) = (dx.abs() < 2, dz.abs() < 2);
            let grows = match (inner_x, inner_z) {
                (true, true) => true,
                (false, false) => false,
                _ => ground.roll(odds) == 0,
            };
            let at = [x + dx, y, z + dz];
            if grows && ground.air(at) {
                ground.leaves(at, dx.unsigned_abs() + dz.unsigned_abs());
            }
        }
    }
}
