use super::fan::Fan;

const HALF_APERTURE: f64 = 0.6;
const BEHIND: f64 = 1.1;

#[derive(Debug, Clone, Copy)]
pub struct Wind {
    apex: [f64; 3],
    axis: [f64; 2],
    range: f64,
    force: f64,
}

impl Wind {
    pub fn of(pos: [i32; 3], fan: Fan, force: f64, range: f64) -> Option<Self> {
        let force = force * f64::from(fan.speed());
        if !(force > 0.0 && range > 0.0 && force.is_finite() && range.is_finite()) {
            return None;
        }
        let [x, y, z] = pos.map(f64::from);
        let (sin, cos) = f64::from(fan.angle - 90.0).to_radians().sin_cos();
        let apex = [x + 0.5 - cos * BEHIND, y + 0.5, z + 0.5 - sin * BEHIND];
        let base = [x + cos * range, z + sin * range];
        Some(Self {
            apex,
            axis: [base[0] - apex[0], base[1] - apex[2]],
            range,
            force,
        })
    }

    pub fn push(&self, at: [f64; 3]) -> Option<[f64; 2]> {
        let [x, y, z] = std::array::from_fn(|i| at[i] - self.apex[i]);
        let away = (x * x + y * y + z * z).sqrt();
        let long = self.axis[0].hypot(self.axis[1]);
        let cosine = (x * self.axis[0] + z * self.axis[1]) / away / long;
        let force = (1.0 - away / self.range) * self.force;
        (cosine > HALF_APERTURE.cos() && force > 0.0).then(|| [force * x / away, force * z / away])
    }
}

pub fn reach(pos: [i32; 3], range: f64) -> ([f64; 3], [f64; 3]) {
    let [x, y, z] = pos.map(f64::from);
    (
        [x - range, y - 2.0 - range, z - range],
        [x + 1.0 + range, y + 3.0 + range, z + 1.0 + range],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wind(angle: f32, power: i8) -> Option<Wind> {
        Wind::of([0, 0, 0], Fan { angle, power }, 0.05, 10.0)
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn blows_back_at_who_placed_it() {
        let ahead = |angle: f32, x: f64, z: f64| wind(angle, 15).unwrap().push([x, 0.5, z]);
        let [x, z] = ahead(0.0, 0.5, -3.0).unwrap();
        assert!(close(x, 0.0) && z < 0.0);
        assert_eq!(ahead(0.0, 0.5, 4.0), None);
        let [x, z] = ahead(90.0, 4.0, 0.5).unwrap();
        assert!(x > 0.0 && close(z, 0.0));
        assert_eq!(ahead(90.0, -3.0, 0.5), None);
    }

    #[test]
    fn weakens_with_the_distance_from_its_apex() {
        let wind = wind(90.0, 15).unwrap();
        let push = |x: f64| wind.push([x, 0.5, 0.5]).map(|[x, _]| x);
        assert!(close(push(4.4).unwrap(), 0.025));
        assert!(close(push(1.4).unwrap(), 0.04));
        assert!(push(9.3).unwrap() > 0.0);
        assert_eq!(push(9.4), None);
        assert_eq!(push(12.0), None);
        assert!((-5..100).all(|x| push(f64::from(x) / 10.0).unwrap_or(0.0) < 0.05));
    }

    #[test]
    fn a_weaker_signal_pushes_less_and_none_not_at_all() {
        assert!(wind(90.0, 0).is_none());
        let push = |power| wind(90.0, power).unwrap().push([4.4, 0.5, 0.5]).unwrap()[0];
        assert!(close(push(3), 0.005));
        assert!(close(push(15), 0.025));
    }

    #[test]
    fn reaches_only_what_is_in_its_cone() {
        let wind = wind(90.0, 15).unwrap();
        let axis = wind.axis[1].atan2(wind.axis[0]);
        let at = |angle: f64| {
            [
                wind.apex[0] + 5.0 * angle.cos(),
                0.5,
                0.5 + 5.0 * angle.sin(),
            ]
        };
        for side in [-1.0, 1.0] {
            assert!(wind.push(at(axis + side * 0.59)).is_some());
            assert!(wind.push(at(axis + side * 0.61)).is_none());
        }
        let [x, z] = wind.push([4.4, 3.0, 0.5]).unwrap();
        assert!(x > 0.0 && close(z, 0.0));
        assert_eq!(wind.push([4.4, 5.0, 0.5]), None);
    }

    #[test]
    fn the_axis_is_a_little_askew() {
        let wind = wind(90.0, 15).unwrap();
        assert!(close(wind.axis[0], 10.6) && close(wind.axis[1], -0.5));
    }

    #[test]
    fn settings_that_make_no_sense_push_nothing() {
        let fan = Fan {
            angle: 0.0,
            power: 15,
        };
        for (force, range) in [
            (0.05, 0.0),
            (0.05, f64::NAN),
            (-1.0, 10.0),
            (f64::NAN, 10.0),
        ] {
            assert!(Wind::of([0; 3], fan, force, range).is_none());
        }
        let wind = wind(0.0, 15).unwrap();
        assert_eq!(wind.push(wind.apex), None);
    }

    #[test]
    fn looks_two_below_and_three_above_grown_by_its_range() {
        let (low, high) = reach([1, 64, -3], 10.0);
        assert_eq!(low, [-9.0, 52.0, -13.0]);
        assert_eq!(high, [12.0, 77.0, 8.0]);
    }
}
