//! The nano saber (`ItemNanoSaber`) and the armour's combat rules: absorption, EU per damage point and
//! the fall rules of the NanoSuit and QuantumSuit pieces, hazmat, and bronze armour
//! (`ItemArmorElectric#getProperties`, `ItemArmorHazmat`, `ItemArmorIC2`).

use super::worn::Potion;

/// EU per damage unit of the nano saber (`ItemNanoSaber#drainSaber`).
const SABER_EU_PER_UNIT: i32 = 8;
/// EU a hit takes from a NanoSuit piece (`discharge` at tier 2, no transfer limit).
const NANO_PIECE_LOSS: i32 = 4_800;
/// EU a saber hit takes from a QuantumSuit piece.
const QUANTUM_PIECE_LOSS: i32 = 30_000;
/// Max damage of each hazmat piece (`ItemArmorHazmat` constructor).
pub const HAZMAT_MAX: i32 = 64;

/// The nano saber: off (`active = false`) or on (the enabled item).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saber {
    Off,
    On,
}

impl Saber {
    /// `ItemNanoSaber#a(ur,yc,qx)`: on switches off; off switches on with at least 16 EU in the charge
    /// (`charge`). Switching on plays "nanosabrePower"; no EU is spent.
    pub fn right_click(self, charge: i32) -> Saber {
        match self {
            Saber::On => Saber::Off,
            Saber::Off if charge >= 16 => Saber::On,
            Saber::Off => Saber::Off,
        }
    }

    /// Mining speed on any block (`#a(ur,amq)`): 4.0 on, 1.0 off.
    pub fn dig_speed(self) -> f32 {
        match self {
            Saber::On => 4.0,
            Saber::Off => 1.0,
        }
    }

    /// Damage vs an entity (`#a(lq)`): 20 on, 4 off.
    pub fn damage(self) -> i32 {
        match self {
            Saber::On => 20,
            Saber::Off => 4,
        }
    }

    /// Units a block break drains (`#onBlockStartBreak`): 10 when on, then the break is not made by
    /// this hook.
    pub fn break_units(self) -> i32 {
        match self {
            Saber::On => 10,
            Saber::Off => 0,
        }
    }

    /// The saber after a drain: an unpaid drain (`paid` false, the charge was short) switches it off.
    pub fn after_drain(self, paid: bool) -> Saber {
        if paid {
            self
        } else {
            Saber::Off
        }
    }
}

/// EU of `units` saber damage units (`#drainSaber`: 8 EU each).
pub fn drain_eu(units: i32) -> i32 {
    units * SABER_EU_PER_UNIT
}

/// `#a(ur,md,md)`: EU an enabled saber drains for one hit on a player: 2 units per NanoSuit piece the
/// target wears (each piece also loses `hit_piece_loss`), then 5 units.
pub fn hit_drain_eu(nano_pieces: u32) -> i32 {
    drain_eu(5) + nano_pieces as i32 * drain_eu(2)
}

/// EU a saber hit takes from one NanoSuit piece: 30000 for a QuantumSuit piece, else 4800. The piece is
/// removed when it is then empty.
pub fn hit_piece_loss(quantum: bool) -> i32 {
    if quantum {
        QUANTUM_PIECE_LOSS
    } else {
        NANO_PIECE_LOSS
    }
}

/// `ItemNanoSaber#a(ur,yc,lq,int,boolean)`: units an enabled saber drains while held by a living player
/// (`enabled` is on and held). `ticker` is the IC2 tick counter: 64 units every 16 ticks in the
/// hotbar, else 16 units every 64 ticks.
pub fn hold_units(enabled: bool, in_hotbar: bool, ticker: u32) -> i32 {
    if !enabled {
        0
    } else if in_hotbar && ticker.is_multiple_of(16) {
        64
    } else if ticker.is_multiple_of(64) {
        16
    } else {
        0
    }
}

/// An armour slot, by the Java armour type: helmet 0, chestplate 1, leggings 2, boots 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Helmet,
    Chest,
    Legs,
    Boots,
}

impl Slot {
    /// `#getBaseAbsorptionRatio`: helmet 0.15, chestplate 0.4, leggings 0.3, boots 0.15.
    pub fn base_ratio(self) -> f32 {
        match self {
            Slot::Helmet => 0.15,
            Slot::Chest => 0.4,
            Slot::Legs => 0.3,
            Slot::Boots => 0.15,
        }
    }
}

/// The electric suits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit {
    Nano,
    Quantum,
}

impl Suit {
    /// `getEnergyPerDamage`: EU per armour damage point (NanoSuit 800, QuantumSuit 900).
    pub fn energy_per_damage(self) -> i32 {
        match self {
            Suit::Nano => 800,
            Suit::Quantum => 900,
        }
    }

