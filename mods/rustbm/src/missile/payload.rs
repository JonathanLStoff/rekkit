use serde::{Deserialize, Serialize};

use super::flight::{ascent, hdist, over, scale, sub};
use super::{Act, Fate, Id, Missile, Route, Scene, CLIMB};
use crate::blasts::Source;
use crate::explosive::{Kind, What};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Payload {
    Kind(Kind),

    AntiBallistic,

    Cluster,

    NuclearCluster,

    Homing,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Boom {
    Plain(f32),

    Blast { what: What, source: Source },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Missile(u8),
    Special(u8),
}

struct Burst {
    max: u32,
    centre: f64,
    spread: f64,
    child: Payload,
}

const CLUSTER: Burst = Burst {
    max: 12,
    centre: 6.0,
    spread: 6.0,
    child: Payload::Kind(Kind::Condensed),
};

const NUCLEAR: Burst = Burst {
    max: 4,
    centre: 2.0,
    spread: 30.0,
    child: Payload::Kind(Kind::Nuclear),
};

impl Payload {
    #[must_use]
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            0..=21 => Kind::from_id(id).map(Self::Kind),
            101 => Some(Self::AntiBallistic),
            102 => Some(Self::Cluster),
            103 => Some(Self::NuclearCluster),
            104 => Some(Self::Homing),
            _ => None,
        }
    }

    #[must_use]
    pub fn id(self) -> u8 {
        match self {
            Self::Kind(kind) => kind.id(),
            Self::AntiBallistic => 101,
            Self::Cluster => 102,
            Self::NuclearCluster => 103,
            Self::Homing => 104,
        }
    }

    #[must_use]
    pub fn item(self) -> Item {
        let id = self.id();
        if id < 100 {
            Item::Missile(id)
        } else {
            Item::Special(id - 100)
        }
    }

    #[must_use]
    pub fn impact(self) -> Boom {
        match self {
            Self::Kind(Kind::Condensed) => Boom::Plain(5.0),
            Self::Kind(kind) => Boom::Blast {
                what: What::Kind(kind),
                source: Source::default(),
            },
            Self::AntiBallistic | Self::Cluster | Self::NuclearCluster | Self::Homing => {
                Boom::Plain(6.0)
            }
        }
    }
}

impl Missile {
    pub fn aim_at(&mut self, id: Id) -> bool {
        if self.payload != Payload::Homing || self.tick > 0 || self.track == Some(id) {
            return false;
        }
        self.track = Some(id);
        true
    }
}

pub(super) fn on_flight(
    m: &mut Missile,
    me: Id,
    scene: &mut dyn Scene,
    acts: &mut Vec<Act>,
) -> Option<Fate> {
    match m.payload {
        Payload::Kind(_) => None,
        Payload::AntiBallistic => anti_ballistic(m, me, scene, acts),
        Payload::Cluster => burst(m, &CLUSTER, scene, acts),
        Payload::NuclearCluster => burst(m, &NUCLEAR, scene, acts),
        Payload::Homing => homing(m, me, scene),
    }
}

fn anti_ballistic(
    m: &mut Missile,
    me: Id,
    scene: &mut dyn Scene,
    acts: &mut Vec<Act>,
) -> Option<Fate> {
    if let Some(id) = m.lock {
        match scene.missile(id) {
            Some(seen) if !seen.detonating => m.motion = scale(sub(seen.ahead, m.pos), 0.3),
            _ => return Some(m.impact(acts)),
        }
        return None;
    }
    if let Some(id) = scene.nearest_missile(me, m.pos, 30.0) {
        if let Some(seen) = scene.missile(id) {
            if seen.can_lock {
                m.lock = Some(id);
                m.locked_before = true;
                acts.push(Act::Sound {
                    name: "rustbm:targetlocked",
                    at: m.pos,
                    volume: 5.0,
                    pitch: 0.9,
                });
            }
            return None;
        }
    }
    m.motion[0] = over(m.offset[0], m.span);
    m.motion[2] = over(m.offset[2], m.span);
    if m.locked_before {
        return Some(m.impact(acts));
    }
    None
}

fn burst(
    m: &mut Missile,
    shape: &Burst,
    scene: &mut dyn Scene,
    acts: &mut Vec<Act>,
) -> Option<Fate> {
    if m.motion[1] >= -0.5 {
        return None;
    }
    if m.count >= shape.max {
        return Some(Fate::Gone);
    }
    let aim = m.target?;
    let c = f64::from(m.count);
    let mut at = aim;
    for axis in &mut at {
        *axis += (c - shape.centre) * scene.random() * shape.spread;
    }
    let mut child = Missile::pending(shape.child, m.pos);
    child.route = Route::Cruise;
    if child.launch(at, CLIMB, scene, acts) {
        acts.push(Act::Spawn(Box::new(child)));
    }
    m.protect = 20;
    m.count += 1;
    None
}

fn homing(m: &mut Missile, me: Id, scene: &dyn Scene) -> Option<Fate> {
    let id = m.track?;
    if !(f64::from(m.tick) > m.span / 2.0 && m.route == Route::Ballistic) {
        return None;
    }
    if id == me {
        m.explode = true;
        return None;
    }
    let at = scene.entity_at(id)?;
    m.target = Some(at);
    m.route = Route::Cruise;
    m.offset = sub(at, m.pos);
    let d = hdist(m.start, at);
    m.tower = 150 + (d * 1.8) as i32;
    m.span = (2.4 * d).max(100.0);
    m.jia_su = ascent(m.tower, m.span);
    let k = m.span * 0.3;
    m.cruise = m.offset.map(|c| over(c, k));
    None
}
