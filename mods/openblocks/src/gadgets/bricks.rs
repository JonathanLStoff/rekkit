const MOST: i32 = 16;

pub fn dropped(bricks: i32) -> usize {
    usize::try_from(bricks.min(MOST)).unwrap_or(0)
}

pub fn scared(creative: bool, bricks: i32) -> Option<i32> {
    match bricks {
        _ if creative => Some(bricks),
        1.. => Some(bricks - 1),
        _ => None,
    }
}

pub fn path(yaw: f32) -> ([f64; 3], [f64; 3]) {
    let behind = f64::from(yaw).to_radians() - std::f64::consts::FRAC_PI_2;
    let (z, x) = behind.sin_cos();
    ([0.75 * x, 0.5, 0.75 * z], [0.5 * x, 0.2, 0.5 * z])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_most_sixteen_come_out() {
        assert_eq!([-1, 0, 2, 16, 17].map(dropped), [0, 0, 2, 16, 16]);
    }

    #[test]
    fn a_scare_costs_one() {
        assert_eq!(
            [-1, 0, 1, 5].map(|bricks| scared(false, bricks)),
            [None, None, Some(0), Some(4)]
        );
        assert_eq!(
            [0, 5].map(|bricks| scared(true, bricks)),
            [Some(0), Some(5)]
        );
    }

    #[test]
    fn they_come_out_behind() {
        let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9);
        let (way, speed) = path(0.0);
        assert!(near(way, [0.0, 0.5, -0.75]) && near(speed, [0.0, 0.2, -0.5]));
        let (way, _) = path(90.0);
        assert!(near(way, [0.75, 0.5, 0.0]));
    }
}
