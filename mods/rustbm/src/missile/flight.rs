use std::f64::consts::PI;

use super::{payload, Act, Boom, Fate, Id, Missile, Pad, Payload, Route, Scene, Stuff, Touch};

pub const CLIMB: f64 = 3.0;

#[must_use]
pub fn hand_held_ok(payload: Payload) -> bool {
    matches!(payload, Payload::Kind(kind) if kind.id() < 13)
}

#[must_use]
pub fn hand_held_line(feet: [f64; 3], look: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let eye = [feet[0], feet[1] + 0.5, feet[2]];
    (add(eye, scale(look, 2.0)), add(eye, scale(look, 100.0)))
}

const VOID: f64 = -128.0;

impl Missile {
    pub fn launch(
        &mut self,
        target: [f64; 3],
        climb: f64,
        scene: &mut dyn Scene,
        acts: &mut Vec<Act>,
    ) -> bool {
        if !finite(target) || !finite(self.pos) {
            return false;
        }
        self.start = self.pos;
        self.target = Some(target);
        self.high = target[1] as i32;
        self.offset = sub(target, self.pos);
        let d = hdist(self.pos, target);
        self.tower = 160 + (d * 3.0) as i32;
        self.span = (2.0 * d).max(100.0);
        self.jia_su = ascent(self.tower, self.span);
        self.climb = climb;
        self.tick = 0;
        let left = scene.random();
        let right = scene.random();
        acts.push(Act::Sound {
            name: "rustbm:missilelaunch",
            at: self.pos,
            volume: 4.0,
            pitch: ((1.0 + (left - right) * 0.2) * 0.7) as f32,
        });
        true
    }

    pub fn tick(&mut self, me: Id, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        if !finite(self.pos) {
            return Fate::Gone;
        }
        if scene.banned(cell(self.pos), self.payload) {
            if self.tick >= 0 {
                let kick = kick_of(scene);
                acts.push(Act::Drop {
                    item: self.payload.item(),
                    at: self.pos,
                    kick,
                });
            }
            return Fate::Gone;
        }
        if self.explode_plain {
            acts.push(Act::Boom {
                at: self.pos,
                boom: Boom::Plain(5.0),
            });
            return Fate::Gone;
        }
        if self.explode {
            return self.impact(acts);
        }
        let fate = if self.tick < 0 {
            self.wait(scene, acts)
        } else {
            acts.push(Act::Track);
            match self.route {
                Route::Ballistic => self.fall(me, scene, acts),
                Route::Cruise | Route::HandHeld => self.cruise(me, scene, acts),
            }
        };

        if fate == Fate::Flying && self.tick >= 0 {
            self.protect -= 1;
            self.tick += 1;
        }
        fate
    }

    pub fn touch(&mut self, other: Touch) -> bool {
        if other == Touch::Item || self.protect > 0 {
            return false;
        }
        self.explode = true;
        other == Touch::Missile
    }

    #[must_use]
    pub fn ahead(&self) -> [f64; 3] {
        if self.tick <= 20 {
            return self.pos;
        }
        let mut spot = add(self.pos, scale(self.motion, 4.0));
        if self.route == Route::Ballistic {
            spot[1] -= 6.0 * self.jia_su;
        }
        spot
    }

    pub fn set_off(&mut self) {
        self.explode = true;
    }

    pub fn mark_plain(&mut self) {
        self.explode_plain = true;
    }

    pub(super) fn impact(&self, acts: &mut Vec<Act>) -> Fate {
        acts.push(Act::Boom {
            at: self.pos,
            boom: self.payload.impact(),
        });
        Fate::Gone
    }

    fn wait(&mut self, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        let Some(pad) = self.pad else {
            return Fate::Gone;
        };
        let at = cell(pad);
        match scene.pad(at) {
            Pad::Gone => Fate::Gone,
            Pad::Wait => Fate::Flying,
            Pad::Platform => {
                acts.push(Act::Claim(at));
                Fate::Flying
            }
            Pad::Cruise(target) => {
                acts.push(Act::Claim(at));
                self.route = Route::Cruise;
                self.noclip = true;
                if finite(target) {
                    self.cruise_setup(target);
                }
                Fate::Flying
            }
        }
    }

