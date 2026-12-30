//! How the arcane bellows, the hungry chest and the wand on an arcane worktable are drawn at a moment
//! (`TileBellowsRenderer`, `TileChestHungryRenderer`, `TileArcaneWorkbenchRenderer`).

use crate::bellows::Facing;
use crate::items::wand_vis::CastingWand;

/// A box of a model, in texels: 16 to a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cuboid {
    /// Where its faces start on the sheet.
    pub sheet: [i32; 2],
    /// Its lowest corner, from `pivot`.
    pub origin: [f32; 3],
    pub size: [f32; 3],
    /// The point it turns about and is scaled from.
    pub pivot: [f32; 3],
}

const fn cuboid(sheet: [i32; 2], origin: [f32; 3], size: [f32; 3], pivot: [f32; 3]) -> Cuboid {
    Cuboid {
        sheet,
        origin,
        size,
        pivot,
    }
}

// The bellows. Their model stands in the middle of the block, y up, with the nozzle to the south.

pub const BELLOWS_SHEET: [u32; 2] = [128, 64];

const PLANK: [f32; 3] = [12.0, 2.0, 12.0];
/// The plank at the foot of the block (the original's `TopPlank`: it thought y to point down).
pub const LOW_PLANK: Cuboid = cuboid([0, 0], [-6.0, 0.0, -6.0], PLANK, [0.0; 3]);
pub const HIGH_PLANK: Cuboid = cuboid([0, 0], [-6.0, 0.0, -6.0], PLANK, [0.0, 14.0, 0.0]);
/// The two that do not move.
pub const MIDDLE_PLANK: Cuboid = cuboid([0, 0], [-6.0, -1.0, -6.0], PLANK, [0.0, 8.0, 0.0]);
pub const NOZZLE: Cuboid = cuboid([0, 36], [-2.0, -2.0, 0.0], [4.0, 4.0, 2.0], [0.0, 8.0, 6.0]);
/// Scaled by [`bag_scale`] about the middle of the block.
pub const BAG: Cuboid = cuboid(
    [48, 0],
    [-10.0, -12.03333, -10.0],
    [20.0, 24.0, 20.0],
    [0.0, 0.5, 0.0],
);

/// Degrees counterclockwise about the y axis, seen from above.
pub fn bellows_turn(facing: Facing) -> f32 {
    match facing {
        Facing::South => 0.0,
        Facing::East => 90.0,
        Facing::North => 180.0,
        Facing::West => 270.0,
    }
}

/// How far the two outer planks are moved to the middle, in blocks, with the bag `inflation` full.
pub fn plank_shift(inflation: f32) -> f32 {
    0.5 - (0.125 + inflation * 0.875) / 2.0
}

pub fn bag_scale(inflation: f32) -> [f32; 3] {
    [0.5, (inflation + 0.1) / 2.0, 0.5]
}

// The chest: the single chest's model of the original game, y down from the top of the block, the front to z 0.

pub const CHEST_SHEET: [u32; 2] = [64, 64];

pub const CHEST_BASE: Cuboid = cuboid([0, 19], [0.0; 3], [14.0, 10.0, 14.0], [1.0, 6.0, 1.0]);
/// The lid and its knob turn by [`lid_turn`] about x.
pub const LID: Cuboid = cuboid(
    [0, 0],
    [0.0, -5.0, -14.0],
    [14.0, 5.0, 14.0],
    [1.0, 7.0, 15.0],
);
pub const KNOB: Cuboid = cuboid(
    [0, 0],
    [-1.0, -2.0, -15.0],
    [2.0, 4.0, 1.0],
    [8.0, 7.0, 15.0],
);

/// Degrees about the y axis of the model's frame, whose y points down. South is also how the original draws one
/// that was stored to look up or down.
pub fn chest_turn(facing: Option<Facing>) -> f32 {
    match facing {
        Some(Facing::North) => 180.0,
        Some(Facing::West) => 90.0,
        Some(Facing::East) => -90.0,
        Some(Facing::South) | None => 0.0,
    }
}

/// Radians, for a lid `openness` (eased, 0 to 1) quarter turns open.
pub fn lid_turn(openness: f32) -> f32 {
    -openness * std::f32::consts::FRAC_PI_2
}

// The wand on the worktable.

/// The middle of the wand from the block's lower north-west corner. It lies on the top, its picture's top to the
/// south and its right to the west.
pub const WAND_AT: [f32; 3] = [0.5, 1.0 + WAND_THICK * WAND_SIZE / 2.0, 0.5];
const WAND_SIZE: f32 = 0.75;
/// Of the picture's width; an item of the engine is a sixteenth thick.
const WAND_THICK: f32 = 0.06;
pub const WAND_SCALE: [f32; 3] = [WAND_SIZE, WAND_SIZE, WAND_SIZE * WAND_THICK * 16.0];

/// What the clients are told of the wand on a table: 0 for none.
pub fn wand_code(wand: Option<CastingWand>) -> i8 {
    let place = CastingWand::ALL
        .into_iter()
        .position(|other| Some(other) == wand);
    place.map_or(0, |place| place as i8 + 1)
}

