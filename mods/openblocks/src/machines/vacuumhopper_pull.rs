//! How the vacuum hopper pulls what lies around it (`TileEntityVacuumHopper#updateEntity`).

/// How far around its block it looks.
pub const AROUND: f64 = 3.0;
/// Nearer than this, from middle to middle, a thing is taken.
const TAKES: f64 = 1.1;
const FADES: f64 = 15.0;
/// Sideways and up or down.
const STRENGTH: [f64; 3] = [0.05, 0.2, 0.05];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// It is there.
    Take,
    /// What its speed gains.
    Push([f64; 3]),
    Nothing,
}

/// The box it looks in.
pub fn field(pos: [i32; 3]) -> [[f64; 3]; 2] {
    [
        pos.map(|c| f64::from(c) - AROUND),
        pos.map(|c| f64::from(c) + 1.0 + AROUND),
    ]
}

/// What happens to a thing with its middle at `at`.
pub fn pull(pos: [i32; 3], at: [f64; 3]) -> Pull {
    let way: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i]) + 0.5 - at[i]);
    let distance = way.iter().map(|v| v * v).sum::<f64>().sqrt();
    if distance < TAKES {
        return Pull::Take;
    }
    let near = 1.0 - distance / FADES;
    // A place that is no number fails this, too.
    if near > 0.0 {
        let strength = near * near;
        Pull::Push(std::array::from_fn(|i| {
            way[i] / distance * strength * STRENGTH[i]
        }))
    } else {
        Pull::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(distance: f64) -> Pull {
        pull([4, 5, -6], [4.5 + distance, 5.5, -5.5])
    }

    #[test]
    fn a_thing_is_taken_nearer_than_one_and_a_tenth() {
        assert_eq!(at(0.0), Pull::Take);
        assert_eq!(at(1.0999), Pull::Take);
        assert!(matches!(at(1.1001), Pull::Push(_)));
    }

    #[test]
    fn the_pull_fades_to_nothing_at_fifteen() {
        let sideways = |distance| match at(distance) {
            Pull::Push([x, y, z]) => {
                assert_eq!([y, z], [0.0, 0.0]);
                x
            }
            other => panic!("{other:?}"),
        };
        assert!((sideways(3.0) - -0.032).abs() < 1.0e-12);
        assert!((sideways(1.5) - -0.0405).abs() < 1.0e-12);
        assert!(sideways(14.99) < 0.0);
        assert_eq!(at(15.0), Pull::Nothing);
        assert_eq!(at(40.0), Pull::Nothing);
        assert_eq!(at(f64::NAN), Pull::Nothing);
    }

    #[test]
    fn it_lifts_four_times_as_strongly() {
        let Pull::Push([x, y, z]) = pull([0; 3], [0.5, -2.5, 0.5]) else {
            panic!("it is not pulled");
        };
        assert_eq!([x, z], [0.0, 0.0]);
        assert!((y - 0.128).abs() < 1.0e-12);
    }

    #[test]
    fn it_looks_three_blocks_around_its_own() {
        assert_eq!(field([1, 2, 3]), [[-2.0, -1.0, 0.0], [5.0, 6.0, 7.0]]);
    }
}
