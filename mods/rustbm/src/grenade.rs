use serde::{Deserialize, Serialize};

use crate::blasts::Act;
use crate::explosive::{Kind, What};
use crate::fragment::{Fate, Scene};

const GRAVITY: f64 = 0.03;

const AIR_DRAG: f64 = 0.98;

const WATER_DRAG: f64 = 0.8;

const TURN: f64 = 0.2;

const MIN_FUSE: u32 = 60;

const GRENADE_KINDS: u8 = 7;

const NOISE: f64 = 0.0075;

const THROW_SPEED: f64 = 0.9;

const DISPENSE_SPEED: f64 = 0.5;

#[must_use]
pub fn has_grenade(kind: Kind) -> bool {
    kind.id() < GRENADE_KINDS
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grenade {
    pub pos: [f64; 3],

    pub motion: [f64; 3],

    pub yaw: f64,

    pub pitch: f64,

    pub kind: Kind,

    on_ground: bool,

    age: u32,
}

impl Grenade {
    #[must_use]
    pub fn thrown(scene: &mut dyn Scene, kind: Kind, eye: [f64; 3], yaw: f64, pitch: f64) -> Self {
        let (sin_yaw, cos_yaw) = yaw.to_radians().sin_cos();
        let (sin_pitch, cos_pitch) = pitch.to_radians().sin_cos();
        let at = [
            eye[0] - cos_yaw * 0.16,
            eye[1] - 0.1,
            eye[2] - sin_yaw * 0.16,
        ];
        let aim = [-sin_yaw * cos_pitch, -sin_pitch, cos_yaw * cos_pitch];
        Self::launch(scene, kind, at, aim, THROW_SPEED)
    }

    #[must_use]
    pub fn dispensed(scene: &mut dyn Scene, kind: Kind, at: [f64; 3], facing: [f64; 2]) -> Self {
        Self::launch(scene, kind, at, [facing[0], 0.1, facing[1]], DISPENSE_SPEED)
    }

    fn launch(scene: &mut dyn Scene, kind: Kind, pos: [f64; 3], aim: [f64; 3], speed: f64) -> Self {
        let mut grenade = Self {
            pos,
            motion: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
            kind,
            on_ground: false,
            age: 0,
        };
        grenade.head(scene, aim, speed);
        grenade
    }

    fn head(&mut self, scene: &mut dyn Scene, aim: [f64; 3], speed: f64) {
        let len = aim.iter().map(|a| a * a).sum::<f64>().sqrt();
        let mut dir = aim.map(|a| a / len);
        for d in &mut dir {
            *d += gaussian(scene) * NOISE;
        }
        self.motion = dir.map(|d| d * speed);
        let [x, y, z] = self.motion;
        self.yaw = x.atan2(z).to_degrees();
        self.pitch = y.atan2(x.hypot(z)).to_degrees();
    }

    #[must_use]
    pub fn fuse(&self) -> u32 {
        self.kind.fuse().max(MIN_FUSE)
    }

    pub fn tick(&mut self, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        self.fly(scene);
        if self.age > self.fuse() {
            acts.push(Act::Particles {
                name: "hugeexplosion",
                at: self.pos,
                motion: [0.0; 3],
            });
            acts.push(Act::Next {
                what: What::Kind(self.kind),
                at: self.pos,
                grenade: true,
            });
            return Fate::Gone;
        }
        self.age += 1;
        Fate::Flying
    }

    fn fly(&mut self, scene: &dyn Scene) {
        self.on_ground = false;
        for axis in [1, 0, 2] {
            let step = self.motion[axis];
            let mut to = self.pos;
            to[axis] += step;
            match scene.ray(self.pos, to) {
                Some(hit) => {
                    self.pos[axis] = hit.point[axis];
                    self.motion[axis] = 0.0;
                    self.on_ground |= axis == 1 && step < 0.0;
                }
                None => self.pos[axis] = to[axis],
            }
        }
        let [x, y, z] = self.motion;
        self.yaw = turn(self.yaw, x.atan2(z).to_degrees());
        self.pitch = turn(self.pitch, y.atan2(x.hypot(z)).to_degrees());
        let drag = if scene.in_water(self.pos) {
            WATER_DRAG
        } else {
            AIR_DRAG
        };
        self.motion = self.motion.map(|m| m * drag);
        if self.on_ground {
            self.motion = self.motion.map(|m| m * 0.5);
        } else {
            self.motion[1] -= GRAVITY;
        }
    }
}

fn turn(from: f64, to: f64) -> f64 {
    let delta = (to - from + 540.0).rem_euclid(360.0) - 180.0;
    from + delta * TURN
}

fn gaussian(scene: &mut dyn Scene) -> f64 {
    let u = 1.0 - scene.random();
    let v = scene.random();
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{Body, Pos};
    use crate::fragment::{Block, Hit};

    const FLOOR: f64 = 64.0;

    struct Floor;

    impl Scene for Floor {
        fn block(&self, _pos: Pos) -> Option<Block> {
            None
        }

        fn inside(&self, _pos: Pos, _point: [f64; 3]) -> bool {
            false
        }

        fn ray(&self, from: [f64; 3], to: [f64; 3]) -> Option<Hit> {
            (to[1] < FLOOR && from[1] >= FLOOR).then(|| Hit {
                pos: [0, 63, 0],
                point: [from[0], FLOOR, from[2]],
                block: Block {
                    id: "minecraft:stone".into(),
                    meta: 0,
                },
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
    fn a_thrown_grenade_flies_at_its_speed_and_explodes_after_its_fuse() {
        let mut grenade = Grenade::thrown(&mut Floor, Kind::Condensed, [0.0, 70.0, 0.0], 0.0, 0.0);
        let speed = grenade.motion.iter().map(|m| m * m).sum::<f64>().sqrt();
        assert!((speed - THROW_SPEED).abs() < 0.05);

        let mut acts = Vec::new();
        let mut flying = 0;
        while grenade.tick(&mut Floor, &mut acts) == Fate::Flying {
            flying += 1;
        }
        assert_eq!(flying, 61);
        assert_eq!(
            acts.last(),
            Some(&Act::Next {
                what: What::Kind(Kind::Condensed),
                at: grenade.pos,
                grenade: true,
            })
        );
    }
}
