//! The auto anvil's model (`ModelAutoAnvil`, `TileEntityAutoAnvilRenderer`): four boxes, in pixels
//! from the middle of the block's top, y down.

/// A box: its low corner, its size and where it is on the texture.
pub type Part = ([f32; 3], [f32; 3], [f32; 2]);

pub const TEXTURE: [f32; 2] = [128.0, 32.0];
/// The face it is worked on, the neck, the step and the foot.
pub const PARTS: [Part; 4] = [
    ([-8.0, 0.0, -5.0], [16.0, 6.0, 10.0], [0.0, 0.0]),
    ([-4.0, 6.0, -2.0], [8.0, 5.0, 4.0], [0.0, 16.0]),
    ([-5.0, 11.0, -4.0], [10.0, 1.0, 8.0], [24.0, 16.0]),
    ([-7.0, 12.0, -6.0], [14.0, 4.0, 12.0], [52.0, 0.0]),
];

/// Its axis when a player who looks along `yaw` places it.
pub fn axis(yaw: f32) -> &'static str {
    match crate::base::facing::towards_player(yaw) {
        "north" | "south" => "z",
        _ => "x",
    }
}

/// A point of a part, in blocks: where it is in a block with this axis. The anvil is long across
/// its axis, that is from left to right for who placed it.
pub fn stand(axis: &str, [x, y, z]: [f32; 3]) -> [f32; 3] {
    match axis {
        "x" => [0.5 - z, 1.0 - y, 0.5 - x],
        _ => [0.5 + x, 1.0 - y, 0.5 - z],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box all the parts stand in.
    fn bounds(axis: &str) -> [[f32; 3]; 2] {
        let mut bounds = [[f32::MAX; 3], [f32::MIN; 3]];
        for (at, size, _) in PARTS {
            for far in [[0.0; 3], size] {
                let corner = std::array::from_fn(|i| (at[i] + far[i]) / 16.0);
                for (i, v) in stand(axis, corner).into_iter().enumerate() {
                    bounds[0][i] = bounds[0][i].min(v);
                    bounds[1][i] = bounds[1][i].max(v);
                }
            }
        }
        bounds
    }

    #[test]
    fn it_fills_the_block_from_side_to_side_across_its_axis() {
        assert_eq!(bounds("z"), [[0.0, 0.0, 0.125], [1.0, 1.0, 0.875]]);
        assert_eq!(bounds("x"), [[0.125, 0.0, 0.0], [0.875, 1.0, 1.0]]);
    }

    #[test]
    fn the_parts_stand_on_each_other() {
        for pair in PARTS.windows(2) {
            assert_eq!(pair[0].0[1] + pair[0].1[1], pair[1].0[1]);
        }
    }

    #[test]
    fn it_stands_across_the_view_of_who_placed_it() {
        assert_eq!([0.0, 180.0].map(axis), ["z"; 2]);
        assert_eq!([90.0, -90.0].map(axis), ["x"; 2]);
    }
}
