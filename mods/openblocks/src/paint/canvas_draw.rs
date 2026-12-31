use rekkit_core::side::Direction;

use super::covered;
use super::layers::{Stencil, WHITE};

const BEFORE: f32 = 0.001;
const SECTION: f32 = 16.0;

pub type Quad = ([[f32; 3]; 4], [[f32; 2]; 4]);

fn corners(side: Direction) -> [[f32; 3]; 4] {
    let corners: [[u8; 3]; 4] = match side {
        Direction::Down => [[1, 0, 0], [1, 0, 1], [0, 0, 1], [0, 0, 0]],
        Direction::Up => [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]],
        Direction::North => [[1, 1, 0], [1, 0, 0], [0, 0, 0], [0, 1, 0]],
        Direction::South => [[0, 1, 1], [0, 0, 1], [1, 0, 1], [1, 1, 1]],
        Direction::West => [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]],
        Direction::East => [[1, 1, 1], [1, 0, 1], [1, 0, 0], [1, 1, 0]],
    };
    corners.map(|corner| corner.map(f32::from))
}

pub fn layer(at: [i32; 3], side: Direction, turns: u8) -> Quad {
    let out = side.offset();
    let corners = corners(side).map(|corner| {
        let place = |axis: usize| {
            let place = at[axis] as f32 + corner[axis] + out[axis] as f32 * BEFORE;
            place.clamp(0.0, SECTION)
        };
        [0, 1, 2].map(place)
    });
    let places = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]].map(|place| {
        let [u, v] = (0..turns).fold(place, |[u, v], _| [v, 1.0 - u]);
        if side == Direction::Down {
            [1.0 - u, v]
        } else {
            [u, v]
        }
    });
    (corners, places)
}

pub fn shaded(colour: u32, shade: f32) -> u32 {
    let part = |by: u32| ((colour >> by & 0xFF) as f32 * shade).round() as u32 & 0xFF;
    0xFF00_0000 | part(16) << 16 | part(8) << 8 | part(0)
}

pub const BARE: &str = "openblocks:block/canvas";
pub const GLASS: &str = "openblocks:block/canvasglass";
pub const HOLLOW: (&str, [f32; 4]) = ("openblocks:block/stencil_corner2", [0.6, 0.6, 0.9, 0.9]);

pub fn sprites() -> Vec<&'static str> {
    let mut sprites = covered::sprites();
    sprites.extend([BARE, GLASS]);
    sprites.extend(Stencil::ALL.map(Stencil::paint_sprite));
    sprites.extend(Stencil::ALL.map(Stencil::cover_sprite));
    sprites
}

pub fn tint(colour: u32) -> u32 {
    0xFF00_0000 | colour & WHITE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(side: Direction, turns: u8, corner: [f32; 3]) -> [f32; 2] {
        let (corners, places) = layer([1, 1, 1], side, turns);
        let near = |at: &[f32; 3]| (0..3).all(|i| (at[i] - 1.0 - corner[i]).abs() < 0.01);
        places[corners.iter().position(near).expect("a corner of the side")]
    }

    #[test]
    fn a_layer_turns_clockwise_by_quarters() {
        let turned = |side, corner| [0, 1, 2, 3].map(|turns| shown(side, turns, corner));
        let upper_left = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        for (side, corner) in [
            (Direction::North, [1.0, 1.0, 0.0]),
            (Direction::South, [0.0, 1.0, 1.0]),
            (Direction::West, [0.0, 1.0, 0.0]),
            (Direction::East, [1.0, 1.0, 1.0]),
            (Direction::Up, [0.0, 1.0, 0.0]),
        ] {
            assert_eq!(turned(side, corner), upper_left, "{side:?}");
        }
        let below = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert_eq!(turned(Direction::Down, [0.0; 3]), below);
    }

    #[test]
    fn a_layer_looks_outwards_and_lies_just_before_its_side() {
        for side in Direction::ALL {
            let ([a, b, c, _], _) = layer([3, 3, 3], side, 0);
            let [one, other] = [b, c].map(|p| [0, 1, 2].map(|i| p[i] - a[i]));
            let normal = [
                one[1] * other[2] - one[2] * other[1],
                one[2] * other[0] - one[0] * other[2],
                one[0] * other[1] - one[1] * other[0],
            ];
            for (axis, out) in side.offset().into_iter().enumerate() {
                assert!((normal[axis] - out as f32).abs() < 0.01, "{side:?}");
                if out != 0 {
                    let place = 3.0 + (out + 1) as f32 / 2.0 + out as f32 * BEFORE;
                    assert!((a[axis] - place).abs() < 1e-5, "{side:?}");
                }
            }
        }
    }

    #[test]
    fn a_layer_stays_in_its_section() {
        for (at, side) in [
            ([-1, 0, 15], Direction::East),
            ([16, 0, 0], Direction::West),
            ([0, 15, 0], Direction::Up),
            ([0, 0, 0], Direction::Down),
        ] {
            let (corners, _) = layer(at, side, 0);
            let inside = |v: &f32| (0.0..=SECTION).contains(v);
            assert!(corners.iter().flatten().all(inside), "{at:?}");
        }
    }

    #[test]
    fn the_game_knows_every_sprite_that_is_drawn() {
        let sprites = sprites();
        for sprite in [BARE, GLASS, HOLLOW.0, Stencil::Heart.cover_sprite()] {
            let times = sprites.iter().filter(|one| **one == sprite).count();
            assert_eq!(times, 1, "{sprite}");
        }
    }

    #[test]
    fn a_colour_is_darkened_in_all_its_parts() {
        assert_eq!(shaded(0xFF_8000, 0.5), 0xFF80_4000);
        assert_eq!(shaded(WHITE, 1.0), 0xFFFF_FFFF);
        assert_eq!(tint(0x12_3456), 0xFF12_3456);
    }
}
