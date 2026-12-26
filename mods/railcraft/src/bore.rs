//! The tunnel bore's rules (`EntityTunnelBore`), without engine types. The glue reads the world and says what
//! each step found; these say what the bore does next. The three steps run in `EntityTunnelBore#j_`'s order.

use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Blocks per tick while moving (`SPEED`).
pub const SPEED: f64 = 0.03;
/// Fuel counter taken per tick while active (`spendFuel`); out of fuel at or below it (`outOfFuel`).
pub const FUEL_PER_TICK: u32 = 12;
/// Ticks between forced stops (`update % 128`).
pub const RESET_TICKS: u64 = 128;
/// Delay after a placed ballast, track or turn.
pub const DELAY_PLACED: u32 = 5;
/// Delay after a ballast check that needs one.
pub const DELAY_BALLAST: u32 = 10;
/// Delay after a dug layer.
pub const DELAY_DUG: u32 = 40;
/// Delay after a stop (a step that failed, or lava).
pub const DELAY_FAIL: u32 = 200;
/// `HARDNESS_MULTIPLER`: the layer's delay is this times the summed hardness and the head's dig modifier.
pub const HARDNESS_MULTIPLIER: f32 = 8.0;
/// Damage to a creature in front, each tick while moving (`DamageSourceBore`, 2).
pub const CREATURE_DAMAGE: f32 = 2.0;
/// Creature box: 0.8 around the point 3.3 ahead, 2 high.
pub const CREATURE_REACH: f64 = 0.8;

/// The inventory: slot 0 the head, 6 fuel, 9 ballast, 9 rails (`InventoryMapper` 1/6, 7/9, 16/9).
pub const SLOTS: usize = 25;
pub const HEAD: usize = 0;
pub const FUEL: Range<usize> = 1..7;
pub const BALLAST: Range<usize> = 7..16;
pub const RAILS: Range<usize> = 16..25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    Iron,
    Steel,
    Diamond,
}

impl Head {
    pub fn from_item(item: &str) -> Option<Head> {
        Some(match item {
            "railcraft:iron_bore_head" => Head::Iron,
            "railcraft:steel_bore_head" => Head::Steel,
            "railcraft:diamond_bore_head" => Head::Diamond,
            _ => return None,
        })
    }

    /// The uses a head takes before it is used up (its durability).
    pub fn max_wear(self) -> u32 {
        match self {
            Head::Iron => 1500,
            Head::Steel => 3000,
            Head::Diamond => 6000,
        }
    }

    /// The harvest level: stone and iron heads 2, diamond 3 (`ItemBoreHeadIron`/`Steel`/`Diamond.getHarvestLevel`).
    pub fn level(self) -> u8 {
        match self {
            Head::Iron | Head::Steel => 2,
            Head::Diamond => 3,
        }
    }

    /// The dig modifier: the layer's hardness is scaled by `2 - dig`.
    pub fn dig(self) -> f32 {
        match self {
            Head::Iron => 1.0,
            Head::Steel => 1.2,
            Head::Diamond => 1.4,
        }
    }
}

/// The layer's delay in ticks: `ceil(8 * summed hardness * (2 - dig))` (`getLayerHardness`).
pub fn layer_delay(hardness_sum: f32, head: Head) -> u32 {
    (HARDNESS_MULTIPLIER * hardness_sum * (2.0 - head.dig())).ceil() as u32
}

/// Whether a head is used up after `wear` uses (`damage > max`).
pub fn worn_out(wear: u32, head: Head) -> bool {
    wear > head.max_wear()
}

/// Whether the bore's track runs along x (east-west): the bore faces east or west (`EntityTunnelBore#j_`).
pub fn along_x(yaw: f32) -> bool {
    let radians = yaw.to_radians();
    radians.cos().abs() > radians.sin().abs()
}

/// The shape a track must have for the bore's direction (`EnumTrackMeta`).
pub fn shape(along_x: bool) -> &'static str {
    if along_x {
        "east_west"
    } else {
        "north_south"
    }
}

/// The point `offset` blocks ahead of `at` for a bore of `yaw` (`getXAhead` / `getZAhead`).
pub fn ahead(at: [f64; 2], yaw: f32, offset: f64) -> [f64; 2] {
    let radians = f64::from(yaw).to_radians();
    [
        at[0] + offset * radians.cos(),
        at[1] - offset * radians.sin(),
    ]
}

