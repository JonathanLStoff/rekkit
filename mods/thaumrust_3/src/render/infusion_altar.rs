//! The look of the infusion altar: the wand that floats over its middle (`TileInfusionWorkbenchRenderer`), and the
//! motes that stream to it from the sources in use (the client's half of `TileInfusionWorkbench#g`).

use super::devices::WAND_SCALE;
use crate::infusion_altar::sources::{Source, Sources};

/// A source in use sends a mote in one of so many client ticks.
pub const ONE_IN: i32 = 10;

/// What the wand reaches as it turns, from the north-west part's lower corner: min, then max.
pub const BOUNDS: [f32; 6] = [0.0, 0.0, 0.0, 1.5, 1.5, 1.5];

/// The corner of the wand's picture it turns about, from the north-west part's lower corner; it bobs up from there.
const CORNER: [f32; 3] = [0.625, 1.1, 0.625];

/// How the wand hangs at a moment: turned by `tilt` degrees about the x axis at `corner`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hang {
    pub corner: [f32; 3],
    pub tilt: f32,
}

/// The middle of the wand from its corner, before the tilt: its picture stands up and faces north.
pub const MIDDLE: [f32; 3] = [
    WAND_SCALE[0] / 2.0,
    WAND_SCALE[1] / 2.0,
    // An item of the engine is a sixteenth thick.
    -WAND_SCALE[2] / 32.0,
];

/// The wand at `time` in ticks: it bobs 0.06 of a block and leans from 85 to 95 degrees.
pub fn hang(time: f64) -> Hang {
    let wave = |slowness: f64| (time / slowness).sin() as f32;
    let [x, y, z] = CORNER;
    Hang {
        corner: [x, y + wave(14.0) * 0.03 + 0.03, z],
        tilt: 85.0 + (wave(10.0) * 0.5 + 0.5) * 10.0,
    }
}

/// The source that sends motes for one noted as in use: the best of its aspect now. None once that holds less than
/// when it was noted, as in the original.
pub fn flowing<'a>(noted: &Source, now: &'a Sources) -> Option<&'a Source> {
    now.get(noted.aspect)
        .filter(|source| source.amount >= noted.amount)
}

/// Where a mote starts, by three draws of 0 to 1: in the upper half of the source.
pub fn start(source: [i32; 3], [x, y, z]: [f32; 3]) -> [f64; 3] {
    let off = [0.1 + x * 0.8, 0.5 + y * 0.5, 0.1 + z * 0.8];
    std::array::from_fn(|i| f64::from(source[i]) + f64::from(off[i]))
}

/// Where a mote ends, by four draws of 0 to 1: on the altar's top, mostly near its middle.
pub fn end(altar: [i32; 3], [east, west, south, north]: [f32; 4]) -> [f64; 3] {
    let off = [1.0 + east - west, 1.0, 1.0 + south - north];
    std::array::from_fn(|i| f64::from(altar[i]) + f64::from(off[i]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_wand_bobs_and_leans_as_the_original() {
        let still = hang(0.0);
        assert!(near(still.corner[1], 1.13) && near(still.tilt, 90.0));
        let highest = hang(14.0 * std::f64::consts::FRAC_PI_2);
        assert!(near(highest.corner[1], 1.16));
        let furthest = hang(10.0 * std::f64::consts::FRAC_PI_2);
        assert!(near(furthest.tilt, 95.0));
        for time in 0..500 {
            let Hang { corner, tilt } = hang(f64::from(time));
            assert!((1.0999..=1.1601).contains(&corner[1]), "{corner:?}");
            assert!((84.999..=95.001).contains(&tilt), "{tilt}");
        }
    }

    #[test]
    fn the_wand_hangs_over_the_middle_of_the_four_parts_and_inside_its_bounds() {
        for time in 0..500 {
            let Hang { corner, tilt } = hang(f64::from(time));
            let (sin, cos) = tilt.to_radians().sin_cos();
            // A place on the upright wand, from its corner, tilted about the x axis.
            let turned = |[x, y, z]: [f32; 3]| {
                let [cx, cy, cz] = corner;
                [cx + x, cy + y * cos - z * sin, cz + y * sin + z * cos]
            };
            let [x, _, z] = turned(MIDDLE);
            assert!(near(x, 1.0));
            assert!((z - 1.0).abs() < 0.01, "{z}");
            let [wide, long, thick] = MIDDLE.map(|half| half * 2.0);
            for at in [
                [0.0; 3],
                [wide, long, thick],
                [0.0, long, 0.0],
                [wide, 0.0, thick],
            ] {
                let at = turned(at);
                for i in 0..3 {
                    assert!(BOUNDS[i] < at[i] && at[i] < BOUNDS[i + 3], "{at:?}");
                }
                assert!(at[1] > 1.0, "it never dips into the altar: {at:?}");
            }
        }
    }

    #[test]
    fn a_source_sends_motes_while_it_holds_what_it_did() {
        let held = |pos, amount| {
            let mut sources = Sources::default();
            sources.offer(pos, &[(Aspect::Motion, amount)].into_iter().collect());
            sources
        };
        let noted = *held([4; 3], 20).get(Aspect::Motion).unwrap();
        let from = |now: &Sources| flowing(&noted, now).map(|source| source.pos);
        assert_eq!(from(&held([4; 3], 20)), Some([4; 3]));
        assert_eq!(from(&held([4; 3], 19)), None);
        assert_eq!(from(&held([7; 3], 30)), Some([7; 3]), "a fuller one");
        assert_eq!(from(&Sources::default()), None);
    }

    #[test]
    fn motes_go_from_the_upper_half_of_a_source_to_the_altars_top() {
        let source = [-3, 60, 8];
        for draw in [0.0, 1.0] {
            let [x, y, z] = start(source, [draw; 3]);
            assert!((-2.9001..=-2.0999).contains(&x) && (8.0999..=8.9001).contains(&z));
            assert_eq!(y, 60.5 + f64::from(draw) * 0.5);
        }
        assert_eq!(end([10, 64, 10], [0.5; 4]), [11.0, 65.0, 11.0]);
        assert_eq!(end([10, 64, 10], [1.0, 0.0, 0.0, 1.0]), [12.0, 65.0, 10.0]);
    }
}
