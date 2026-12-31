//! The sprinkler's model (`ModelSprinkler`) and its spray (`TileEntitySprinkler.sprayParticles`).
//! Boxes count in pixels from the middle of the block's top, y down.

/// A box: its low corner, its size and where it is on the texture.
pub type Part = ([f32; 3], [f32; 3], [f32; 2]);

/// The rails and the ends.
pub const FRAME: [Part; 4] = [
    ([-2.5, 14.0, -6.0], [1.0, 1.0, 12.0], [26.0, 0.0]),
    ([1.5, 14.0, -6.0], [1.0, 1.0, 12.0], [25.0, 0.0]),
    ([-3.0, 13.0, -7.0], [6.0, 3.0, 1.0], [0.0, 26.0]),
    ([-3.0, 13.0, 6.0], [6.0, 3.0, 1.0], [0.0, 26.0]),
];
/// The pipe with the holes, from the line it swings about, which lies `HINGE` pixels down.
pub const PIPE: Part = ([-0.5, -2.3, -6.0], [1.0, 1.0, 12.0], [0.0, 0.0]);
pub const HINGE: f32 = 15.5;
/// How far the pipe leans at most, in degrees.
const LEANS: f32 = 30.0;
/// A drop's speed upwards.
const UP: f64 = 0.35;
/// How far drops leave the pipe's plane, in degrees.
const SCATTER: f64 = 25.0;

/// Where the pipe is on its way, from -1 to 1, `ticks` after the sprinkler was made.
pub fn swing(ticks: i64) -> f32 {
    // A full turn is some 314 ticks; whole turns are left out while they still can be exactly.
    let turn = std::f64::consts::TAU / 0.02;
    (((ticks as f64) % turn) * 0.02).sin() as f32
}

/// A point of the pipe, in blocks from its hinge: where it is in the model.
pub fn lean(swing: f32, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let (sin, cos) = (LEANS * swing).to_radians().sin_cos();
    [x * cos - y * sin, x * sin + y * cos + HINGE / 16.0, z]
}

/// How often drops come, and how far apart along the pipe, by the player's particle option: 0
/// all, 1 fewer, 2 as few as can be.
fn density(setting: u8) -> Option<(i64, f64)> {
    match setting {
        0 => Some((1, 0.2)),
        // Every fifth in the original. The engine leaves a third of these out by itself.
        1 => Some((3, 0.25)),
        2 => Some((20, 0.5)),
        _ => None,
    }
}

/// A drop: where it leaves, in blocks from the block's low corner, and its speed.
pub type Drop = ([f64; 3], [f64; 3]);

/// The drops of tick `ticks`; `roll` draws from 0 up to 1.
pub fn drops(axis: &str, ticks: i64, setting: u8, mut roll: impl FnMut() -> f64) -> Vec<Drop> {
    let Some((every, apart)) = density(setting) else {
        return Vec::new();
    };
    if ticks.rem_euclid(every) != 0 {
        return Vec::new();
    }
    // The way along the pipe, `Orientation.north()`.
    let [east, south] = match axis {
        "x" => [-1.0, 0.0],
        _ => [0.0, -1.0],
    };
    let forward = (f64::from(swing(ticks)) * 25.0).to_radians().sin();
    let mut drops = Vec::new();
    let mut hole = -0.5;
    while hole <= 0.5 {
        let side = (SCATTER.to_radians() * (roll() - 0.5)).sin();
        drops.push((
            [0.5 + hole * 0.6 * east, 0.2, 0.5 + hole * 0.6 * south],
            [
                forward * south / -2.0 + side * east,
                UP,
                forward * east / 2.0 + side * south,
            ],
        ));
        hole += apart;
    }
    drops
}

#[cfg(test)]
mod tests {
    use super::super::autoanvil_render::stand;
    use super::*;

    #[test]
    fn swings_once_in_some_314_ticks() {
        assert_eq!(swing(0), 0.0);
        assert!(swing(78) > 0.999 && swing(236) < -0.999);
        assert!(swing(314).abs() < 0.01);
        assert!((swing(314_159_265) - swing(0)).abs() < 0.02);
    }

    #[test]
    fn the_drops_go_where_the_pipe_leans() {
        // The pipe's top, seen from its hinge.
        let top = [0.0, -2.3 / 16.0, 0.0];
        for axis in ["x", "z"] {
            for ticks in [40, 200] {
                let at = stand(axis, lean(swing(ticks), top));
                let (_, speed) = drops(axis, ticks, 0, || 0.5)[0];
                let across = if axis == "x" { 2 } else { 0 };
                let leans = f64::from(at[across]) - 0.5;
                assert!(leans.abs() > 0.01 && leans.signum() == speed[across].signum());
                assert_eq!(speed[2 - across], 0.0);
            }
        }
    }

    #[test]
    fn the_holes_lie_along_the_pipe() {
        let places = |axis, setting| {
            let drops = drops(axis, 0, setting, || 0.5);
            drops.into_iter().map(|(at, _)| at).collect::<Vec<_>>()
        };
        assert_eq!(places("x", 0).len(), 6);
        assert_eq!(places("x", 1).len(), 5);
        assert_eq!(
            places("z", 2),
            [[0.5, 0.2, 0.8], [0.5, 0.2, 0.5], [0.5, 0.2, 0.2]]
        );
        assert!(places("x", 0).iter().all(|at| at[2] == 0.5));
        assert!(places("x", 3).is_empty());
    }

    #[test]
    fn the_option_makes_them_fewer() {
        let ticks = |setting| {
            let count = |&t: &i64| !drops("x", t, setting, || 0.5).is_empty();
            (0..60).filter(count).count()
        };
        assert_eq!([0, 1, 2, 3].map(ticks), [60, 20, 3, 0]);
    }
}