/// The place in [`CastingWand::ALL`] of the wand that [`wand_code`] told of.
pub fn wand_place(code: i8) -> Option<usize> {
    let place = usize::try_from(code).ok()?.checked_sub(1)?;
    (place < CastingWand::ALL.len()).then_some(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pump's ends (the contract's `pump`).
    const HIGH: f32 = 1.0;
    const LOW: f32 = 0.35;

    /// The lowest and highest y of a box that is only scaled about its frame's origin and moved, in texels.
    fn heights(part: Cuboid, scale: f32, moved: f32) -> [f32; 2] {
        let low = part.pivot[1] + part.origin[1];
        [low, low + part.size[1]].map(|y| y * scale + moved)
    }

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
    }

    fn bag(inflation: f32) -> [f32; 2] {
        heights(BAG, bag_scale(inflation)[1], 8.0)
    }

    /// The texel `at` of the lid's frame, turned as the renderer turns it, as [height above the floor, depth
    /// from the front].
    fn turned(part: Cuboid, at: [f32; 2], openness: f32) -> [f32; 2] {
        let (sin, cos) = lid_turn(openness).sin_cos();
        let [y, z] = at;
        let down = part.pivot[1] + y * cos - z * sin;
        [16.0 - down, part.pivot[2] + y * sin + z * cos]
    }

    #[test]
    fn full_bellows_fill_the_block() {
        let shift = plank_shift(HIGH) * 16.0;
        assert!(near(heights(LOW_PLANK, 1.0, shift), [0.0, 2.0]));
        assert!(near(heights(HIGH_PLANK, 1.0, -shift), [14.0, 16.0]));
        assert!(near(heights(MIDDLE_PLANK, 1.0, 0.0), [7.0, 9.0]));
        assert!(near(heights(NOZZLE, 1.0, 0.0), [6.0, 10.0]));
        // As in the block's still model.
        assert!(near(bag(HIGH), [1.6567, 14.8567]), "{:?}", bag(HIGH));
    }

    #[test]
    fn empty_bellows_press_the_planks_together() {
        let shift = plank_shift(LOW) * 16.0;
        assert!(near(heights(LOW_PLANK, 1.0, shift), [4.55, 6.55]));
        assert!(near(heights(HIGH_PLANK, 1.0, -shift), [9.45, 11.45]));
        let [low, high] = bag(LOW);
        assert!(low > 4.55 && high < 11.45, "{low} {high}");
    }

    #[test]
    fn the_nozzle_points_where_they_look() {
        for facing in Facing::ALL {
            // The south is (0, 1) in x and z.
            let (sin, cos) = bellows_turn(facing).to_radians().sin_cos();
            let [x, _, z] = facing.step();
            assert_eq!([sin.round() as i32, cos.round() as i32], [x, z]);
        }
    }

    #[test]
    fn the_chest_looks_to_its_facing() {
        for facing in Facing::ALL {
            // The front is at -z of a frame whose y and z point the other way.
            let (sin, cos) = chest_turn(Some(facing)).to_radians().sin_cos();
            let [x, _, z] = facing.step();
            assert_eq!([-sin.round() as i32, cos.round() as i32], [x, z]);
        }
        assert_eq!(chest_turn(None), chest_turn(Some(Facing::South)));
    }

    #[test]
    fn a_closed_lid_lies_on_the_chest_and_an_open_one_stands_behind_it() {
        let front_top = [LID.origin[1], LID.origin[2]];
        assert!(near(turned(LID, front_top, 0.0), [14.0, 1.0]));
        assert!(near(turned(LID, front_top, 1.0), [23.0, 20.0]));
        // Half way it is above the chest, not in it.
        let front_foot = [0.0, LID.origin[2]];
        assert!(turned(LID, front_foot, 0.5)[0] > 14.0);
        let knob = [KNOB.origin[1], KNOB.origin[2]];
        assert!(near(turned(KNOB, knob, 0.0), [11.0, 0.0]));
    }

    #[test]
    fn the_wand_lies_on_the_top_three_quarters_of_a_block_long() {
        let thick = WAND_SCALE[2] / 16.0;
        assert!((thick - 0.045).abs() < 1e-6);
        assert!((WAND_AT[1] - thick / 2.0 - 1.0).abs() < 1e-6);
        // From 0.125 on, as the original places its corner.
        assert_eq!(WAND_AT[0] - WAND_SCALE[0] / 2.0, 0.125);
    }

    #[test]
    fn each_wand_has_its_code() {
        assert_eq!(wand_place(wand_code(None)), None);
        for (place, wand) in CastingWand::ALL.into_iter().enumerate() {
            assert_eq!(wand_place(wand_code(Some(wand))), Some(place));
        }
        for odd in [-1, 4, i8::MIN, i8::MAX] {
            assert_eq!(wand_place(odd), None);
        }
    }
}
