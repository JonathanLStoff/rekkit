//! Rules of tool: the capacitors' RF, what the igniter, chiller and transfuser take per use, and the
//! bow's arrow damage. No engine types.

/// One capacitor: what it holds, and the most RF it takes in and gives out per use (`ItemCapacitor`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacitor {
    pub capacity: u64,
    pub receive: u64,
    pub send: u64,
}

/// The capacitor an item name (`capacitor_<kind>`) is, or None for any other item.
pub fn capacitor(item: &str) -> Option<Capacitor> {
    let kind = item.strip_prefix("capacitor_")?;
    Some(match kind {
        "creative" => Capacitor {
            capacity: 100_000,
            receive: 0,
            send: 100_000,
        },
        "potato" => Capacitor {
            capacity: 32_000,
            receive: 0,
            send: 160,
        },
        "basic" => Capacitor {
            capacity: 80_000,
            receive: 200,
            send: 80,
        },
        "hardened" => Capacitor {
            capacity: 400_000,
            receive: 800,
            send: 400,
        },
        "reinforced" => Capacitor {
            capacity: 4_000_000,
            receive: 8_000,
            send: 4_000,
        },
        "resonant" => Capacitor {
            capacity: 20_000_000,
            receive: 32_000,
            send: 16_000,
        },
        _ => return None,
    })
}

/// The RF rates of an RF item (a capacitor, igniter, chiller, miner or pump; `ItemEnergyContainerBase`
/// defaults: 80,000 RF, 160 in, none out). None for any other item.
pub fn rf_rates(item: &str) -> Option<Capacitor> {
    match item {
        "igniter" | "chiller" | "miner" | "pump" => Some(Capacitor {
            capacity: 80_000,
            receive: 160,
            send: 0,
        }),
        _ => capacitor(item),
    }
}

/// RF a capacitor with `stored` takes from an offer of `offer`: up to its room and its receive rate.
pub fn accepted(cap: Capacitor, stored: u64, offer: u64) -> u64 {
    offer
        .min(cap.capacity.saturating_sub(stored))
        .min(cap.receive)
}

/// RF a capacitor with `stored` gives for a request of `request`: up to what it holds and its send rate.
pub fn given(cap: Capacitor, stored: u64, request: u64) -> u64 {
    request.min(stored).min(cap.send)
}

/// RF the igniter takes per change it makes, and its reach in blocks.
pub const IGNITER_ENERGY: u64 = 400;
pub const IGNITER_RANGE: f64 = 32.0;

/// RF the chiller takes per change it makes, and its reach in blocks.
pub const CHILLER_ENERGY: u64 = 400;
pub const CHILLER_RANGE: f64 = 32.0;

/// RF the miner takes per tick that breaks something, and its reach in blocks.
pub const MINER_ENERGY: u64 = 1;
pub const MINER_RANGE: f64 = 128.0;

/// RF the transfuser moves per use, in either mode (it has no energy of its own).
pub const TRANSFUSER_MOVE: u64 = 100_000;

/// RF the pump takes per use that moves fluid (`ItemPump`: `energyPerUse` 200), and its reach in blocks.
pub const PUMP_ENERGY: u64 = 200;
pub const PUMP_RANGE: f64 = 5.0;

/// The attack damage of a metal's equipment (the `Equipment` constructor's damage).
pub fn metal_attack(metal: &str) -> Option<f32> {
    Some(match metal {
        "copper" => 0.75,
        "tin" => 1.0,
        "silver" => 1.5,
        "lead" => 1.0,
        "nickel" => 2.5,
        "electrum" => 0.5,
        "invar" => 3.0,
        "bronze" => 2.0,
        "platinum" => 4.0,
        _ => return None,
    })
}

/// A bow's arrow damage: `1 + attack damage / 8`.
pub fn bow_arrow_damage(attack: f32) -> f32 {
    1.0 + attack / 8.0
}
