use super::shrapnel::Spray;
use super::{Act, Blast, Flow, World};

const POWER: f32 = 1.5;

const LIFT_LOSS: f64 = 0.03;

const FIRST_VOLLEY: i32 = 40;

const END: i32 = 60;

const VOLLEY_GRID: u32 = 5;

const REST_LAUNCH: [f64; 3] = [0.0, 0.75, 0.0];

#[derive(Debug, Default)]
pub struct SMine {
    launch: Option<[f64; 3]>,

    volley: Option<Spray>,
}

impl SMine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn fly(&self, w: &mut World<'_>, call: i32) {
        let [drift_x, lift, drift_z] = self.launch.unwrap_or(REST_LAUNCH);
        let up = lift - LIFT_LOSS * f64::from(call + 1);
        w.center = [
            w.center[0] + drift_x,
            w.center[1] + up,
            w.center[2] + drift_z,
        ];
    }
}

impl Blast for SMine {
    fn start(&mut self, w: &mut World<'_>) {
        w.acts.push(Act::Explode {
            at: w.center,
            power: POWER,
            fire: true,
        });
        let drift_x = -0.125 + 0.25 * w.ground.random();
        let lift = 0.6 + 0.3 * w.ground.random();
        let drift_z = -0.125 + 0.25 * w.ground.random();
        self.launch = Some([drift_x, lift, drift_z]);
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if self.volley.is_none() {
            self.fly(w, call);
        }
        if call >= FIRST_VOLLEY && call % 2 == 0 {
            let volley = self.volley.get_or_insert_with(|| {
                Spray::new(VOLLEY_GRID, false, true, false).launched(1.5, 2.0)
            });
            if volley.throw(w) == Flow::Pause {
                return Flow::Pause;
            }
            self.volley = None;
        }
        if call >= END {
            return Flow::Done;
        }
        Flow::Again
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::shrapnel::testing::Flat;
    use crate::blasts::{Budget, Running, Source};
    use crate::explosive::{Kind, What};

    #[test]
    fn eleven_volleys_of_25_then_the_end_at_call_60() {
        let mut run =
            Running::new(What::Kind(Kind::SMine), Source::default(), [0.0, 64.0, 0.0]).unwrap();
        let mut acts = Vec::new();
        for _ in 0..1000 {
            if run.tick(&mut Flat, &[], &mut acts, &mut Budget::default()) {
                break;
            }
        }
        let fragments = acts
            .iter()
            .filter(|a| matches!(a, Act::Fragment { .. }))
            .count();
        assert_eq!(fragments, 275);
        assert_eq!(run.call, END);
    }
}
