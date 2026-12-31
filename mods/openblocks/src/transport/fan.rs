pub const FULL: i8 = 15;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Fan {
    pub angle: f32,
    pub power: i8,
}

impl Fan {
    pub fn read(angle: Option<f32>, power: Option<i8>) -> Self {
        Self {
            angle: angle.filter(|angle| angle.is_finite()).unwrap_or(0.0),
            power: power.unwrap_or(0).clamp(0, FULL),
        }
    }

    pub fn speed(self) -> f32 {
        f32::from(self.power) / f32::from(FULL)
    }
}

pub fn power(by_redstone: bool, signal: i32) -> i8 {
    if by_redstone {
        i8::try_from(signal.clamp(0, FULL.into())).unwrap_or(FULL)
    } else {
        FULL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_is_the_signal_or_full() {
        assert_eq!(power(true, 0), 0);
        assert_eq!(power(true, 7), 7);
        assert_eq!(power(true, 15), 15);
        assert_eq!(power(true, 99), 15);
        assert_eq!(power(false, 0), 15);
    }

    #[test]
    fn speed_is_a_share_of_the_full_power() {
        let speed = |power| Fan { angle: 0.0, power }.speed();
        assert_eq!(speed(0), 0.0);
        assert_eq!(speed(3), 0.2);
        assert_eq!(speed(15), 1.0);
    }

    #[test]
    fn bad_saved_data_is_put_right() {
        assert_eq!(Fan::read(None, None), Fan::default());
        assert_eq!(Fan::read(Some(f32::NAN), Some(-3)), Fan::default());
        let fan = Fan::read(Some(-90.0), Some(100));
        assert_eq!((fan.angle, fan.power), (-90.0, 15));
    }
}
