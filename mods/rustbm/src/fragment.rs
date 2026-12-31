use serde::{Deserialize, Serialize};

use crate::blasts::{Act, Body, Class, Name, Pos};

const SIZE: f64 = 0.5;

const HIT_DELAY: u32 = 5;

const TOUCH_AGE: u32 = 40;

const DAMAGE: f64 = 11.0;

const ANVIL_DAMAGE: i32 = 5;

const FIRE_SECONDS: u32 = 5;

const SHAKE: u32 = 7;

const EXPLOSION_POWER: f32 = 1.5;

const AIR_DRAG: f64 = 0.99;

const WATER_DRAG: f64 = 0.8;

const GRAVITY: f64 = 0.05;

const TURN: f64 = 0.2;

const SINK: f64 = 0.05;

const REACH: f64 = 0.3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub id: Name,

    pub meta: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub pos: Pos,

    pub point: [f64; 3],

    pub block: Block,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stuck {
    pos: Pos,
    block: Block,
}

pub trait Scene {
    fn block(&self, pos: Pos) -> Option<Block>;

    fn inside(&self, pos: Pos, point: [f64; 3]) -> bool;

    fn ray(&self, from: [f64; 3], to: [f64; 3]) -> Option<Hit>;

    fn in_water(&self, at: [f64; 3]) -> bool;

