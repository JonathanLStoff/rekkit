//! What worn armour does each tick (the `#onArmorTickUpdate` of each armour class): the quantum helmet,
//! quantum leggings and boots, the jetpacks, the nightvision goggles, the solar helmet, static boots
//! and the hazmat helmet.

use crate::energy::electric_item;
use serde::{Deserialize, Serialize};

/// The potion effects the armour acts on. The hook maps effect ids to these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Potion {
    Poison,
    Wither,
    Radiation,
    Blindness,
    NightVision,
    FireResistance,
    Other,
}

/// EU of a quantum helmet refill or meal, of a quantum leggings tick cycle and of a quantum jump refill.
const QUANTUM_EU: i32 = 1_000;
/// Fuel of a combustion jetpack: max damage 18002 less 2 (`getMaxCharge`).
const JETPACK_FUEL_MAX: i32 = 18_000;
/// Item id of the electric jetpack, whose capacity is in `electric_item`.
const ELECTRIC_JETPACK: &str = "inrustrialcraft_2:electric_jetpack";
/// The electric jetpack's ceiling: 256 / 1.28, as an integer.
const ELECTRIC_MAX_HEIGHT: f64 = 200.0;
/// The world height, the ceiling of a combustion jetpack.
const WORLD_MAX_HEIGHT: f64 = 256.0;

/// Air refill of the quantum helmet: below 100 breath, 1000 EU for +200. Returns the breath added; the
/// caller spends `QUANTUM_EU`.
pub fn quantum_air(charge: i32, breath: i32) -> Option<i32> {
    (charge >= QUANTUM_EU && breath < 100).then_some(200)
}

/// Food of the quantum helmet: when food needs filling and a filled tin can is in the inventory, the can
/// is eaten for 1000 EU (the caller spends it).
pub fn quantum_eat(charge: i32, food_needs: bool, has_can: bool) -> bool {
    charge >= QUANTUM_EU && food_needs && has_can
}

/// The achievement "starveWithQHelmet": air or food at 0 or below with no refill.
pub fn starving(level: i32, refilled: bool) -> bool {
    level <= 0 && !refilled
}

/// `potionRemovalCost` times (amplifier + 1): poison and radiation 10000, wither 25000. Other effects
/// cannot be removed (0).
pub fn potion_cost(potion: Potion, amplifier: i32) -> i32 {
    let base = match potion {
        Potion::Poison | Potion::Radiation => 10_000,
        Potion::Wither => 25_000,
        _ => 0,
    };
    base * (amplifier + 1)
}

/// The helmet's cure of `effects` (potion, amplifier) in order: each costs `potion_cost` and is removed
/// when the charge, reduced as it goes, covers it. Returns the EU spent and the indices to remove.
pub fn cure(charge: i32, effects: &[(Potion, i32)]) -> (i32, Vec<usize>) {
    let mut left = charge;
    let mut removed = Vec::new();
    for (i, &(potion, amplifier)) in effects.iter().enumerate() {
        let cost = potion_cost(potion, amplifier);
        if cost > 0 && left >= cost {
            left -= cost;
            removed.push(i);
        }
    }
    (charge - left, removed)
}

/// What a hazmat helmet does on a tick: the potion (potion, ticks, amplifier) for lava, the breath an
/// air cell adds (+150 at breath 100 or less), and whether one cell is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HazmatTick {
    pub effect: Option<(Potion, i32, i32)>,
    pub breath_added: i32,
    pub use_cell: bool,
}

/// `ItemArmorHazmat#onArmorTickUpdate` (helmet): in lava, 20 ticks of fire resistance at amplifier 0.
/// Breath of 100 or less with an air cell takes the cell for +150. The refresh in liquid is not read.
pub fn hazmat_helmet_tick(in_lava: bool, breath: i32, has_cell: bool) -> HazmatTick {
    let use_cell = breath <= 100 && has_cell;
    HazmatTick {
        effect: in_lava.then_some((Potion::FireResistance, 20, 0)),
        breath_added: if use_cell { 150 } else { 0 },
        use_cell,
    }
}

/// What the player is doing, for the quantum leggings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stride {
    pub on_ground: bool,
    /// In water.
    pub swimming: bool,
    /// Horizontal speed, blocks a tick.
    pub horizontal: f64,
    pub sprinting: bool,
    pub boost_key: bool,
    /// Config `enableQuantumSpeedOnSprint`: the trigger is sprinting; when off, the boost key.
    pub sprint_trigger: bool,
    pub jump: bool,
}

/// What the leggings do on one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StrideTick {
    /// EU spent.
    pub eu: i32,
    /// Forward push.
    pub push: f64,
    /// Lift added to motion y.
    pub lift: f64,
}

/// The leggings' counter: it rises on each active tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Speed {
    pub ticks: u32,
}

