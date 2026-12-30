//! What the Thaumometer and the research notes share in first person: held up in both hands like a map
//! (`HandheldItemRenderer#renderItem`).
//!
//! The pose is the map's, as the spec says. The Java adds 0.6 blocks upwards to it (line 55). That is left out:
//! it would put the item mostly above the view, and the game's code it was meant to undo is not at hand.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use mod_api::{BlockEntityDrawContext, ClientHost, Hand, ItemKey, ModelPart, RenderHandEvent};
use tc::client::needle::{FULL_TILT, map_tilt};

const ORIGIN: [f32; 3] = [0.0; 3];
const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];

/// Draws `content` in place of the held item when the main hand holds `item`. The original knew one hand: in the
/// off hand the item stays a flat one. True when it drew: the item's own model is then to be left out.
///
/// `content` gets the tilt of the map (0 to 1) and a square from 0 to 2: x to the right, y down, and the player
/// looking from the side of negative z. What it does to the pose is undone after it.
pub fn in_both_hands(
    host: &dyn ClientHost,
    event: &mut RenderHandEvent<'_, '_>,
    item: ItemKey,
    content: impl FnOnce(&mut dyn BlockEntityDrawContext, f32),
) -> bool {
    let render = &*event.render;
    let held = render.stack.is_some_and(|stack| stack.item() == item);
    if !held || render.hand != Hand::Main {
        return false;
    }
    let tilt = map_tilt(render.interpolated_pitch);
    let swing = Swing::new(render.swing);
    let equip = render.equip;
    let draw = &mut *event.draw;

    draw.push();
    draw.translate(swing.shift);
    draw.translate([0.0, 0.04 - equip * 1.2 - tilt * 0.5, -0.72]);
    draw.rotate_about(Y, 90.0, ORIGIN);
    draw.rotate_about(Z, tilt * FULL_TILT, ORIGIN);
    arms(host, draw);
    draw.rotate_about(Y, swing.late * -20.0, ORIGIN);
    draw.rotate_about(Z, swing.early * -20.0, ORIGIN);
    draw.rotate_about(X, swing.early * -80.0, ORIGIN);
    draw.scale([0.38; 3]);
    draw.rotate_about(Y, 90.0, ORIGIN);
    draw.rotate_about(Z, 180.0, ORIGIN);
    draw.translate([-1.0, -1.0, 0.0]);
    content(draw, tilt);
    draw.pop();
    true
}

/// Where a swing has the hands.
#[derive(Debug, PartialEq)]
struct Swing {
    shift: [f32; 3],
    /// Highest early in the swing.
    early: f32,
    /// Highest late in the swing.
    late: f32,
}

impl Swing {
    fn new(progress: f32) -> Self {
        let root = progress.sqrt();
        let early = (root * PI).sin();
        Self {
            shift: [
                early * -0.4,
                (root * TAU).sin() * 0.2,
                (progress * PI).sin() * -0.2,
            ],
            early,
            late: (progress * progress * PI).sin(),
        }
    }
}

/// The player's arms, one at each side. The original drew the right arm twice.
fn arms(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext) {
    static WIDE: OnceLock<Option<ModelPart>> = OnceLock::new();
    static SLIM: OnceLock<Option<ModelPart>> = OnceLock::new();
    let Some((skin, slim)) = host.local_player_arm_skin() else {
        return;
    };
    let (kept, layer) = if slim {
        (&SLIM, "minecraft:player_slim#main")
    } else {
        (&WIDE, "minecraft:player#main")
    };
    let Some(arm) = kept.get_or_init(|| right_arm(host, layer)) else {
        return;
    };
    for side in [-1.0, 1.0] {
        draw.push();
        draw.translate([0.0, -0.6, 1.1 * side]);
        draw.rotate_about(X, -45.0 * side, ORIGIN);
        draw.rotate_about(Z, 59.0 - 90.0, ORIGIN);
        draw.rotate_about(Y, -65.0 * side, ORIGIN);
        draw.model_part(arm, skin, 0xFF_FFFF);
        draw.pop();
    }
}

/// The arm at rest, a tenth of a radian outwards.
fn right_arm(host: &dyn ClientHost, layer: &str) -> Option<ModelPart> {
    let mut arm = host.bake_layer(layer)?.get_child("right_arm")?.clone();
    arm.z_rot = 0.1;
    Some(arm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_are_still_before_and_after_a_swing() {
        for progress in [0.0, 1.0] {
            let swing = Swing::new(progress);
            let all = [swing.early, swing.late].into_iter().chain(swing.shift);
            assert!(all.into_iter().all(|v| v.abs() < 1e-5), "{progress}");
        }
    }

    #[test]
    fn a_swing_goes_in_and_to_the_left() {
        let swing = Swing::new(0.25);
        assert!((swing.early - 1.0).abs() < 1e-5);
        assert!((swing.shift[0] + 0.4).abs() < 1e-5);
        assert!(swing.shift[1].abs() < 1e-5);
        assert!(swing.shift[2] < -0.14);
        assert!(swing.late < 0.2);
    }
}