    fn cruise_setup(&mut self, target: [f64; 3]) {
        self.offset = sub(target, self.start);
        let d = hdist(self.start, target);
        self.tower = 150 + (d * 1.8) as i32;
        self.span = (2.4 * d).max(100.0);
        self.jia_su = ascent(self.tower, self.span);
        let k = self.span * 0.6;
        self.motion = self.offset.map(|c| over(c, k));
        let [yaw, pitch] = aim_of(self.motion);
        self.aim = [
            self.aim[0] + (yaw - self.aim[0]) * 0.1,
            self.aim[1] + (pitch - self.aim[1]) * 0.1,
        ];
    }

    fn fall(&mut self, me: Id, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        if self.climb > 0.0 {
            let t = self.tick;
            let up = 0.012 * f64::from(t) * f64::from(t / 2);
            self.motion = [0.0, up, 0.0];
            self.climb -= up;
            self.step(scene);
            if self.climb <= 0.0 {
                let span = self.span;
                self.motion = [
                    over(self.offset[0], span),
                    self.jia_su * (span / 2.0),
                    over(self.offset[2], span),
                ];
            }
            return Fate::Flying;
        }
        self.motion[1] -= self.jia_su;
        self.aim = aim_of(self.motion);
        if let Some(fate) = payload::on_flight(self, me, scene, acts) {
            return fate;
        }
        self.step(scene);

        if self.hit || self.pos[1] < VOID || self.tick > 20_000 {
            return self.impact(acts);
        }
        let below = cell(self.pos);
        let ground = [below[0], below[1] - self.high, below[2]];
        if self.high > 0 && self.motion[1] < 0.0 && scene.stuff(ground) != Stuff::Air {
            self.high = 0;
            return self.impact(acts);
        }
        Fate::Flying
    }

    fn cruise(&mut self, me: Id, scene: &mut dyn Scene, acts: &mut Vec<Act>) -> Fate {
        if self.tick == 0 {
            let k = self.span * 0.3;
            self.cruise = self.offset.map(|c| over(c, k));
        }
        self.motion = self.cruise;
        self.aim = aim_of(self.motion);
        if let Some(fate) = payload::on_flight(self, me, scene, acts) {
            return fate;
        }
        let stuff = scene.stuff(cell(self.pos));
        let ended = stuff == Stuff::Solid
            || self.pos[1] > 1000.0
            || self.hit
            || self.tick > 20_000
            || self.motion == [0.0; 3];
        if self.protect <= 0 && ended {
            return self.impact(acts);
        }
        self.step(scene);
        Fate::Flying
    }

    fn step(&mut self, scene: &dyn Scene) {
        let moved = scene.sweep(self.pos, self.motion, self.noclip);
        self.pos = moved.at;
        self.hit = moved.hit;
    }
}

pub(super) fn cell(p: [f64; 3]) -> [i32; 3] {
    p.map(|c| c.floor() as i32)
}

pub(super) fn finite(p: [f64; 3]) -> bool {
    p.iter().all(|c| c.is_finite())
}

pub(super) fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn scale(v: [f64; 3], k: f64) -> [f64; 3] {
    v.map(|c| c * k)
}

pub(super) fn hdist(a: [f64; 3], b: [f64; 3]) -> f64 {
    (b[0] - a[0]).hypot(b[2] - a[2])
}

pub(super) fn over(a: f64, b: f64) -> f64 {
    let q = a / b;
    if q.is_finite() {
        q
    } else {
        0.0
    }
}

pub(super) fn ascent(tower: i32, span: f64) -> f64 {
    over(2.0 * f64::from(tower), span * span)
}

pub(super) fn aim_of(v: [f64; 3]) -> [f64; 2] {
    [
        v[0].atan2(v[2]).to_degrees(),
        v[1].atan2(v[0].hypot(v[2])).to_degrees(),
    ]
}

