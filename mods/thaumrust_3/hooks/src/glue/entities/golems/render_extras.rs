//! What a golem carries, held out before it (`RenderGolemBase#renderCarriedItems` and `#renderItem`).
//! `render` draws the golem, its accessories among its pieces, and calls [`draw`] under the model's pose.

use mod_api::*;
use tc::warded_jar::FILLED;

/// How the original holds a stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// A block, tilted towards the one who looks.
    Block,
    /// An item as the picture it is.
    Flat,
    /// A jar with essentia: an item to the original, but with a body, so it is held further out.
    Jar,
}

/// Blocks of this mod that are pictures in the hand: they have no renderer that says otherwise.
const PICTURES: [&str; 7] = [
    "arcane_door",
    "cinderpearl",
    "greatwood_sapling",
    "magic_mirror",
    "nitor",
    "shimmerleaf",
    "silverwood_sapling",
];

/// How a block is held, by its id. None when its look must tell.
fn known(id: &str) -> Option<Hold> {
    match id.split_once(':')? {
        ("thaumrust_3", path) if PICTURES.contains(&path) => Some(Hold::Flat),
        // Each is held as a block, however thin: candles, markers, crystals.
        ("thaumrust_3", _) => Some(Hold::Block),
        // Drawn by code: their models have no faces to go by.
        ("minecraft", path) if path.ends_with("chest") || path.ends_with("shulker_box") => {
            Some(Hold::Block)
        }
        _ => None,
    }
}

pub fn hold(host: &dyn ClientHost, stack: &ItemStack) -> Hold {
    let id = stack.item().id(host);
    if id == FILLED {
        return Hold::Jar;
    }
    let Some(block) = host.item_block(stack.item()) else {
        return Hold::Flat;
    };
    known(&id).unwrap_or_else(|| {
        if looks_solid(host, block) {
            Hold::Block
        } else {
            Hold::Flat
        }
    })
}

fn looks_solid(host: &dyn ClientHost, block: BlockKey) -> bool {
    let states = host.block_states();
    let state = states
        .states_of(block)
        .and_then(|states| states.iter().next());
    let Some(state) = state else {
        return false;
    };
    let sprites = host.block_sprites(&[state]).into_iter().next().flatten();
    sprites.is_some_and(|sprites| {
        let [_, up, around @ ..] = &sprites.sides;
        let top = up.iter().map(|face| face.rect);
        has_body(top, around.iter().any(|faces| !faces.is_empty()))
    })
}

/// A torch's top is too narrow, a rail or a ladder lacks sides or top.
fn has_body(mut top: impl Iterator<Item = [f32; 4]>, sides: bool) -> bool {
    sides && top.any(|[a0, b0, a1, b1]| (a1 - a0).abs().min((b1 - b0).abs()) >= 0.25)
}

#[derive(Clone, Copy)]
enum Step {
    Move([f32; 3]),
    /// About an axis, in degrees.
    Turn([f32; 3], f32),
    Grow(f32),
}

/// From the model's pose to the middle of what is drawn, in blocks before the model's scale, y down.
fn steps(hold: Hold) -> Vec<Step> {
    use Step::{Grow, Move, Turn};
    let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let away = match hold {
        Hold::Block => {
            return vec![Move([0.0, 2.5, -1.25]), Turn(x, 200.0), Turn(y, 45.0)];
        }
        Hold::Flat => -1.25,
        Hold::Jar => -1.8,
    };
    let mut steps = vec![
        Move([-0.5, 2.5, away]),
        Turn(x, 180.0),
        Turn(y, 180.0),
        Turn(z, 25.0),
        Turn(y, -50.0),
        // The game's own hold of an item, from here on.
        Move([0.0, -0.3, 0.0]),
        Grow(1.5),
        Turn(y, 50.0),
        Turn(z, -25.0),
    ];
    // The original's corner is at (-0.9375, -0.0625, 0); ours is drawn about its middle.
    if hold == Hold::Jar {
        steps.push(Move([-0.4375, 0.4375, 0.5]));
    } else {
        // Its picture faces -z.
        steps.extend([Move([-0.4375, 0.4375, -0.03125]), Turn(y, 180.0)]);
    }
    steps
}