    /// The suit's absorption ratio: NanoSuit 0.9; QuantumSuit 1.1 on the chestplate, 1.0 on the others.
    pub fn ratio(self, slot: Slot) -> f32 {
        match (self, slot) {
            (Suit::Nano, _) => 0.9,
            (Suit::Quantum, Slot::Chest) => 1.1,
            (Suit::Quantum, _) => 1.0,
        }
    }
}

/// A NanoSuit or QuantumSuit piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub suit: Suit,
    pub slot: Slot,
}

impl Piece {
    /// `nanosuit_<part>` or `quantumsuit_<part>`, part being helmet, bodyarmor, leggings or boots.
    pub fn from_id(item_id: &str) -> Option<Piece> {
        let name = item_id.strip_prefix("inrustrialcraft_2:")?;
        let (suit, part) = match name.split_once('_') {
            Some(("nanosuit", part)) => (Suit::Nano, part),
            Some(("quantumsuit", part)) => (Suit::Quantum, part),
            _ => return None,
        };
        let slot = match part {
            "helmet" => Slot::Helmet,
            "bodyarmor" => Slot::Chest,
            "leggings" => Slot::Legs,
            "boots" => Slot::Boots,
            _ => return None,
        };
        Some(Piece { suit, slot })
    }

    /// `ItemArmorElectric#getProperties`: the piece against one hit. An unblockable source gets no
    /// absorption. Otherwise the ratio is the slot's base times the suit's ratio, and the most damage
    /// the charge pays for is `25 * charge / energy per damage`. On a fall, NanoSuit boots absorb 1.0
    /// (0.875 from 8 points up) and QuantumSuit boots 1.0, both at priority 10. `damage` is the hit's
    /// points. The priority of a plain hit is not read: 0.
    pub fn protection(
        self,
        charge: i32,
        source: Source,
        unblockable: bool,
        damage: i32,
    ) -> Protection {
        let max_absorbed = 25 * charge / self.suit.energy_per_damage();
        if unblockable {
            return Protection {
                ratio: 0.0,
                priority: 0,
                max_absorbed: 0,
            };
        }
        let fall = match (self.suit, self.slot, source) {
            (Suit::Nano, Slot::Boots, Source::Fall) => Some(if damage < 8 { 1.0 } else { 0.875 }),
            (Suit::Quantum, Slot::Boots, Source::Fall) => Some(1.0),
            _ => None,
        };
        match fall {
            Some(ratio) => Protection {
                ratio,
                priority: 10,
                max_absorbed,
            },
            None => Protection {
                ratio: self.slot.base_ratio() * self.suit.ratio(self.slot),
                priority: 0,
                max_absorbed,
            },
        }
    }

    /// `#damageArmor`: EU a hit of `damage` points costs the piece's charge (no limit).
    pub fn armour_eu(self, damage: i32) -> i32 {
        damage * self.suit.energy_per_damage()
    }

    /// `#getArmorDisplay`: `round(20 x ratio)` when the charge covers one damage point, else 0.
    pub fn display(self, charge: i32) -> i32 {
        if charge < self.suit.energy_per_damage() {
            0
        } else {
            (20.0 * self.slot.base_ratio() * self.suit.ratio(self.slot)).round() as i32
        }
    }

    /// `onEntityLivingFallEvent` (boots only): the EU that cancels a fall of `distance` blocks, when the
    /// charge covers it. The points are `(int)distance - 3` at the suit's energy each. NanoSuit gives up
    /// from 8 points up; QuantumSuit does not. A fall under 3 blocks gives a negative cost, as the Java
    /// does not clamp it, and the hook spends it so. None: the fall hits.
    pub fn fall_cost(self, distance: f32, charge: i32) -> Option<i32> {
        if self.slot != Slot::Boots {
            return None;
        }
        let points = distance as i32 - 3;
        if self.suit == Suit::Nano && points >= 8 {
            return None;
        }
        let cost = points * self.suit.energy_per_damage();
        (charge >= cost).then_some(cost)
    }
}

/// What hit the player, by vanilla 1.4.7 damage source: a inFire, b onFire, c lava, d inWall, h fall
/// (the order of the `lh` fields).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    InFire,
    InWall,
    OnFire,
    Lava,
    Fall,
    Electricity,
    Radiation,
    Other,
}

/// What one piece does against one hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Protection {
    /// The share of the damage absorbed.
    pub ratio: f32,
    /// The order the engine applies the absorption in.
    pub priority: i32,
    /// The most damage it absorbs.
    pub max_absorbed: i32,
}

/// `ItemArmorHazmat#hazmatAbsorbs`: the sources a hazmat suit absorbs.
pub fn hazmat_absorbs(source: Source) -> bool {
    matches!(
        source,
        Source::InFire
            | Source::InWall
            | Source::OnFire
            | Source::Lava
            | Source::Electricity
            | Source::Radiation
    )
}

