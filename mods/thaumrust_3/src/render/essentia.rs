//! How the crucible's fluid, the essentia in a warded jar or an alembic and the brain in a jar are drawn at a moment
//! (`TileCrucibleRenderer`, `BlockCrucibleRenderer`, `TileJarRenderer`, `ModelJar`, `ModelBrain`).

use super::devices::Cuboid;
use crate::alembic::{self, Alembic};
use crate::crucible::Crucible;
use crate::warded_jar::{CAPACITY, Jar};

const fn cuboid(sheet: [i32; 2], origin: [f32; 3], size: [f32; 3], pivot: [f32; 3]) -> Cuboid {
    Cuboid {
        sheet,
        origin,
        size,
        pivot,
    }
}

// The crucible.

/// How high the water stands, in blocks. Only a full crucible shows any.
pub fn water_height(crucible: &Crucible) -> Option<f32> {
    crucible.is_full().then(|| crucible.fluid_height())
}

/// A box in blocks (two corners) that is only the water's surface: too thin for its sides to be seen. It reaches
/// over the walls, which hide it until it runs over.
pub fn water_surface(height: f32) -> [f32; 6] {
    [0.0, height - 0.0005, 0.0, 1.0, height, 1.0]
}

// The alembic.

/// The light its essentia is drawn in wherever it stands, packed as in `liquid_light`.
pub const ALEMBIC_LIGHT: u32 = SHINE << 8;

/// The essentia in an alembic: two corners in texels of the block, and its colour. None in an empty one.
pub fn alembic_liquid(alembic: &Alembic) -> Option<([[f32; 3]; 2], u32)> {
    let (aspect, amount) = alembic.contents()?;
    let level = amount as f32 / alembic::CAPACITY as f32 * 9.0;
    let corners = [[4.4, 4.0, 4.4], [11.6, 4.0 + level, 11.6]];
    Some((corners, aspect.color()))
}

// The jar. Its model stands on the origin, y down: a half turn about x puts it upright.

pub const JAR_SHEET: [u32; 2] = [64, 32];
pub const GLASS: Cuboid = cuboid([0, 0], [-5.0, -12.0, -5.0], [10.0, 12.0, 10.0], [0.0; 3]);
pub const LID: Cuboid = cuboid(
    [0, 24],
    [-3.0, 0.0, -3.0],
    [6.0, 2.0, 6.0],
    [0.0, -14.0, 0.0],
);
/// What the brain swims in, on a sheet of the jar's size.
pub const BRINE: Cuboid = cuboid([0, 0], [-4.0, -11.0, -4.0], [8.0, 10.0, 8.0], [0.0; 3]);

/// Where the jar stands in its block. A tilted one is lifted, so that its edge stays out of the ground.
pub fn jar_at([x, z]: [f32; 2]) -> [f32; 3] {
    [0.5, 0.01 + x.abs().max(z.abs()) / 150.0, 0.5]
}

/// The essentia: two corners in texels of the upright block, and its colour. None in an empty jar.
pub fn liquid(jar: &Jar) -> Option<([[f32; 3]; 2], u32)> {
    let (aspect, amount) = jar.contents()?;
    let level = amount as f32 / CAPACITY as f32 * 10.0;
    let corners = [[4.0, 1.0, 4.0], [12.0, 1.0 + level, 12.0]];
    Some((corners, aspect.color()))
}

/// The light of essentia itself, 16 times the blocks'.
const SHINE: u32 = 200;

/// Essentia shines a little where no sky light comes in. The light is 16 times the sky's in the low byte and 16
/// times the blocks' in the next; the original compares one number with the sky's on top.
pub fn liquid_light(light: u32) -> u32 {
    let (sky, blocks) = (light & 0xFF, (light >> 8) & 0xFF);
    if sky > 0 {
        light
    } else {
        blocks.max(SHINE) << 8
    }
}

// The brain, in the jar's frame.

pub const BRAIN_SHEET: [u32; 2] = [128, 64];
pub const BRAIN: Cuboid = cuboid([0, 0], [0.0; 3], [12.0, 10.0, 16.0], [-6.0, 8.0, -8.0]);
pub const CEREBELLUM: Cuboid = cuboid([64, 0], [0.0; 3], [8.0, 3.0, 7.0], [-4.0, 18.0, 0.0]);
pub const STEM: Cuboid = cuboid([0, 32], [0.0; 3], [2.0, 6.0, 2.0], [-1.0, 18.0, -2.0]);
/// Radians about x.
pub const STEM_TURN: f32 = 0.408_964_7;
pub const BRAIN_SCALE: f32 = 0.4;

/// How far the brain is moved along y (down) at a time in ticks: it bobs by 0.06.
pub fn brain_shift(ticks: f64) -> f32 {
    (ticks / 14.0).sin() as f32 * 0.03 + 0.03 - 0.8
}