/// `ItemArmorQuantumSuit` leggings tick. Active when the charge covers 1000 EU, the trigger holds, and the
/// player is on the ground above 0.1 horizontal speed or in water. The counter rises each active tick; at
/// 10 it resets and spends 1000 EU (100 a tick). An active tick pushes 0.22 forward, or 0.1 in water,
/// with a 0.1 lift in water when jump is held. The counter is kept while inactive (not read).
pub fn quantum_stride(speed: &mut Speed, charge: i32, s: &Stride) -> StrideTick {
    let trigger = if s.sprint_trigger {
        s.sprinting
    } else {
        s.boost_key
    };
    let moving = (s.on_ground && s.horizontal > 0.1) || s.swimming;
    if charge < QUANTUM_EU || !moving || !trigger {
        return StrideTick::default();
    }
    speed.ticks += 1;
    let eu = if speed.ticks >= 10 {
        speed.ticks = 0;
        QUANTUM_EU
    } else {
        0
    };
    let (push, lift) = match (s.swimming, s.jump) {
        (true, true) => (0.1, 0.1),
        (true, false) => (0.1, 0.0),
        (false, _) => (0.22, 0.0),
    };
    StrideTick { eu, push, lift }
}

/// The boots' jump charge (`jumpCharge`): 1.0 when full.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Jump {
    #[serde(default = "full_charge")]
    pub charge: f64,
}

fn full_charge() -> f64 {
    1.0
}

impl Default for Jump {
    fn default() -> Self {
        Jump { charge: 1.0 }
    }
}

/// The player's state for the boots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Airborne {
    pub on_ground: bool,
    pub motion_y: f64,
    pub in_water: bool,
    pub jump: bool,
    pub boost: bool,
}

/// What the boots do on one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leap {
    /// EU spent (a refill).
    pub eu: i32,
    /// Lift added to motion y.
    pub lift: f64,
    /// Scale of horizontal motion: 3.5 on the first jump of a charge, else 1.0.
    pub horizontal: f64,
}

/// `ItemArmorQuantumSuit` boots tick. Landing with a charge below 1 refills it to 1 for 1000 EU. Jump and
/// boost held while rising, not in water, with charge above 0: the lift is `charge x 0.3`, the charge
/// then goes to 0.75 of itself, and a first jump (charge 1) scales horizontal motion by 3.5. With the
/// keys not both held and the charge below 1, the charge drops to 0 until the next landing.
pub fn quantum_leap(state: &mut Jump, charge: i32, a: &Airborne) -> Leap {
    let mut out = Leap {
        eu: 0,
        lift: 0.0,
        horizontal: 1.0,
    };
    if a.on_ground && state.charge < 1.0 && charge >= QUANTUM_EU {
        state.charge = 1.0;
        out.eu = QUANTUM_EU;
    }
    if a.motion_y >= 0.0 && !a.in_water && a.jump && a.boost && state.charge > 0.0 {
        if state.charge == 1.0 {
            out.horizontal = 3.5;
        }
        out.lift = state.charge * 0.3;
        state.charge *= 0.75;
    } else if a.motion_y >= 0.0 && !a.in_water && !(a.jump && a.boost) && state.charge < 1.0 {
        // Java (ItemArmorQuantumSuit case 3): the reset sits inside the rising, dry gate.
        state.charge = 0.0;
    }
    out
}

/// A jetpack's mode (NBT `hoverMode`) and its toggle timer in ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Jet {
    pub hover: bool,
    pub toggle_timer: u32,
}

/// The jetpack's mode-switch: the timer counts down each tick; jump with the mode-switch key at 0 toggles
/// hover and sets the timer to 10. Returns the chat message. The countdown's place in the tick is not read.
pub fn jet_toggle(jet: &mut Jet, jump: bool, mode_key: bool) -> Option<&'static str> {
    jet.toggle_timer = jet.toggle_timer.saturating_sub(1);
    if !(jump && mode_key && jet.toggle_timer == 0) {
        return None;
    }
    jet.hover = !jet.hover;
    jet.toggle_timer = 10;
    Some(if jet.hover {
        "Hover Mode enabled."
    } else {
        "Hover Mode disabled."
    })
}

/// The jetpack fires when jump is held, or hover is on and the player falls faster than 0.35.
pub fn jet_fires(jet: &Jet, jump: bool, motion_y: f64) -> bool {
    jump || (jet.hover && motion_y < -0.35)
}

/// The inputs of one firing tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub electric: bool,
    /// Fuel units (combustion) or EU (electric).
    pub charge: i32,
    pub hover: bool,
    pub forward: bool,
    pub jump: bool,
    pub y: f64,
    pub motion_y: f64,
}

/// What a firing tick does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thrust {
    /// Fuel to spend: units, or EU when electric.
    pub fuel: i32,
    /// Horizontal push forward, when moving forward.
    pub push: f64,
    /// The new motion y.
    pub motion_y: f64,
    /// The height to cap y at, when above the ceiling.
    pub cap_y: Option<f64>,
}

