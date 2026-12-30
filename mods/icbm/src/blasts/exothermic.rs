use super::{Act, Blast, Class, Flow, Ground, Pos, World};
use crate::explosive::{Stage, What};

const RADIUS: i32 = 5;

pub(crate) const LAST_CALL: i32 = 35;

const GRAVITY: f32 = 0.045;

const BEDROCK: &str = "minecraft:bedrock";
const OBSIDIAN: &str = "minecraft:obsidian";

pub(crate) const DAY: i64 = 23_999;

const HOLD: f64 = 32.0;

pub(crate) fn focused(w: &World<'_>) -> bool {
    let [x, y, z] = w.center.map(|c| c.floor() as i32);
    w.ground.day_time() % DAY < 12_000 && w.ground.open_sky([x, y + 1, z])
}

pub(crate) fn hold(w: &mut World<'_>, radius: i32) {
    let c = w.center;
    let r = f64::from(radius);
    for body in w.bodies {
        if body.class != Class::Flying || !body.touches(c, HOLD) {
            continue;
        }
        let rel: [f64; 3] = std::array::from_fn(|a| body.pos[a] - c[a]);
        let mut motion = [0.0; 3];
        for a in [0, 2] {
            if rel[a] > 4.0 {
                motion[a] = (r - rel[a]) * -0.02 * w.ground.random();
            }
        }
        if rel[1] < 15.0 {
            motion[1] = 0.5 + 0.6 * w.ground.random();
        }
        if rel[1] < 3.0 {
            motion[1] += 1.5;
        }
        w.acts.push(Act::Push {
            body: body.id,
            motion,
        });
    }
}

pub(crate) fn fling(w: &mut World<'_>) {
    let c = w.center;
    for body in w.bodies {
        if body.class == Class::Flying && body.touches(c, HOLD) {
            let mut out = |a: usize| {
                let sign = if body.pos[a] >= c[a] { 1.0 } else { -1.0 };
                sign * 5.0 * w.ground.random()
            };
            let motion = [out(0), 0.0, out(2)];
            w.acts.push(Act::Push {
                body: body.id,
                motion,
            });
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Pull {
    radius: i32,
    cursor: usize,
}

impl Pull {
    #[must_use]
    pub(crate) fn new(radius: i32) -> Self {
        Self { radius, cursor: 0 }
    }

    pub(crate) fn scan(&mut self, w: &mut World<'_>) -> Flow {
        let side = (2 * self.radius) as usize;
        while self.cursor < side.pow(3) {
            let off = offset(self.cursor, side, self.radius);
            if visit(w, self.radius, off) == Flow::Pause {
                return Flow::Pause;
            }
            self.cursor += 1;
        }
        self.cursor = 0;
        Flow::Again
    }
}

fn offset(index: usize, side: usize, radius: i32) -> [i32; 3] {
    [
        (index / (side * side)) as i32 - radius,
        ((index / side) % side) as i32 - radius,
        (index % side) as i32 - radius,
    ]
}

fn visit(w: &mut World<'_>, radius: i32, off: [i32; 3]) -> Flow {
    let dist = f64::from(off.iter().map(|v| v * v).sum::<i32>()).sqrt();
    let r = f64::from(radius);
    if dist > r || dist < r - 3.0 {
        return Flow::Again;
    }
    if w.budget.cells == 0 {
        return Flow::Pause;
    }
    w.budget.cells -= 1;
    let pos: Pos = std::array::from_fn(|a| w.center[a].floor() as i32 + off[a]);
    let Some(cell) = w.ground.block(pos) else {
        return Flow::Again;
    };
    if cell.air || cell.id == BEDROCK || cell.id == OBSIDIAN {
        return Flow::Again;
    }

    if w.ground.random() * 3.0 < 1.0 {
        return Flow::Again;
    }
    if w.budget.blocks == 0 {
        return Flow::Pause;
    }
    w.budget.blocks -= 1;
    let (motion, spin) = kick(off.map(|v| f64::from(v) + 0.5), radius, &mut *w.ground);
    w.acts.push(Act::Lift {
        pos,
        motion,
        spin,
        gravity: GRAVITY,
    });
    Flow::Again
}

fn kick(rel: [f64; 3], radius: i32, ground: &mut dyn Ground) -> ([f64; 3], [f32; 2]) {
    let r = f64::from(radius);
    let pitch = 50.0 * ground.random();
    let mut motion = [0.0; 3];
    if rel[0] > 4.0 {
        motion[0] += (r - rel[0]) * -0.02 * ground.random();
    }
    motion[1] = 0.5 + 0.6 * ground.random();
    if rel[1] < 3.0 {
        motion[1] += 1.5;
    }
    if rel[2] > 4.0 {
        motion[2] += (r - rel[2]) * -0.02 * ground.random();
    }
    let yaw = 3.0 * ground.random();
    (motion, [yaw as f32, pitch as f32])
}

#[derive(Debug)]
pub struct Exothermic {
    pull: Pull,
}

impl Exothermic {
    #[must_use]
    pub fn new() -> Self {
        Self {
            pull: Pull::new(RADIUS),
        }
    }
}

impl Default for Exothermic {
    fn default() -> Self {
        Self::new()
    }
}

impl Blast for Exothermic {
    fn start(&mut self, w: &mut World<'_>) {
        w.acts.push(Act::Beam {
            at: w.center,
            color: Some([0.7, 0.3, 0.0]),
        });
        w.acts.push(Act::Explode {
            at: w.center,
            power: 4.0,
            fire: true,
        });
    }

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow {
        if focused(w) {
            if self.pull.scan(w) == Flow::Pause {
                return Flow::Pause;
            }
            hold(w, RADIUS);
        }
        w.acts.push(Act::Sound {
            name: "icbm:beamcharging",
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
        w.acts.push(Act::Sound {
            name: "icbm:powerdown",
            at: w.center,
            volume: 4.0,
            pitch: 0.8,
        });
        if focused(w) {
            fling(w);
            w.acts.push(Act::Next {
                what: What::Stage(Stage::Conflagration),
                at: w.center,
                grenade: false,
            });
        }
    }
}