pub fn draw(draw: &mut dyn BlockEntityDrawContext, stack: &ItemStack, hold: Hold, seed: i32) {
    draw.push();
    for step in steps(hold) {
        match step {
            Step::Move(by) => draw.translate(by),
            Step::Turn(axis, degrees) => draw.rotate_about(axis, degrees, [0.0; 3]),
            Step::Grow(by) => draw.scale([by; 3]),
        }
    }
    draw.item(stack, ItemDisplayContext::None, None, seed);
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a point of the drawn stack comes to be in the model.
    fn put(hold: Hold, point: [f32; 3]) -> [f32; 3] {
        steps(hold).into_iter().rev().fold(point, |at, step| {
            let [x, y, z] = at;
            match step {
                Step::Move(by) => std::array::from_fn(|i| at[i] + by[i]),
                Step::Grow(by) => at.map(|at| at * by),
                Step::Turn(axis, degrees) => {
                    let (sin, cos) = degrees.to_radians().sin_cos();
                    if axis[0] > 0.5 {
                        [x, y * cos - z * sin, y * sin + z * cos]
                    } else if axis[1] > 0.5 {
                        [x * cos + z * sin, y, z * cos - x * sin]
                    } else {
                        [x * cos - y * sin, x * sin + y * cos, z]
                    }
                }
            }
        })
    }

    #[test]
    fn a_load_is_upright_in_the_middle_before_the_body() {
        for hold in [Hold::Block, Hold::Flat, Hold::Jar] {
            let middle = put(hold, [0.0; 3]);
            assert!(middle[0].abs() < 0.05, "{hold:?} is at {middle:?}");
            // The body's front is 6 texels before the middle, its top 28 texels down, the soles 60.
            assert!(middle[2] < -6.0 / 16.0, "{hold:?} is at {middle:?}");
            assert!(
                (1.75..3.75).contains(&middle[1]),
                "{hold:?} is at {middle:?}"
            );
            // Down is positive in a model.
            let top = put(hold, [0.0, 0.5, 0.0]);
            assert!(top[1] < middle[1] - 0.4, "{hold:?} stands on its head");
        }
    }

    #[test]
    fn a_jar_and_a_picture_are_as_far_out_as_in_the_original() {
        let jar = put(Hold::Jar, [0.0; 3]);
        assert!((jar[2] + 1.05).abs() < 1e-4, "{jar:?}");
        let flat = put(Hold::Flat, [0.0; 3]);
        assert!((flat[2] + 1.296_875).abs() < 1e-4, "{flat:?}");
    }

    #[test]
    fn the_mods_blocks_are_held_as_blocks_and_its_plants_flat() {
        for id in ["tallow_candle", "red_marker", "hungry_chest", "warded_jar"] {
            assert_eq!(known(&format!("thaumrust_3:{id}")), Some(Hold::Block));
        }
        for id in PICTURES {
            assert_eq!(known(&format!("thaumrust_3:{id}")), Some(Hold::Flat));
        }
        assert_eq!(known("minecraft:trapped_chest"), Some(Hold::Block));
        assert_eq!(known("minecraft:torch"), None);
        assert_eq!(known("other:chest"), None);
    }

    #[test]
    fn torches_and_rails_are_carried_flat() {
        let whole = || std::iter::once([0.0, 0.0, 1.0, 1.0]);
        assert!(has_body(whole(), true));
        assert!(!has_body(whole(), false));
        let torch = std::iter::once([0.4375, 0.4375, 0.5625, 0.5625]);
        assert!(!has_body(torch, true));
        assert!(!has_body(std::iter::empty(), true));
    }
}
