//! The stages of a golden egg (`TileEntityGoldenEgg.State`): it turns ever faster, rises, falls
//! and bursts.

/// A turning egg may move on at every so many ticks, with this chance.
const TRY: i32 = 100;
const CHANCE: f64 = 0.8;
const RISES: i32 = 400;
const FALLS: i32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Inert,
    RotatingSlow,
    RotatingMedium,
    RotatingFast,
    Floating,
    Falling,
    Exploding,
}

impl Stage {
    const ALL: [Self; 7] = [
        Self::Inert,
        Self::RotatingSlow,
        Self::RotatingMedium,
        Self::RotatingFast,
        Self::Floating,
        Self::Falling,
        Self::Exploding,
    ];

    /// The saved number's stage. One there is not is a new egg's.
    pub fn numbered(number: i32) -> Self {
        let at = usize::try_from(number).ok();
        at.and_then(|at| Self::ALL.get(at))
            .copied()
            .unwrap_or_default()
    }

    pub fn number(self) -> i32 {
        self as i32
    }

    /// The degrees a tick it comes to turn.
    pub fn turn(self) -> f32 {
        match self {
            Self::Inert => 0.0,
            Self::RotatingSlow => 1.0,
            Self::RotatingMedium => 10.0,
            Self::RotatingFast => 50.0,
            Self::Floating => 100.0,
            Self::Falling => 150.0,
            Self::Exploding => 666.0,
        }
    }

    /// The part of its way up it comes to rise in a tick.
    pub fn rise(self) -> f32 {
        match self {
            Self::Floating => 0.0025,
            Self::Falling => -0.1,
            _ => 0.0,
        }
    }

    /// Whether its ghost and the star of beams are seen.
    pub fn shines(self) -> bool {
        matches!(self, Self::Floating | Self::Falling | Self::Exploding)
    }
}

/// One tick of an egg in `stage`; `ticks` is its count, which is never saved, and `roll` a number
/// from 0 to 1. The stage it enters, if it does.
pub fn tick(stage: Stage, ticks: &mut i32, roll: impl FnOnce() -> f64) -> Option<Stage> {
    let next = match stage {
        Stage::Inert => Stage::RotatingSlow,
        Stage::RotatingSlow => Stage::RotatingMedium,
        Stage::RotatingMedium => Stage::RotatingFast,
        Stage::RotatingFast => Stage::Floating,
        Stage::Floating => Stage::Falling,
        Stage::Falling => Stage::Exploding,
        Stage::Exploding => return None,
    };
    let done = if matches!(stage, Stage::Floating | Stage::Falling) {
        *ticks = ticks.saturating_sub(1);
        *ticks <= 0
    } else {
        *ticks = ticks.wrapping_add(1);
        *ticks % TRY == 0 && roll() < CHANCE
    };
    if !done {
        return None;
    }
    match next {
        Stage::Floating => *ticks = RISES,
        Stage::Falling => *ticks = FALLS,
        _ => {}
    }
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_through_all_stages_in_their_time() {
        let (mut stage, mut ticks) = (Stage::Inert, 0);
        let mut lasted = [0; 7];
        for _ in 0..10_000 {
            lasted[stage as usize] += 1;
            if let Some(next) = tick(stage, &mut ticks, || 0.0) {
                assert_eq!(next.number(), stage.number() + 1);
                stage = next;
            }
            if stage == Stage::Exploding {
                break;
            }
        }
        assert_eq!(lasted, [100, 100, 100, 100, 400, 10, 0]);
        assert_eq!(tick(stage, &mut ticks, || 0.0), None);
    }

    #[test]
    fn one_try_in_five_fails() {
        let mut ticks = 99;
        assert_eq!(tick(Stage::Inert, &mut ticks, || 0.8), None);
        assert_eq!((ticks, tick(Stage::Inert, &mut ticks, || 0.0)), (100, None));
        ticks = 199;
        let next = tick(Stage::Inert, &mut ticks, || 0.79);
        assert_eq!(next, Some(Stage::RotatingSlow));
    }

    #[test]
    fn one_loaded_in_the_air_comes_down_at_once() {
        let mut ticks = 0;
        assert_eq!(
            tick(Stage::Floating, &mut ticks, || 1.0),
            Some(Stage::Falling)
        );
        assert_eq!(ticks, 10);
        assert_eq!(tick(Stage::Falling, &mut 0, || 1.0), Some(Stage::Exploding));
    }

    #[test]
    fn a_bad_number_is_a_new_egg() {
        assert_eq!(Stage::numbered(-1), Stage::Inert);
        assert_eq!(Stage::numbered(7), Stage::Inert);
        for stage in Stage::ALL {
            assert_eq!(Stage::numbered(stage.number()), stage);
        }
    }
}
