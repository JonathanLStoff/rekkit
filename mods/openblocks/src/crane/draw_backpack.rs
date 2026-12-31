//! How the crane looks on a back and over one's own eyes (`ModelCraneBackpack`). On a back it is in
//! the frame of the game's own models: 16 to a block, y down, the front towards -z, the shoulders
//! at 0.

pub const SPRITE: &str = "openblocks:models/crane";
pub const TEXTURE: [f32; 2] = [128.0, 64.0];

/// A box: its low corner, its size, where it begins on the texture.
pub type Cube = ([f32; 3], [f32; 3], [f32; 2]);

/// What turns with the body: the backpack with its straps, and the tower.
pub const BACKPACK: Cube = ([-4.0, 0.0, -2.0], [8.0, 12.0, 8.0], [0.0, 0.0]);
pub const TOWER: Cube = ([-1.0, -16.0, 6.0], [2.0, 24.0, 2.0], [32.0, 0.0]);
/// What turns with the head, about its pivot. It is made pointing backwards.
pub const ARM: Cube = ([-1.0, 0.0, 1.0], [2.0, 2.0, 42.0], [0.0, 0.0]);

/// Where the arm turns. One who sneaks leans forward, and the tower's top with him.
pub fn pivot(sneaks: bool) -> [f32; 3] {
    if sneaks {
        // Lifted by an eighth of a block.
        [0.0, -16.0 - 2.0, -0.15]
    } else {
        [0.0, -16.0, 7.0]
    }
}

/// The straps lie on the shirt. Today's players wear a jacket a quarter of a pixel over it.
const OVER_THE_JACKET: f32 = 0.3 / 16.0;

/// A corner (in blocks) of the backpack, moved out over the jacket.
pub fn grown(corner: [f32; 3]) -> [f32; 3] {
    let (at, size, _) = BACKPACK;
    std::array::from_fn(|i| {
        let middle = (at[i] + size[i] / 2.0) / 16.0;
        corner[i] + OVER_THE_JACKET.copysign(corner[i] - middle)
    })
}

/// Where a corner of the arm (in blocks) is in the world, for one who looks out of his own `eyes`.
/// It turns with him and never nods.
pub fn before_the_eyes(corner: [f32; 3], eyes: [f64; 3], yaw: f32) -> [f64; 3] {
    let [px, py, pz] = pivot(false);
    let [x, y, z] = corner.map(f64::from);
    let x = x + f64::from(px) / 16.0;
    let y = y + f64::from(py) / 16.0 + 1.6;
    let z = z + f64::from(pz) / 16.0 - 1.0;
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    [
        eyes[0] + x * cos - z * sin,
        eyes[1] + y,
        eyes[2] + x * sin + z * cos,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn the_boxes_are_the_originals() {
        assert_eq!(BACKPACK.1, [8.0, 12.0, 8.0]);
        assert_eq!((TOWER.1, TOWER.2), ([2.0, 24.0, 2.0], [32.0, 0.0]));
        assert_eq!(ARM.1, [2.0, 2.0, 42.0]);
        // The unfolded arm fills its texture's width: 2 * (42 + 2).
        assert!(2.0 * (ARM.1[2] + ARM.1[0]) <= TEXTURE[0]);
        // The tower ends where the arm turns.
        assert_eq!(TOWER.0[1], pivot(false)[1]);
        assert_eq!(pivot(true), [0.0, -18.0, -0.15]);
    }

    #[test]
    fn the_straps_are_over_the_jacket_on_every_side() {
        assert!(grown([-0.25, 0.0, -0.125])[2] < -2.25 / 16.0);
        let [x, y, z] = grown([0.25, 0.75, 0.375]);
        assert!(x > 4.25 / 16.0 && y > 0.75 && z > 0.375);
    }

    #[test]
    fn the_own_arm_points_where_one_looks_over_the_eyes() {
        let eyes = [10.0, 65.0, -3.0];
        let tip = [0.0, 0.0, 43.0 / 16.0];
        let south = before_the_eyes(tip, eyes, 0.0);
        assert!(near(south, [10.0, 65.6, -3.0 + 2.125]), "{south:?}");
        // West is where 90 degrees look.
        let west = before_the_eyes(tip, eyes, 90.0);
        assert!(near(west, [10.0 - 2.125, 65.6, -3.0]), "{west:?}");
    }
}