fn kick_of(scene: &mut dyn Scene) -> [f64; 3] {
    let x = gaussian(scene);
    let y = gaussian(scene);
    let z = gaussian(scene);
    [x * 0.05, y * 0.05 + 0.2, z * 0.05]
}

fn gaussian(scene: &mut dyn Scene) -> f64 {
    let u = scene.random().max(f64::MIN_POSITIVE);
    let v = scene.random();
    (-2.0 * u.ln()).sqrt() * (2.0 * PI * v).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explosive::Kind;
    use crate::missile::{Moved, Seen};

    struct Flat;

    impl Scene for Flat {
        fn stuff(&self, at: [i32; 3]) -> Stuff {
            if at[1] < 0 {
                Stuff::Solid
            } else {
                Stuff::Air
            }
        }
        fn banned(&self, _: [i32; 3], _: Payload) -> bool {
            false
        }
        fn sweep(&self, from: [f64; 3], delta: [f64; 3], _free: bool) -> Moved {
            let mut at = add(from, delta);
            let hit = at[1] < 0.0;
            if hit {
                at[1] = 0.0;
            }
            Moved { at, hit }
        }
        fn pad(&self, _: [i32; 3]) -> Pad {
            Pad::Gone
        }
        fn nearest_missile(&self, _: Id, _: [f64; 3], _: f64) -> Option<Id> {
            None
        }
        fn missile(&self, _: Id) -> Option<Seen> {
            None
        }
        fn entity_at(&self, _: Id) -> Option<[f64; 3]> {
            None
        }
        fn random(&mut self) -> f64 {
            0.5
        }
    }

    fn fly(m: &mut Missile, scene: &mut Flat, acts: &mut Vec<Act>) -> usize {
        for n in 0..5000 {
            if m.tick(0, scene, acts) == Fate::Gone {
                return n;
            }
        }
        panic!("the missile never ended");
    }

    #[test]
    fn ballistic_missile_lands_on_its_target() {
        let mut scene = Flat;
        let mut acts = Vec::new();
        let mut m = Missile::pending(Payload::Kind(Kind::Condensed), [0.0, 64.0, 0.0]);
        assert!(m.launch([100.0, 64.0, 0.0], CLIMB, &mut scene, &mut acts));
        fly(&mut m, &mut scene, &mut acts);
        match acts.last() {
            Some(Act::Boom { at, boom }) => {
                assert!((at[0] - 100.0).abs() < 3.0, "landed at {at:?}");
                assert_eq!(*boom, Boom::Plain(5.0));
            }
            other => panic!("no explosion: {other:?}"),
        }
    }

    #[test]
    fn a_target_at_the_launch_point_gives_no_nan() {
        let mut scene = Flat;
        let mut acts = Vec::new();
        let at = [0.0, 64.0, 0.0];
        let mut m = Missile::pending(Payload::Kind(Kind::Condensed), at);
        assert!(m.launch(at, CLIMB, &mut scene, &mut acts));
        fly(&mut m, &mut scene, &mut acts);
        assert!(finite(m.pos()));
        assert!(matches!(acts.last(), Some(Act::Boom { .. })));
    }

    #[test]
    fn a_missile_saved_while_climbing_flies_on_the_same_way() {
        let mut scene = Flat;
        let mut live = Missile::pending(Payload::Kind(Kind::Condensed), [0.0, 64.0, 0.0]);
        let mut acts = Vec::new();
        assert!(live.launch([100.0, 64.0, 0.0], CLIMB, &mut scene, &mut acts));
        for _ in 0..5 {
            live.tick(0, &mut scene, &mut acts);
        }
        let saved = live.saved();
        let mut back = Missile::restore(&saved, live.pos(), live.aim()).expect("restores");
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for _ in 0..5000 {
            let fa = live.tick(0, &mut scene, &mut a);
            let fb = back.tick(0, &mut scene, &mut b);
            assert_eq!(live.pos(), back.pos());
            if fa == Fate::Gone {
                assert_eq!(fb, Fate::Gone);
                assert_eq!(a.last(), b.last());
                return;
            }
        }
        panic!("the missile never ended");
    }
}
