mod flight;
mod payload;

pub use flight::{hand_held_line, hand_held_ok, CLIMB};
pub use payload::{Boom, Item, Payload};

use serde::{Deserialize, Serialize};

use self::flight::{ascent, finite, sub};

pub type Id = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    Ballistic,

    Cruise,

    HandHeld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stuff {
    Air,

    Fluid,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pad {
    Gone,

    Wait,

    Platform,

    Cruise([f64; 3]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    pub at: [f64; 3],
    pub hit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub detonating: bool,

    pub can_lock: bool,

    pub ahead: [f64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    Item,
    Missile,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Flying,

    Gone,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Boom {
        at: [f64; 3],
        boom: Boom,
    },

    Sound {
        name: &'static str,
        at: [f64; 3],
        volume: f32,
        pitch: f32,
    },

    Track,

    Claim([i32; 3]),

    Drop {
        item: Item,
        at: [f64; 3],
        kick: [f64; 3],
    },

    Spawn(Box<Missile>),
}

pub trait Scene {
    fn stuff(&self, at: [i32; 3]) -> Stuff;

    fn banned(&self, at: [i32; 3], payload: Payload) -> bool;

    fn sweep(&self, from: [f64; 3], delta: [f64; 3], free: bool) -> Moved;

    fn pad(&self, at: [i32; 3]) -> Pad;

    fn nearest_missile(&self, me: Id, at: [f64; 3], range: f64) -> Option<Id>;

    fn missile(&self, id: Id) -> Option<Seen>;

    fn entity_at(&self, id: Id) -> Option<[f64; 3]>;

    fn random(&mut self) -> f64;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Missile {
    payload: Payload,
    route: Route,

    pos: [f64; 3],

    start: [f64; 3],

    target: Option<[f64; 3]>,

    pad: Option<[f64; 3]>,

    motion: [f64; 3],

    aim: [f64; 2],

    tick: i32,

    climb: f64,

    high: i32,

    offset: [f64; 3],

    span: f64,

    tower: i32,

    jia_su: f64,

    protect: i32,

    hit: bool,

    noclip: bool,

    cruise: [f64; 3],

    explode: bool,

    explode_plain: bool,

    count: u32,

    lock: Option<Id>,

    locked_before: bool,

    track: Option<Id>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub route: Route,

    pub id: u8,
    pub start: [f64; 3],
    pub target: Option<[f64; 3]>,
    pub pad: Option<[f64; 3]>,
    pub high: i32,
    pub tick: i32,
    pub climb: f64,
    pub span: f64,
    pub tower: i32,
    pub motion: [f64; 3],
    pub cruise: [f64; 3],
}

impl Missile {
    #[must_use]
    pub fn pending(payload: Payload, at: [f64; 3]) -> Self {
        Self::blank(payload, Route::Ballistic, at, Some(at), [0.0, 90.0], 20)
    }

    #[must_use]
    pub fn on_pad(payload: Payload, at: [f64; 3], pad: [i32; 3]) -> Self {
        let mut missile = Self::pending(payload, at);
        missile.pad = Some(pad.map(f64::from));
        missile
    }

    #[must_use]
    pub fn hand_held(payload: Payload, at: [f64; 3], yaw: f64, pitch: f64) -> Self {
        Self::blank(payload, Route::HandHeld, at, Some(at), [yaw, pitch], 10)
    }

    fn blank(
        payload: Payload,
        route: Route,
        pos: [f64; 3],
        pad: Option<[f64; 3]>,
        aim: [f64; 2],
        protect: i32,
    ) -> Self {
        Self {
            payload,
            route,
            pos,
            start: pos,
            target: None,
            pad,
            motion: [0.0; 3],
            aim,
            tick: -1,
            climb: 0.0,
            high: 0,
            offset: [0.0; 3],
            span: 0.0,
            tower: 0,
            jia_su: 0.0,
            protect,
            hit: false,
            noclip: false,
            cruise: [0.0; 3],
            explode: false,
            explode_plain: false,
            count: 0,
            lock: None,
            locked_before: false,
            track: None,
        }
    }

    #[must_use]
    pub fn restore(saved: &Saved, pos: [f64; 3], aim: [f64; 2]) -> Option<Self> {
        let payload = Payload::from_id(saved.id)?;
        if !finite(pos) || !finite(saved.start) || !saved.span.is_finite() {
            return None;
        }
        let mut m = Self::blank(payload, saved.route, pos, saved.pad, aim, 20);
        m.start = saved.start;
        m.target = saved.target;
        m.offset = saved.target.map_or([0.0; 3], |t| sub(t, saved.start));
        m.tick = saved.tick;
        m.climb = saved.climb;
        m.high = saved.high;
        m.span = saved.span;
        m.tower = saved.tower;
        m.jia_su = ascent(saved.tower, saved.span);
        if finite(saved.motion) && finite(saved.cruise) {
            m.motion = saved.motion;
            m.cruise = saved.cruise;
        }
        Some(m)
    }

    #[must_use]
    pub fn saved(&self) -> Saved {
        Saved {
            route: self.route,
            id: self.payload.id(),
            start: self.start,
            target: self.target,
            pad: self.pad,
            high: self.high,
            tick: self.tick,
            climb: self.climb,
            span: self.span,
            tower: self.tower,
            motion: self.motion,
            cruise: self.cruise,
        }
    }

    #[must_use]
    pub fn pos(&self) -> [f64; 3] {
        self.pos
    }

    #[must_use]
    pub fn aim(&self) -> [f64; 2] {
        self.aim
    }

    #[must_use]
    pub fn payload(&self) -> Payload {
        self.payload
    }

    #[must_use]
    pub fn flying(&self) -> bool {
        self.tick >= 0
    }

    #[must_use]
    pub fn can_lock(&self) -> bool {
        self.tick > 0
    }

    #[must_use]
    pub fn detonating(&self) -> bool {
        self.explode || self.explode_plain
    }
}
