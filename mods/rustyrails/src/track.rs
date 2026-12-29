//! What each track does to a cart that passes over it. Speeds are in blocks per tick.
//!
//! A track has one forward direction: east, or north. `along` is the cart's speed that way, so that
//! `reversed` is the only sign a rule has to look at.

use serde::{Deserialize, Serialize};

/// The game's own limit, and what a cart keeps on track that is not made for more.
pub const TOP: f64 = 0.4;
pub const HIGH_SPEED: f64 = 1.1;
/// `TrackDisembark`, `TrackDisposal`: ticks until something may board again.
pub const NO_BOARDING: u32 = 40;
/// `TrackDetectorDirection`: ticks of signal after a cart.
pub const DETECTOR_TICKS: u8 = 3;
/// Ticks a locomotive stays idle after a high-speed track slowed it.
pub const IDLE_TICKS: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gauge {
    Plain,
    Slow,
    Reinforced,
    Speed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    None,
    Boarding {
        train: bool,
    },
    Holding {
        train: bool,
    },
    Lockdown {
        train: bool,
    },
    OneWay,
    Control,
    Launcher,
    Priming,
    Junction,
    Switch,
    Wye,
    Disembark,
    Disposal,
    GatedOneWay,
    /// A booster by its push each tick.
    Booster(f64),
    SpeedBoost,
    SpeedTransition,
    Coupler,
    Decoupler,
    Detector,
    Embarking,
    Whistle,
    Locomotive,
    Limiter,
}

#[derive(Clone, Copy, Debug)]
pub struct Track {
    /// The block's name without `_track`.
    pub name: &'static str,
    pub gauge: Gauge,
    pub act: Act,
    /// Takes redstone, and hands it on along this many tiles of the same track.
    pub power: Option<u8>,
    /// The crowbar turns it round.
    pub reversible: bool,
    pub curves: bool,
    pub slopes: bool,
}

const fn track(name: &'static str, gauge: Gauge, act: Act) -> Track {
    let power = None;
    Track {
        name,
        gauge,
        act,
        power,
        reversible: false,
        curves: false,
        slopes: true,
    }
}

impl Track {
    const fn power(mut self, tiles: u8) -> Self {
        self.power = Some(tiles);
        self
    }

    const fn turns(mut self) -> Self {
        self.reversible = true;
        self
    }

    const fn curves(mut self) -> Self {
        self.curves = true;
        self
    }

    const fn flat(mut self) -> Self {
        self.slopes = false;
        self
    }

    /// Whether carts are held on it.
    pub fn locks(&self) -> bool {
        matches!(
            self.act,
            Act::Boarding { .. } | Act::Holding { .. } | Act::Lockdown { .. }
        )
    }

    /// The top speed on it. The high-speed one is for carts already going fast.
    pub fn top_speed(&self, bent: bool, near_slope: bool) -> f64 {
        match self.gauge {
            Gauge::Plain => TOP,
            Gauge::Slow => 0.12,
            Gauge::Reinforced if bent => TOP,
            Gauge::Reinforced => 0.499,
            Gauge::Speed if near_slope => 0.45,
            Gauge::Speed => HIGH_SPEED,
        }
    }
}

use Gauge::{Plain, Reinforced, Slow, Speed};

