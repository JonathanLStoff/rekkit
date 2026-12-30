use crate::altar::tiers::{layout, Need};
use crate::world::{Pos, View};

pub const BASE_CAPACITY: i32 = 10_000;

pub const BASE_BUFFER: i32 = 1_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Upgrades {
    pub speed: u32,

    pub efficiency: u32,

    pub sacrifice: u32,

    pub self_sacrifice: u32,

    pub altar_capacity: u32,

    pub dislocation: u32,

    pub orb_capacity: u32,

    pub better_capacity: u32,

    pub acceleration: u32,
}

pub fn upgrades(view: &dyn View, altar: Pos, tier: u8) -> Option<Upgrades> {
    let mut out = Upgrades::default();
    for (offset, need) in layout(tier) {
        if need != Need::UpgradeSlot {
            continue;
        }
        let pos = [
            altar[0] + offset[0],
            altar[1] + offset[1],
            altar[2] + offset[2],
        ];
        let cell = view.block(pos)?;
        let count = match cell.id.as_str() {
            "blood_magic:speed_rune" => &mut out.speed,
            "blood_magic:efficiency_rune" => &mut out.efficiency,
            "blood_magic:rune_of_sacrifice" => &mut out.sacrifice,
            "blood_magic:rune_of_self_sacrifice" => &mut out.self_sacrifice,
            "blood_magic:rune_of_augmented_capacity" => &mut out.altar_capacity,
            "blood_magic:rune_of_dislocation" => &mut out.dislocation,
            "blood_magic:rune_of_the_orb" => &mut out.orb_capacity,
            "blood_magic:rune_of_superior_capacity" => &mut out.better_capacity,
            "blood_magic:rune_of_acceleration" => &mut out.acceleration,
            _ => continue,
        };
        *count += 1;
    }
    Some(out)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Multipliers {
    pub consumption: f32,

    pub efficiency: f32,

    pub sacrifice: f32,

    pub self_sacrifice: f32,

    pub capacity: f32,

    pub dislocation: f32,

    pub orb_capacity: f32,

    pub acceleration: u32,
}

impl Upgrades {
    pub fn multipliers(&self) -> Multipliers {
        Multipliers {
            consumption: (0.2 * f64::from(self.speed)) as f32,
            efficiency: 0.85f64.powf(f64::from(self.speed)) as f32,
            sacrifice: (0.1 * f64::from(self.sacrifice)) as f32,
            self_sacrifice: (0.1 * f64::from(self.self_sacrifice)) as f32,
            capacity: (1.1f64.powf(f64::from(self.better_capacity))
                + 0.2 * f64::from(self.altar_capacity)) as f32,
            dislocation: 1.2f64.powf(f64::from(self.dislocation)) as f32,
            orb_capacity: (1.0 + 0.02 * f64::from(self.orb_capacity)) as f32,
            acceleration: self.acceleration,
        }
    }
}

impl Multipliers {
    pub fn capacity_lp(&self) -> i32 {
        (BASE_CAPACITY as f32 * self.capacity) as i32
    }

    pub fn buffer_capacity(&self) -> i32 {
        (BASE_BUFFER as f32 * self.capacity) as i32
    }
}

pub fn fit(amount: i32, limit: i32) -> i32 {
    amount.min(limit)
}