/// `ItemArmorHazmat#getProperties`: a hazmat piece against one hit. `complete` is all four hazmat
/// pieces worn, `used` the piece's damage taken, `damage` the hit's points. Boots on a fall absorb 1.0
/// (0.875 from 8 points up) at priority 10. A hazmat helmet of a complete suit absorbs all of an
/// absorbed hit, unlimited, at priority 10. Otherwise a piece absorbs 1.0 of any hit at priority 0, up to
/// `(64 - used + 1) / 2 x 25`.
pub fn hazmat_protection(
    slot: Slot,
    source: Source,
    complete: bool,
    used: i32,
    damage: i32,
) -> Protection {
    let left = HAZMAT_MAX - used;
    if slot == Slot::Boots && source == Source::Fall {
        let ratio = if damage < 8 { 1.0 } else { 0.875 };
        return Protection {
            ratio,
            priority: 10,
            max_absorbed: (left + 1) * 2 * 25,
        };
    }
    if slot == Slot::Helmet && complete && hazmat_absorbs(source) {
        return Protection {
            ratio: 1.0,
            priority: 10,
            max_absorbed: i32::MAX,
        };
    }
    Protection {
        ratio: 1.0,
        priority: 0,
        max_absorbed: (left + 1) / 2 * 25,
    }
}

/// The potion a hazmat helmet gives for a hit: (potion, ticks, amplifier). Fire or lava damage on a
/// complete suit gives 60 ticks of fire resistance at amplifier 1.
pub fn hazmat_helmet_effect(
    slot: Slot,
    source: Source,
    complete: bool,
) -> Option<(Potion, i32, i32)> {
    let fire = matches!(source, Source::InFire | Source::Lava);
    (slot == Slot::Helmet && complete && hazmat_absorbs(source) && fire).then_some((
        Potion::FireResistance,
        60,
        1,
    ))
}

/// `ItemArmorHazmat#damageArmor`: durability a hazmat piece takes for a hit of `damage` points. Boots on
/// a fall take `(damage + 1) / 2`. An absorbed hit on a complete suit takes none. Any other takes twice
/// the damage.
pub fn hazmat_wear(slot: Slot, source: Source, complete: bool, damage: i32) -> i32 {
    if slot == Slot::Boots && source == Source::Fall {
        (damage + 1) / 2
    } else if hazmat_absorbs(source) && complete {
        0
    } else {
        damage * 2
    }
}

/// `ItemArmorHazmat#onEntityLivingFallEvent` (boots): the armour damage that cancels a fall of `distance`
/// blocks, `(points + 1) / 2` for `(int)distance - 3` points, when it is 0 to `remaining` durability.
/// None: the fall hits (also from 8 points up).
pub fn hazmat_fall(distance: f32, remaining: i32) -> Option<i32> {
    let points = distance as i32 - 3;
    if points >= 8 {
        return None;
    }
    let wear = (points + 1) / 2;
    (0..=remaining).contains(&wear).then_some(wear)
}

/// `ArmorProperties.ApplyArmor`: the damage left of a hit of `damage` points, and the points each worn piece
/// pays for. Pieces of a higher priority go first; those of one priority never absorb more than all of it.
pub fn absorb(damage: f32, worn: &[Protection]) -> (f32, Vec<i32>) {
    let mut left = damage * 25.0;
    let mut paid = vec![0; worn.len()];
    let mut priorities: Vec<i32> = worn.iter().map(|piece| piece.priority).collect();
    priorities.sort_unstable_by(|a, b| b.cmp(a));
    priorities.dedup();
    for priority in priorities {
        if left <= 0.0 {
            break;
        }
        let share = |piece: &Protection| piece.ratio.min(piece.max_absorbed as f32 / left);
        let group = || {
            worn.iter()
                .enumerate()
                .filter(|(_, piece)| piece.priority == priority)
        };
        let total: f32 = group().map(|(_, piece)| share(piece)).sum();
        let scale = 1.0 / total.max(1.0);
        for (index, piece) in group() {
            let absorbed = left * share(piece) * scale;
            if absorbed > 0.0 {
                paid[index] = (absorbed / 25.0).max(1.0) as i32;
            }
        }
        left -= left * total * scale;
    }
    ((left / 25.0).max(0.0), paid)
}

/// Bronze armour points (`bronzeArmorMaterial`, IC2.java:450): helmet 3, chestplate 8, leggings 6, boots 3.
pub fn bronze_points(slot: Slot) -> i32 {
    match slot {
        Slot::Helmet => 3,
        Slot::Chest => 8,
        Slot::Legs => 6,
        Slot::Boots => 3,
    }
}

/// The share of a hit a bronze piece absorbs: its points over 25. The vanilla rule
/// (`applyArmorCalculations`: damage x (25 - total points) / 25) summed over the worn pieces.
pub fn bronze_ratio(slot: Slot) -> f32 {
    bronze_points(slot) as f32 / 25.0
}