pub const TRACKS: [Track; 41] = [
    track("boarding", Plain, Act::Boarding { train: false })
        .power(0)
        .turns(),
    track("holding", Plain, Act::Holding { train: false }).power(0),
    track("oneway", Plain, Act::OneWay).power(0).turns(),
    track("control", Plain, Act::Control).power(16).turns(),
    track("launcher", Reinforced, Act::Launcher).power(0),
    track("priming", Reinforced, Act::Priming).power(0),
    track("junction", Plain, Act::Junction).flat(),
    track("switch", Plain, Act::Switch).turns().flat(),
    track("disembarking", Plain, Act::Disembark).power(0),
    track("suspended", Plain, Act::None).flat(),
    track("gated_oneway", Plain, Act::GatedOneWay)
        .power(0)
        .turns()
        .flat(),
    track("gated", Plain, Act::None).power(0).turns().flat(),
    track("slow", Slow, Act::None).curves(),
    track("slow_boost", Slow, Act::Booster(0.04)).power(8),
    track("slow_junction", Slow, Act::Junction).flat(),
    track("slow_switch", Slow, Act::Switch).turns().flat(),
    track("speed", Speed, Act::None).curves(),
    track("speed_boost", Speed, Act::SpeedBoost).power(16),
    track("speed_transition", Speed, Act::SpeedTransition)
        .power(16)
        .turns(),
    track("speed_switch", Speed, Act::Switch).turns().flat(),
    track("boarding_train", Plain, Act::Boarding { train: true })
        .power(0)
        .turns(),
    track("holding_train", Plain, Act::Holding { train: true }).power(0),
    track("coupler", Plain, Act::Coupler).power(8),
    track("decoupler", Plain, Act::Decoupler).power(8),
    track("reinforced", Reinforced, Act::None).curves(),
    track("reinforced_boost", Reinforced, Act::Booster(0.065)).power(8),
    track("reinforced_junction", Reinforced, Act::Junction).flat(),
    track("reinforced_switch", Reinforced, Act::Switch)
        .turns()
        .flat(),
    track("buffer_stop", Plain, Act::None).turns().flat(),
    track("disposal", Plain, Act::Disposal).flat(),
    track("detector_direction", Plain, Act::Detector).turns(),
    track("embarking", Plain, Act::Embarking).power(0),
    track("wye", Plain, Act::Wye).flat(),
    track("slow_wye", Slow, Act::Wye).flat(),
    track("reinforced_wye", Reinforced, Act::Wye).flat(),
    track("speed_wye", Speed, Act::Wye).flat(),
    track("lockdown", Plain, Act::Lockdown { train: false }).power(0),
    track("lockdown_train", Plain, Act::Lockdown { train: true }).power(0),
    track("whistle", Plain, Act::Whistle).power(8),
    track("locomotive", Plain, Act::Locomotive).power(8),
    track("limiter", Plain, Act::Limiter).power(8),
];

pub fn find(name: &str) -> Option<&'static Track> {
    TRACKS.iter().find(|track| track.name == name)
}

/// What a rule reads and changes of a cart on a straight piece of track.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cart {
    pub along: f64,
    pub up: f64,
    /// How far it is past the middle of the tile, forward.
    pub past: f64,
    pub high_speed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub powered: bool,
    pub reversed: bool,
}

/// What a track asks for besides a new speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish {
    /// Back to the middle of the tile.
    Centre,
    Dismount,
    /// `TrackDisposal`: the rider lands two blocks below.
    Drop,
    Launch,
    Prime,
    Couple,
    Uncouple,
    Signal,
    Board,
    Whistle,
    SetMode,
    SetSpeed,
    IdleLocomotive,
}

fn faster(along: f64, by: f64) -> f64 {
    along + by.copysign(along)
}

/// `TrackSpeed#testCartSpeedForBooster`: past 0.39 a cart turns fast, if the track ahead is safe.
fn may_turn_fast(cart: &mut Cart, safe: bool) {
    if !cart.high_speed && safe && cart.along.abs() > 0.39 {
        cart.along = TOP.copysign(cart.along);
        cart.high_speed = true;
    }
}