fn fuel_capacity(electric: bool) -> i32 {
    if electric {
        electric_item::spec(ELECTRIC_JETPACK).map_or(0, |s| s.max_charge)
    } else {
        JETPACK_FUEL_MAX
    }
}

/// `ItemArmorJetpack#useJetpack`: None when the tank is empty. Power is 1.0 (electric 0.7), scaled down
/// below 20% of capacity (5% electric). Forward retruster is 0.15, or 0.5 hovering, plus 0.15 electric;
/// forward push is `0.4 x power x retruster x 2`. Within 25 blocks of the ceiling (200 electric, else 256)
/// power fades linearly to 0 at the ceiling, and y is capped at it. Motion y is
/// `min(motion y + power x 0.2, 0.6)`; hovering caps it at -0.1 (electric +0.1 while jump is held) but
/// never below the previous motion y. Fuel: 9 units flying, 6 hovering; electric 7 EU flying, 4 hovering.
pub fn thrust(f: &Flight) -> Option<Thrust> {
    if f.charge <= 0 {
        return None;
    }
    let (base, fade) = if f.electric { (0.7, 0.05) } else { (1.0, 0.2) };
    let low = f64::from(fuel_capacity(f.electric)) * fade;
    let mut power: f64 = base;
    if f64::from(f.charge) < low {
        power *= f64::from(f.charge) / low;
    }
    let ceiling = if f.electric {
        ELECTRIC_MAX_HEIGHT
    } else {
        WORLD_MAX_HEIGHT
    };
    if f.y > ceiling - 25.0 {
        power *= ((ceiling - f.y) / 25.0).clamp(0.0, 1.0);
    }
    let cap_y = (f.y > ceiling).then_some(ceiling);
    let push = if f.forward {
        let retruster = (if f.hover { 0.5 } else { 0.15 }) + if f.electric { 0.15 } else { 0.0 };
        0.4 * power * retruster * 2.0
    } else {
        0.0
    };
    let mut motion_y = (f.motion_y + power * 0.2).min(0.6);
    if f.hover {
        let cap = if f.electric && f.jump { 0.1 } else { -0.1 };
        motion_y = motion_y.min(cap).max(f.motion_y);
    }
    let fuel = match (f.electric, f.hover) {
        (false, false) => 9,
        (false, true) => 6,
        (true, false) => 7,
        (true, true) => 4,
    };
    Some(Thrust {
        fuel,
        push,
        motion_y,
        cap_y,
    })
}

/// What the goggles do on one tick: the EU spent (1), the potion to add (potion, ticks) and the one to remove.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sight {
    pub eu: i32,
    pub add: Option<(Potion, i32)>,
    pub remove: Option<Potion>,
}

/// `ItemArmorNightvisionGoggles#onArmorTickUpdate` (server): costs 1 EU a tick while the charge lasts. Under
/// open sky above sky light 12, blindness for 100 + (light - 13) x 50 ticks and night vision removed; at or
/// below 12, nothing. Under a roof, night vision for 250 ticks and blindness removed. Blindness and night
/// vision are the potion fields `q` and `r`, mapped by their use here (inferred, not read).
pub fn nightvision(charge: i32, sees_sky: bool, sky_light: i32) -> Option<Sight> {
    if charge < 1 {
        return None;
    }
    let none = Sight {
        eu: 1,
        add: None,
        remove: None,
    };
    Some(if !sees_sky {
        Sight {
            add: Some((Potion::NightVision, 250)),
            remove: Some(Potion::Blindness),
            ..none
        }
    } else if sky_light > 12 {
        Sight {
            add: Some((Potion::Blindness, 100 + (sky_light - 13) * 50)),
            remove: Some(Potion::NightVision),
            ..none
        }
    } else {
        none
    })
}

/// `ItemArmorSolarHelmet` tick: 1 EU a tick into the chest item, when it is electric and the sun is visible.
pub fn solar_eu(chest_electric: bool, sun_visible: bool) -> i32 {
    i32::from(chest_electric && sun_visible)
}

/// The static boots' reference point (NBT), None until the first tick.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Walk {
    pub origin: Option<(f64, f64)>,
}

/// `ItemArmorStaticBoots` tick. The chest item must be electric. The origin resets to here while riding or
/// in water, and when none is set. From 5 blocks or more away the origin resets and `min(3, (int)distance / 5)`
/// EU is charged to the chest item. Returns that EU.
pub fn static_walk(
    walk: &mut Walk,
    x: f64,
    z: f64,
    not_walking: bool,
    chest_electric: bool,
) -> i32 {
    if !chest_electric {
        return 0;
    }
    let origin = match walk.origin {
        Some(origin) if !not_walking => origin,
        _ => {
            walk.origin = Some((x, z));
            return 0;
        }
    };
    let distance = (x - origin.0).hypot(z - origin.1);
    if distance < 5.0 {
        return 0;
    }
    walk.origin = Some((x, z));
    ((distance as i32) / 5).min(3)
}
