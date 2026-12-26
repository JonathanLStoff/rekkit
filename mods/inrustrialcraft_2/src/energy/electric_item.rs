//! Electric items (`ElectricItem`): the charge limits of tools, armour and batteries.

/// The electric numbers of an item: `maxCharge`, `transferLimit`, `tier` and `canProvideEnergy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub max_charge: i32,
    pub transfer_limit: i32,
    pub tier: i32,
    pub provides: bool,
}

/// Every electric item.
pub const NAMES: [&str; 25] = [
    "re_battery",
    "energy_crystal",
    "lapotron_crystal",
    "mining_drill",
    "diamond_drill",
    "chainsaw",
    "electric_hoe",
    "electric_treetap",
    "mining_laser",
    "electric_wrench",
    "od_scanner",
    "ov_scanner",
    "nano_saber",
    "nanosuit_helmet",
    "nanosuit_bodyarmor",
    "nanosuit_leggings",
    "nanosuit_boots",
    "quantumsuit_helmet",
    "quantumsuit_bodyarmor",
    "quantumsuit_leggings",
    "quantumsuit_boots",
    "electric_jetpack",
    "batpack",
    "lappack",
    "nightvision_goggles",
];

/// The spec of an IC2 electric item by id. Single-use batteries are not electric and give None.
pub fn spec(item_id: &str) -> Option<Spec> {
    let name = item_id.strip_prefix("inrustrialcraft_2:")?;
    let (max_charge, transfer_limit, tier, provides) = match name {
        "re_battery" => (10_000, 100, 1, true),
        "energy_crystal" => (100_000, 250, 2, true),
        "lapotron_crystal" => (1_000_000, 600, 3, true),
        "mining_drill" => (10_000, 100, 1, false),
        "diamond_drill" => (10_000, 100, 1, false),
        "chainsaw" => (10_000, 100, 1, false),
        "electric_hoe" => (10_000, 100, 1, false),
        "electric_treetap" => (10_000, 100, 1, false),
        "mining_laser" => (200_000, 120, 2, false),
        "electric_wrench" => (12_000, 250, 1, false),
        "od_scanner" => (10_000, 50, 1, false),
        "ov_scanner" => (10_000, 50, 2, false),
        "nano_saber" => (40_000, 128, 2, false),
        "nanosuit_helmet" => (100_000, 160, 2, false),
        "nanosuit_bodyarmor" => (100_000, 160, 2, false),
        "nanosuit_leggings" => (100_000, 160, 2, false),
        "nanosuit_boots" => (100_000, 160, 2, false),
        "quantumsuit_helmet" => (1_000_000, 1_000, 3, false),
        "quantumsuit_bodyarmor" => (1_000_000, 1_000, 3, false),
        "quantumsuit_leggings" => (1_000_000, 1_000, 3, false),
        "quantumsuit_boots" => (1_000_000, 1_000, 3, false),
        "electric_jetpack" => (30_000, 60, 1, false),
        "batpack" => (60_000, 100, 1, true),
        "lappack" => (300_000, 250, 2, true),
        "nightvision_goggles" => (20_000, 200, 1, false),
        _ => return None,
    };
    Some(Spec {
        max_charge,
        transfer_limit,
        tier,
        provides,
    })
}

/// `ElectricItem#charge`: the amount of `amount` that fits into `charge`; the item's tier must not exceed `tier`.
pub fn charge(spec: Spec, charge: i32, amount: i32, tier: i32, ignore_limit: bool) -> i32 {
    if amount < 0 || spec.tier > tier {
        return 0;
    }
    let amount = if ignore_limit {
        amount
    } else {
        amount.min(spec.transfer_limit)
    };
    amount.min((spec.max_charge - charge).max(0))
}

/// `ElectricItem#discharge`: the amount taken out of `charge`, up to `amount`. The caller checks `provides`.
pub fn discharge(spec: Spec, charge: i32, amount: i32, tier: i32, ignore_limit: bool) -> i32 {
    if amount < 0 || spec.tier > tier {
        return 0;
    }
    let amount = if ignore_limit {
        amount
    } else {
        amount.min(spec.transfer_limit)
    };
    amount.min(charge.max(0))
}

/// The durability-bar fullness, from 0 to 1.
pub fn bar(spec: Spec, charge: i32) -> f32 {
    (charge as f32 / spec.max_charge as f32).clamp(0.0, 1.0)
}