    fn bodies(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body>;

    fn random(&mut self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Flying,

    Gone,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fragment {
    pub pos: [f64; 3],

    pub motion: [f64; 3],

    pub yaw: f64,

    pub pitch: f64,
    explosive: bool,
    anvil: bool,
    burning: bool,

    critical: bool,

    age: u32,

    air_ticks: u32,

    shake: u32,
    in_ground: bool,

    stuck: Option<Stuck>,
}

impl Fragment {
    #[must_use]
    pub fn new(
        at: [f64; 3],
        motion: [f64; 3],
        anvil: bool,
        burning: bool,
        explosive: bool,
    ) -> Self {
        let (yaw, pitch) = facing(motion);
        Self {
            pos: at,
            motion,
            yaw,
            pitch,
            explosive,
            anvil,
            burning,
            critical: !anvil,
            age: 0,
            air_ticks: 0,
            shake: 0,
            in_ground: false,
            stuck: None,
        }
    }

    pub fn tick(&mut self, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        self.age += 1;
        if self.anvil {
            self.crush(scene, acts);
        }
        if let Some(stuck) = &self.stuck {
            if scene.inside(stuck.pos, self.pos) {
                self.in_ground = true;
            }
        }
        self.shake = self.shake.saturating_sub(1);
        let fate = if self.in_ground {
            self.rest(scene, acts)
        } else {
            self.fly(scene, acts)
        };
        if fate == Fate::Gone {
            return fate;
        }
        if self.critical {
            self.trail("crit", acts);
        }
        self.advance(scene, acts);
        Fate::Flying
    }

    pub fn touch(&mut self, acts: &mut Vec<Act>) -> Fate {
        if self.explosive && self.age < TOUCH_AGE {
            self.explode(acts)
        } else {
            Fate::Flying
        }
    }

    fn crush(&self, scene: &dyn Scene, acts: &mut Vec<Act>) {
        let (min, max) = self.boxed(SIZE / 2.0);
        for body in scene.bodies(min, max) {
            acts.push(Act::Struck {
                body: body.id,
                amount: ANVIL_DAMAGE,
                by: "minecraft:falling_anvil",
            });
        }
    }

    fn rest(&mut self, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        let Some(stuck) = &self.stuck else {
            return Fate::Flying;
        };
        let at = stuck.pos;
        let changed = scene.block(at).as_ref() != Some(&stuck.block);
        if changed {
            self.in_ground = false;
            for c in &mut self.motion {
                *c *= scene.random() * 0.2;
            }
            self.air_ticks = 0;
            Fate::Flying
        } else if self.explosive {
            self.explode(acts)
        } else {
            if self.anvil && scene.random() > 0.5 {
                acts.push(Act::Sound {
                    name: "block.anvil.land",
                    at: at.map(f64::from),
                    volume: 1.0,
                    pitch: 1.0,
                });
            }
            Fate::Gone
        }
    }

    fn fly(&mut self, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        self.air_ticks += 1;
        let from = self.pos;
        let mut to = add(from, self.motion);
        let block = scene.ray(from, to);
        if let Some(hit) = &block {
            to = hit.point;
        }
        if let Some(body) = self.nearest(scene, from, to) {
            return self.hit_body(&body, scene, acts);
        }
        match block {
            Some(hit) => self.hit_block(hit, scene, acts),
            None => Fate::Flying,
        }
    }

    fn nearest(&self, scene: &dyn Scene, from: [f64; 3], to: [f64; 3]) -> Option<Body> {
        if self.air_ticks < HIT_DELAY {
            return None;
        }
        let lo = std::array::from_fn(|i| from[i].min(to[i]) - 1.0);
        let hi = std::array::from_fn(|i| from[i].max(to[i]) + 1.0);
        let mut best: Option<(f64, Body)> = None;
        for body in scene.bodies(lo, hi) {
            if body.class == Class::Item {
                continue;
            }
            let (min, max) = grown(&body);
            let Some(t) = segment(from, to, min, max) else {
                continue;
            };
            if best.as_ref().is_none_or(|(b, _)| t < *b) {
                best = Some((t, body));
            }
        }
        best.map(|(_, body)| body)
    }

    fn hit_body(&self, body: &Body, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        let mut damage = (norm(self.motion) * DAMAGE).ceil() as i32;
        if self.critical {
            damage += (scene.random() * f64::from(damage / 2 + 2)) as i32;
        }
        if self.burning {
            acts.push(Act::Ignite {
                body: body.id,
                seconds: FIRE_SECONDS,
            });
        }
        acts.push(Act::Struck {
            body: body.id,
            amount: damage,
            by: "minecraft:arrow",
        });
        acts.push(bowhit(self.pos, scene));
        Fate::Gone
    }

    fn hit_block(&mut self, hit: Hit, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        self.motion = sub(hit.point, self.pos);
        let speed = norm(self.motion);
        if speed > 0.0 {
            for i in 0..3 {
                self.pos[i] -= self.motion[i] / speed * SINK;
            }
        }
        self.stuck = Some(Stuck {
            pos: hit.pos,
            block: hit.block,
        });
        acts.push(bowhit(self.pos, scene));
        self.in_ground = true;
        self.shake = SHAKE;
        self.critical = false;
        Fate::Flying
    }

    fn explode(&self, acts: &mut Vec<Act>) -> Fate {
        let at = self
            .stuck
            .as_ref()
            .map_or(self.pos, |s| s.pos.map(f64::from));
        acts.push(Act::Explode {
            at,
            power: EXPLOSION_POWER,
            fire: false,
        });
        Fate::Gone
    }

    fn advance(&mut self, scene: &dyn Scene, acts: &mut Vec<Act>) {
        self.pos = add(self.pos, self.motion);
        let (yaw, pitch) = facing(self.motion);
        self.yaw = turn(self.yaw, yaw);
        self.pitch = turn(self.pitch, pitch);
        let water = scene.in_water(self.pos);
        if water {
            self.trail("bubble", acts);
        }
        let drag = if water { WATER_DRAG } else { AIR_DRAG };
        for c in &mut self.motion {
            *c *= drag;
        }
        self.motion[1] -= GRAVITY;
    }

    fn trail(&self, name: &'static str, acts: &mut Vec<Act>) {
        for i in 0..4 {
            let f = f64::from(i) / 4.0;
            acts.push(Act::Particles {
                name,
                at: std::array::from_fn(|k| self.pos[k] + self.motion[k] * f),
                motion: self.motion,
            });
        }
    }

    fn boxed(&self, half: f64) -> ([f64; 3], [f64; 3]) {
        (self.pos.map(|c| c - half), self.pos.map(|c| c + half))
    }
}

fn bowhit(at: [f64; 3], scene: &mut dyn Scene) -> Act {
    Act::Sound {
        name: "entity.arrow.hit",
        at,
        volume: 1.0,
        pitch: (1.2 / (scene.random() * 0.2 + 0.9)) as f32,
    }
}

fn facing(motion: [f64; 3]) -> (f64, f64) {
    let horizontal = motion[0].hypot(motion[2]);
    (
        motion[0].atan2(motion[2]).to_degrees(),
        motion[1].atan2(horizontal).to_degrees(),
    )
}

fn turn(old: f64, target: f64) -> f64 {
    let diff = (target - old + 180.0).rem_euclid(360.0) - 180.0;
    old + diff * TURN
}

fn grown(body: &Body) -> ([f64; 3], [f64; 3]) {
    let min = std::array::from_fn(|i| {
        let low = if i == 1 { 0.0 } else { body.size[i] / 2.0 };
        body.pos[i] - low - REACH
    });
    let max = std::array::from_fn(|i| {
        let high = if i == 1 {
            body.size[i]
        } else {
            body.size[i] / 2.0
        };
        body.pos[i] + high + REACH
    });
    (min, max)
}

fn segment(a: [f64; 3], b: [f64; 3], min: [f64; 3], max: [f64; 3]) -> Option<f64> {
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for i in 0..3 {
        let d = b[i] - a[i];
        if d == 0.0 {
            if a[i] < min[i] || a[i] > max[i] {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((min[i] - a[i]) / d, (max[i] - a[i]) / d);
        enter = enter.max(t0.min(t1));
        leave = leave.min(t0.max(t1));
        if enter > leave {
            return None;
        }
    }
    Some(enter)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn norm(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Wall {
        block: Block,
    }

    impl Scene for Wall {
        fn block(&self, _pos: Pos) -> Option<Block> {
            Some(self.block.clone())
        }

        fn inside(&self, _pos: Pos, _point: [f64; 3]) -> bool {
            true
        }

        fn ray(&self, _from: [f64; 3], _to: [f64; 3]) -> Option<Hit> {
            Some(Hit {
                pos: [0, 64, 2],
                point: [0.0, 64.0, 1.5],
                block: self.block.clone(),
            })
        }

        fn in_water(&self, _at: [f64; 3]) -> bool {
            false
        }

        fn bodies(&self, _min: [f64; 3], _max: [f64; 3]) -> Vec<Body> {
            Vec::new()
        }

        fn random(&mut self) -> f64 {
            0.5
        }
    }

    #[test]
    fn explosive_fragment_explodes_in_the_cell_it_stuck_in() {
        let mut wall = Wall {
            block: Block {
                id: "minecraft:stone".into(),
                meta: 0,
            },
        };
        let mut fragment = Fragment::new([0.0, 64.0, 0.0], [0.0, 0.0, 1.0], false, false, true);
        let mut acts = Vec::new();
        assert_eq!(fragment.tick(&mut wall, &mut acts), Fate::Flying);
        assert_eq!(fragment.tick(&mut wall, &mut acts), Fate::Gone);
        assert!(acts.contains(&Act::Explode {
            at: [0.0, 64.0, 2.0],
            power: 1.5,
            fire: false,
        }));
    }

    #[test]
    fn segment_enters_a_box_only_when_it_crosses_it() {
        let (min, max) = ([0.0; 3], [1.0; 3]);
        assert_eq!(
            segment([-1.0, 0.5, 0.5], [2.0, 0.5, 0.5], min, max),
            Some(1.0 / 3.0)
        );
        assert_eq!(segment([-1.0, 2.0, 0.5], [2.0, 2.0, 0.5], min, max), None);
    }
}