/// The bore's velocity on x and z: `SPEED` ahead while moving, else still.
pub fn velocity(moving: bool, yaw: f32) -> [f64; 2] {
    if !moving {
        return [0.0, 0.0];
    }
    let radians = f64::from(yaw).to_radians();
    [SPEED * radians.cos(), -SPEED * radians.sin()]
}

/// The columns a layer digs at (x, z), centre first: the centre line and one column on each side. A bore along
/// x digs north and south of the centre; one along z digs west and east.
pub fn columns(x: i32, z: i32, along_x: bool) -> [[i32; 2]; 3] {
    if along_x {
        [[x, z], [x, z - 1], [x, z + 1]]
    } else {
        [[x, z], [x - 1, z], [x + 1, z]]
    }
}

/// The fuel counter after a tick of the active bore (`spendFuel`).
pub fn spend(fuel: u32) -> u32 {
    fuel.saturating_sub(FUEL_PER_TICK)
}

/// Whether the fuel is down to what `outOfFuel` calls out, so the bore takes another fuel item.
pub fn out_of_fuel(fuel: u32) -> bool {
    fuel <= FUEL_PER_TICK
}

/// What the bore's steps wait on and hold (`placeBallast`, `placeRail`, `boreLayer` and the delay).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Drive {
    pub delay: u32,
    pub active: bool,
    pub ballast: bool,
    pub rail: bool,
    pub layer: bool,
}

/// The track one tile ahead of the rail step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// A rail: turned when its direction is wrong.
    Rail { turn: bool },
    /// Air, or a block that is replaced: a rail goes here.
    Open,
    /// Any other block: the bore stops.
    Blocked,
}

/// What the glue found ahead of each step this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ahead {
    /// The block under the ballast spot is solid on top, so no ballast is needed.
    pub support_below: bool,
    pub track: Track,
    /// Lava in the tunnel's box ahead.
    pub lava: bool,
    /// The layer's delay if it were dug now (`layer_delay`).
    pub layer_delay: u32,
}

/// The work a step asks the glue to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    None,
    PlaceBallast,
    PlaceRail,
    TurnRail,
    DigLayer,
}

impl Drive {
    /// One pass of the three steps. Call only while the bore has fuel. Each step runs only when no delay is
    /// running, and at most one piece of work comes back; the glue then reports it with `report`.
    pub fn steps(&mut self, ahead: Ahead) -> Act {
        if self.delay > 0 {
            return Act::None;
        }
        self.active = true;
        if self.ballast {
            self.ballast = false;
            return Act::PlaceBallast;
        }
        if !ahead.support_below {
            self.ballast = true;
            self.delay = DELAY_BALLAST;
            return Act::None;
        }
        if self.rail {
            self.rail = false;
            return Act::PlaceRail;
        }
        match ahead.track {
            Track::Rail { turn: true } => {
                self.delay = DELAY_PLACED;
                return Act::TurnRail;
            }
            Track::Rail { turn: false } => {}
            Track::Blocked => return self.stop(),
            Track::Open => {
                self.rail = true;
                self.delay = DELAY_PLACED;
                return Act::None;
            }
        }
        if self.layer {
            self.layer = false;
            return Act::DigLayer;
        }
        if ahead.lava {
            return self.stop();
        }
        self.delay = ahead.layer_delay;
        if self.delay != 0 {
            self.layer = true;
        }
        Act::None
    }

    /// Reports whether a placement or a dig worked: success sets its delay, failure stops the bore.
    pub fn report(&mut self, act: Act, ok: bool) {
        self.delay = match (act, ok) {
            (Act::PlaceBallast | Act::PlaceRail, true) => DELAY_PLACED,
            (Act::DigLayer, true) => DELAY_DUG,
            (Act::PlaceBallast | Act::PlaceRail | Act::DigLayer, false) => {
                return self.stop_quietly()
            }
            _ => return,
        };
    }

    fn stop(&mut self) -> Act {
        self.stop_quietly();
        Act::None
    }

    fn stop_quietly(&mut self) {
        self.delay = DELAY_FAIL;
        self.active = false;
    }

    /// Whether the bore moves this tick: fuel, and no delay (`hasFuel() && getDelay() == 0`).
    pub fn moving(&self, fuel: u32) -> bool {
        fuel > 0 && self.delay == 0
    }

    /// The delay counts down by one each tick.
    pub fn count_down(&mut self) {
        self.delay = self.delay.saturating_sub(1);
    }
}
