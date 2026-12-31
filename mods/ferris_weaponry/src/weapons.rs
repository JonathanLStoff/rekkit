use crate::{add_scaled, look, own_name, V3};
use rekkit_core::util::XorShift64;

pub const SMASH_WEAR: u32 = 4;
pub const SMASH_REST_TICKS: u32 = 600;
pub const FIRE_ROD_TIP_ANGLE: f64 = 27.0;
pub const FIRE_ROD_TIP_ONE_IN: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    Wood,
    Stone,
    Iron,
    Diamond,
    Gold,
}

impl Material {
    pub const ALL: [Self; 5] = [
        Self::Wood,
        Self::Stone,
        Self::Iron,
        Self::Diamond,
        Self::Gold,
    ];

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Wood => "wooden",
            Self::Stone => "stone",
            Self::Iron => "iron",
            Self::Diamond => "diamond",
            Self::Gold => "golden",
        }
    }

    pub fn damage(self) -> u32 {
        match self {
            Self::Wood | Self::Gold => 0,
            Self::Stone => 1,
            Self::Iron => 2,
            Self::Diamond => 3,
        }
    }

    pub fn uses(self) -> u32 {
        match self {
            Self::Wood => 59,
            Self::Stone => 131,
            Self::Iron => 250,
            Self::Diamond => 1561,
            Self::Gold => 32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Row {
    Spear,
    Halberd,
    Battleaxe,
    Warhammer,
    Knife,
    Flail,
    FireRod,
    Musket,
    Bayonet,
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Log,
    Cobweb,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Weapon {
    pub row: Row,
    pub material: Material,
}

impl Weapon {
    pub fn of(id: &str) -> Option<Self> {
        let name = own_name(id)?;
        let (row, material) = match name {
            "fire_rod" => (Row::FireRod, Material::Wood),
            "musket" | "blunderbuss" => (Row::Musket, Material::Iron),
            "musket_bayonet" => (Row::Bayonet, Material::Iron),
            "crossbow" | "blowgun" | "javelin" | "dynamite" => (Row::Plain, Material::Wood),
            _ => {
                let (prefix, family) = name.split_once('_')?;
                let row = match family {
                    "spear" => Row::Spear,
                    "halberd" => Row::Halberd,
                    "battleaxe" => Row::Battleaxe,
                    "warhammer" => Row::Warhammer,
                    "knife" => Row::Knife,
                    "flail" => Row::Flail,
                    _ => return None,
                };
                let material = Material::ALL.into_iter().find(|m| m.prefix() == prefix)?;
                (row, material)
            }
        };
        Some(Self { row, material })
    }

    pub fn durability(self) -> Option<u32> {
        let uses = self.material.uses();
        match self.row {
            Row::Battleaxe => Some(uses * 7 / 10),
            Row::Knife => Some(uses / 2),
            Row::FireRod => Some(1),
            Row::Plain => None,
            _ => Some(uses),
        }
    }

    pub fn damage(self, stabbing: bool) -> u32 {
        let base = match self.row {
            Row::Spear | Row::Knife | Row::Bayonet => 3,
            Row::Warhammer => 4,
            Row::Halberd => 5,
            Row::Battleaxe => 6,
            Row::Flail | Row::FireRod | Row::Musket | Row::Plain => return 1,
        };
        let plain = base + 2 * self.material.damage();
        if self.stabs(stabbing) {
            plain * 6 / 5
        } else {
            plain
        }
    }

    pub fn knockback(self, stabbing: bool) -> Option<f64> {
        let base = match self.row {
            Row::Spear | Row::Knife | Row::Bayonet => 0.2,
            Row::Halberd => 0.6,
            Row::Battleaxe | Row::Warhammer => 0.8,
            Row::Flail | Row::FireRod | Row::Musket | Row::Plain => 0.0,
        };
        let gold = if self.material == Material::Gold {
            0.2
        } else {
            0.0
        };
        let stab = if self.stabs(stabbing) { 0.6 } else { 1.0 };
        let strength = (base + gold) * stab;
        (strength > 0.0).then_some(strength)
    }

    pub fn hit_wear(self) -> u32 {
        match self.row {
            Row::FireRod => 2,
            Row::Flail | Row::Musket | Row::Plain => 0,
            _ => 1,
        }
    }

    pub fn block_wear(self) -> u32 {
        match self.row {
            Row::Halberd | Row::Battleaxe | Row::Warhammer | Row::Knife | Row::Bayonet => 2,
            _ => 0,
        }
    }

    pub fn mining_speed(self, target: Target, stabbing: bool) -> f64 {
        let stab = if self.stabs(stabbing) { 1.5 } else { 1.0 };
        match (self.row, target) {
            (Row::Halberd | Row::Knife, Target::Cobweb) => 15.0 / stab,
            (Row::Battleaxe, Target::Log) => 3.0,
            (Row::Halberd | Row::Knife | Row::Battleaxe | Row::Bayonet, _) => 1.5 / stab,
            (Row::Warhammer, _) => f64::from(2 + self.material.damage()),
            _ => 1.0,
        }
    }

    pub fn right_tool_for(self, target: Target) -> bool {
        target == Target::Cobweb && matches!(self.row, Row::Halberd | Row::Knife)
    }

    pub fn smash_power(self) -> Option<f64> {
        (self.row == Row::Warhammer).then(|| f64::from(self.damage(false)) / 2.0)
    }

    fn stabs(self, stabbing: bool) -> bool {
        stabbing && self.row == Row::Halberd
    }
}

pub fn push(strength: f64, attacker: V3, target: V3) -> V3 {
    let (x, z) = (target[0] - attacker[0], target[2] - attacker[2]);
    let far = x.hypot(z).max(f64::MIN_POSITIVE);
    [x / far * strength, 0.4, z / far * strength]
}

pub fn fire_rod_burn_ticks(rng: &mut XorShift64) -> u32 {
    240 + 20 * (rng.next_u64() % 3) as u32
}

pub fn ahead(eye: V3, (yaw, pitch): (f64, f64), angle: f64) -> V3 {
    let at = add_scaled(eye, look(yaw + angle, pitch), 1.0);
    [at[0], at[1] - 0.1, at[2]]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SmashRest {
    pub ticks: u32,
}

impl SmashRest {
    pub fn can_raise(self) -> bool {
        self.ticks == 0
    }

    pub fn tick(&mut self) {
        self.ticks = self.ticks.saturating_sub(1);
    }

    pub fn release(&mut self, weapon: Weapon, held: u32, in_water: bool) -> Option<f64> {
        let power = weapon.smash_power()?;
        let seconds = f64::from(held) / 20.0;
        let charged = (seconds * seconds + 2.0 * seconds) / 4.0 > 1.0;
        if !charged || in_water || !self.can_raise() {
            return None;
        }
        self.ticks = SMASH_REST_TICKS;
        Some(power)
    }
}