/// Degrees about y for a brain that looks to `turn` (radians).
pub fn brain_turn(turn: f32) -> f32 {
    turn.to_degrees() - 90.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn full_crucible(aspects: i32) -> Crucible {
        let mut crucible = Crucible::default();
        assert!(crucible.pour_bucket());
        crucible.set_aspect(Aspect::Fire, aspects);
        crucible
    }

    /// The lowest and highest point of an upright part of the jar, in texels above its foot.
    fn heights(part: Cuboid) -> [f32; 2] {
        let top = part.pivot[1] + part.origin[1];
        [-(top + part.size[1]), -top]
    }

    #[test]
    fn only_a_full_crucible_shows_water() {
        let mut dry = Crucible::default();
        assert_eq!(water_height(&dry), None);
        dry.set_aspect(Aspect::Fire, 100);
        assert_eq!(water_height(&dry), None);
        let height = |aspects| water_height(&full_crucible(aspects)).unwrap_or_default();
        assert!(near(height(0), 0.7));
        assert!(near(height(250), 0.85));
    }

    #[test]
    fn water_that_runs_over_covers_the_rim() {
        let height = water_height(&full_crucible(501)).unwrap_or_default();
        assert!(height > 1.0);
        let [x0, y0, z0, x1, y1, z1] = water_surface(height);
        assert_eq!([x0, z0, x1, z1], [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(y1, height);
        assert!(y0 > 1.0 && y0 < y1, "no side of it is in the walls");
    }

    #[test]
    fn essentia_rises_with_the_amount_in_its_colour() {
        assert_eq!(liquid(&Jar::default()), None);
        for (amount, top) in [(8, 2.25), (32, 6.0), (64, 11.0)] {
            let jar = Jar::holding(Aspect::Fire, amount);
            let corners = [[4.0, 1.0, 4.0], [12.0, top, 12.0]];
            assert_eq!(liquid(&jar), Some((corners, 0xFF_5A01)), "{amount}");
        }
        let water = liquid(&Jar::holding(Aspect::Water, 1));
        assert_eq!(water.map(|(_, colour)| colour), Some(Aspect::Water.color()));
    }

    #[test]
    fn essentia_in_an_alembic_rises_inside_its_walls() {
        assert_eq!(alembic_liquid(&Alembic::default()), None);
        for (amount, top) in [(1, 4.5625), (8, 8.5), (16, 13.0)] {
            let alembic = Alembic::holding(Aspect::Fire, amount);
            let corners = [[4.4, 4.0, 4.4], [11.6, top, 11.6]];
            assert_eq!(
                alembic_liquid(&alembic),
                Some((corners, 0xFF_5A01)),
                "{amount}"
            );
        }
    }

    #[test]
    fn essentia_is_bright_without_the_sky() {
        let lit = |sky: u32, blocks: u32| sky << 4 | blocks << 12;
        assert_eq!(liquid_light(lit(0, 9)), 200 << 8);
        assert_eq!(liquid_light(lit(0, 15)), lit(0, 15));
        assert_eq!(liquid_light(lit(4, 9)), lit(4, 9));
    }

    #[test]
    fn the_jar_with_its_lid_is_as_high_as_what_one_bumps_into() {
        assert_eq!(heights(GLASS), [0.0, 12.0]);
        assert_eq!(heights(LID), [12.0, 14.0]);
        for json in [
            include_str!("../../content/data/thaumrust_3/horizon/block/warded_jar.json"),
            include_str!("../../content/data/thaumrust_3/horizon/block/brain_in_a_jar.json"),
        ] {
            let block: serde_json::Value = serde_json::from_str(json).unwrap();
            let boxes = &block["collision_shapes"]["default"];
            assert_eq!(boxes[0][4], heights(LID)[1] / 16.0);
            assert_eq!(block["shapes"]["default"][0][4], heights(GLASS)[1] / 16.0);
        }
    }

    #[test]
    fn a_tilted_jar_is_lifted_by_its_larger_tilt() {
        assert_eq!(jar_at([0.0; 2]), [0.5, 0.01, 0.5]);
        assert!(near(jar_at([-5.0, 3.0])[1], 0.01 + 5.0 / 150.0));
        assert!(near(jar_at([1.0, -3.0])[1], 0.03));
    }

    #[test]
    fn the_brain_bobs_inside_the_glass() {
        let quarter = 14.0 * std::f64::consts::FRAC_PI_2;
        assert!(near(brain_shift(0.0), -0.77));
        assert!(near(brain_shift(quarter), -0.74));
        assert!(near(brain_shift(3.0 * quarter), -0.8));
        let place = |y: f32, ticks| -(y * BRAIN_SCALE / 16.0 + brain_shift(ticks)) * 16.0;
        let top = place(BRAIN.pivot[1], 3.0 * quarter);
        let foot = place(STEM.pivot[1] + STEM.size[1], quarter);
        assert!(top < 12.0 && foot > 0.0, "{foot} to {top}");
    }

    #[test]
    fn the_brain_turns_with_its_look() {
        assert!(near(brain_turn(0.0), -90.0));
        assert!(near(brain_turn(std::f32::consts::PI), 90.0));
    }
}