/// A cart passes over a track that does not hold carts. `safe` says whether high-speed track goes on
/// to both sides; `pushes` is the way out of a wall beside a booster, forward or back.
pub fn pass(act: Act, state: State, safe: bool, pushes: f64, cart: &mut Cart) -> Option<Wish> {
    let State { powered, reversed } = state;
    let forward = if reversed { -1.0 } else { 1.0 };
    match act {
        Act::OneWay if powered && cart.along * forward < 0.0 => {
            cart.along = forward * cart.along.abs() * 0.49;
            // Only one that is already past the middle is put back.
            return (cart.past * forward < -0.01).then_some(Wish::Centre);
        }
        Act::Control => {
            cart.along += if powered { -0.02 } else { 0.02 } * forward;
        }
        Act::Launcher if powered => return Some(Wish::Launch),
        Act::Priming if powered => return Some(Wish::Prime),
        Act::Disembark if powered => return Some(Wish::Dismount),
        Act::Disposal => return Some(Wish::Drop),
        // `powered` is an open gate, by redstone or by hand.
        Act::GatedOneWay if powered => cart.along = forward * cart.along.abs().max(0.2),
        Act::Booster(push) if powered => {
            cart.along = if cart.along.abs() > 0.01 {
                faster(cart.along, push)
            } else {
                cart.along + 0.02 * pushes
            };
        }
        Act::Booster(_) => {
            cart.along = if cart.along.abs() < 0.03 {
                0.0
            } else {
                cart.along * 0.5
            };
            cart.up = 0.0;
        }
        Act::SpeedBoost => {
            may_turn_fast(cart, safe);
            if powered {
                if cart.along.abs() > 0.01 {
                    cart.along = faster(cart.along, 0.06);
                }
            } else if cart.high_speed {
                cart.along *= 0.65;
                cart.up = 0.0;
                return Some(Wish::IdleLocomotive);
            } else {
                cart.along = cart.along.clamp(-0.38, 0.38);
            }
        }
        Act::SpeedTransition => {
            may_turn_fast(cart, safe);
            let back = cart.along * forward < 0.0;
            if powered && !back {
                if cart.along.abs() > 0.01 {
                    cart.along = faster(cart.along, 0.04);
                }
            } else if cart.high_speed {
                cart.up = 0.0;
                if back {
                    cart.along *= 0.65;
                    return Some(Wish::IdleLocomotive);
                }
            } else {
                cart.along = cart.along.clamp(-0.3, 0.3);
            }
        }
        Act::Coupler if powered => return Some(Wish::Couple),
        Act::Decoupler if powered => return Some(Wish::Uncouple),
        Act::Detector if cart.along * forward > 0.0 => return Some(Wish::Signal),
        Act::Embarking if powered => return Some(Wish::Board),
        Act::Whistle if powered => return Some(Wish::Whistle),
        Act::Locomotive if powered => return Some(Wish::SetMode),
        Act::Limiter if powered => return Some(Wish::SetSpeed),
        _ => {}
    }
    None
}

/// What a boarding, holding or lockdown track remembers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lock {
    /// The cart it holds or let go last, by its number.
    pub cart: Option<u128>,
    pub delay: u8,
    reset: u8,
    /// A holding track sends a cart on the way it came, here backward.
    back: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// Stands still in the middle of the tile.
    Held,
    /// Another cart is held here: this one goes on as it was.
    Free,
    Released,
}

impl Lock {
    fn delay_time(act: Act) -> u8 {
        match act {
            Act::Boarding { train: true }
            | Act::Holding { train: true }
            | Act::Lockdown { train: true } => 10,
            _ => 3,
        }
    }

    /// Whether carts go through: the sprite and the lock follow it.
    pub fn is_open(&self, powered: bool) -> bool {
        powered || self.delay > 0
    }

    /// One tick. `there` says whether the cart still exists.
    pub fn tick(&mut self, act: Act, powered: bool, there: bool) {
        if !there {
            self.cart = None;
        }
        if powered {
            self.delay = Self::delay_time(act);
        } else if self.delay > 0 {
            self.delay -= 1;
            if self.delay == 0 {
                self.cart = None;
            }
        }
        self.reset = self.reset.saturating_sub(1);
    }

    fn take(&mut self, act: Act, number: u128, along: f64) {
        self.cart = Some(number);
        if matches!(act, Act::Holding { .. }) && along.abs() > 0.01 {
            self.back = along < 0.0;
        }
    }

    /// A cart passes: it is held, or sent on.
    pub fn pass(&mut self, act: Act, state: State, number: u128, cart: &mut Cart) -> Hold {
        let other = self.cart != Some(number);
        let (train, holding) = match act {
            Act::Holding { train } => (train, true),
            Act::Boarding { train } | Act::Lockdown { train } => (train, false),
            _ => return Hold::Free,
        };
        if self.delay > 0 && train {
            // The rest of the train still passes.
            self.delay = Self::delay_time(act);
            if holding && (other || self.reset == 0) {
                self.take(act, number, cart.along);
            }
        } else if self.delay > 0 && (other || holding && self.reset == 0) {
            self.delay = 0;
            self.take(act, number, cart.along);
        }
        if holding {
            self.reset = if train { 20 } else { 10 };
        }
        if !self.is_open(state.powered) {
            if self.cart.is_none() {
                self.take(act, number, cart.along);
            }
            if self.cart != Some(number) {
                return Hold::Free;
            }
            cart.along = 0.0;
            return Hold::Held;
        }
        let boost = if cart.along.abs() > 0.005 { 0.06 } else { 0.04 };
        let back = match act {
            Act::Boarding { .. } => state.reversed,
            Act::Holding { .. } => self.back,
            _ => return Hold::Released,
        };
        cart.along += if back { -boost } else { boost };
        Hold::Released
    }
}
