use super::exothermic::{fling, focused, hold, Pull, LAST_CALL};
use super::{Act, Blast, Flow, World};
use crate::explosive::{Stage, What};

const RADIUS: i32 = 5;

const BOX: f64 = 40.0;

const FROST_BITE: &str = "rustbm:frost_bite";
const NAUSEA: &str = "minecraft:nausea";
const SLOWNESS: &str = "minecraft:slowness";

#[derive(Debug)]
pub struct Endothermic {
    pull: Pull,
}

impl Endothermic {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        Self {
            pull: Pull::new(if grenade { RADIUS / 2 } else { RADIUS }),
        }
    }
}

impl Blast for Endothermic {
    fn start(&mut self, w: &mut World<'_>) {
        w.acts.push(Act::Beam {
            at: w.center,
            color: Some([0.0, 0.3, 0.7]),
        });
        w.acts.push(Act::Explode {
            at: w.center,
            power: 4.0,
            fire: true,
        });
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if !focused(w) {
            return Flow::Done;
        }
        if self.pull.scan(w) == Flow::Pause {
            return Flow::Pause;
        }
        hold(w, self.pull.radius);
        w.acts.push(Act::Sound {
            name: "rustbm:redmatter",
            at: w.center,
            volume: 4.0,
            pitch: 0.8,
        });
        if call <= LAST_CALL {
            Flow::Again
        } else {
            Flow::Done
        }
    }

    fn end(&mut self, w: &mut World<'_>) {
        w.acts.push(Act::Beam {
            at: w.center,
            color: None,
        });
        if !focused(w) {
            return;
        }
        fling(w);
        let (bodies, center) = (w.bodies, w.center);
        for body in bodies.iter().filter(|b| b.living && b.touches(center, BOX)) {
            w.acts.push(Act::Effect {
                body: body.id,
                name: FROST_BITE,
                ticks: 1200,
                amplifier: 1,
            });
            w.acts.push(Act::Effect {
                body: body.id,
                name: NAUSEA,
                ticks: 200,
                amplifier: 2,
            });
            w.acts.push(Act::Effect {
                body: body.id,
                name: SLOWNESS,
                ticks: 900,
                amplifier: 4,
            });
        }
        w.acts.push(Act::Next {
            what: What::Stage(Stage::Frost),
            at: center,
            grenade: false,
        });
    }
}
