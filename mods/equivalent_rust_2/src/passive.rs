//! The passive items' rules: the stones' feed and heal, the mind stone's experience, the talisman's
//! repair table, the watch's slow divisor and the band's radius. Pure.

/// Food below which the stones feed, and the food and health a full bar holds.
pub const FOOD_BELOW: i32 = 19;
pub const FOOD_MAX: i32 = 20;
pub const HEALTH_MAX: f32 = 20.0;
/// Fuel one heal or food point burns.
pub const FUEL_PER_HEAL: i32 = 4;
/// Half-width, in blocks, of the box the watch and the band act in.
pub const RADIUS: f64 = 10.0;
/// World ticks between a stone's active heals.
const EVERY: i64 = 10;

/// Whether an active stone acts on this world tick.
pub fn due(game_time: i64) -> bool {
    game_time.rem_euclid(EVERY) == 0
}

pub fn feeds(food: i32) -> bool {
    food < FOOD_BELOW
}

pub fn heals(health: f32) -> bool {
    health < HEALTH_MAX
}

/// One food point, capped at a full bar; the saturation gains two per point (the food's
/// `addFood` with a modifier of 1).
pub fn fed(food: i32, saturation: f32) -> (i32, f32) {
    let level = (food + 1).min(FOOD_MAX);
    let cap = f32::from(u8::try_from(level).unwrap_or(0));
    (level, (saturation + 2.0).min(cap))
}

pub fn healed(health: f32, by: f32) -> f32 {
    (health + by).min(HEALTH_MAX)
}

/// Experience points to fill `level`'s bar (the 1.2.5 curve, the same as today's).
pub fn points_to_next(level: i32) -> i32 {
    if level >= 30 {
        112 + (level - 30) * 9
    } else if level >= 15 {
        37 + (level - 15) * 5
    } else {
        7 + level * 2
    }
}

/// The total points a player holds at the start of `level`.
pub fn total_at(level: i32) -> i32 {
    (0..level).map(points_to_next).fold(0, i32::saturating_add)
}

/// The level a total of points gives, and the points into that level.
pub fn split(total: i32) -> (i32, i32) {
    let mut level = 0;
    let mut left = total.max(0);
    while left >= points_to_next(level) {
        left -= points_to_next(level);
        level += 1;
    }
    (level, left)
}

/// A right click: the stored points go to the player up to the next level, and no further.
/// Returns (stored, total) after; the points moved come out of the stone, so none are made.
pub fn give_level(stored: i32, total: i32) -> (i32, i32) {
    let (level, _) = split(total);
    let need = total_at(level + 1) - total;
    let moved = need.min(stored).max(0);
    (stored - moved, total + moved)
}

/// An active tick: one point comes from the player into the stone, if the player has one.
pub fn take_point(stored: i32, total: i32) -> Option<(i32, i32)> {
    (total > 0).then(|| (stored.saturating_add(1), total - 1))
}

/// The damage left after a mend that takes `value` off, or None when the item is not damaged enough.
pub fn mend(damage: u32, value: i32) -> Option<u32> {
    let value = u32::try_from(value).ok()?;
    (damage >= value).then(|| damage - value)
}

/// The watch's divisor for an entity's sideways motion at `charge`: i(i+1) below charge 3, else
/// i^4 + 1, with i = charge + 1.
pub fn watch_factor(charge: u8) -> f64 {
    let i = u32::from(charge) + 1;
    let divisor = if i < 4 { i * (i + 1) } else { i.pow(4) + 1 };
    f64::from(divisor)
}

/// The covalence dust a talisman repair takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dust {
    Low,
    Medium,
    High,
}

impl Dust {
    pub fn id(self) -> &'static str {
        match self {
            Dust::Low => "equivalent_rust_2:low_covalence_dust",
            Dust::Medium => "equivalent_rust_2:medium_covalence_dust",
            Dust::High => "equivalent_rust_2:high_covalence_dust",
        }
    }
}

/// The talisman's repair table: each item it mends, the damage one dust takes off, the dust.
const REPAIR: [(&str, i32, Dust); 49] = [
    ("minecraft:wooden_pickaxe", 20, Dust::Low),
    ("minecraft:wooden_shovel", 50, Dust::Low),
    ("minecraft:wooden_sword", 30, Dust::Low),
    ("minecraft:wooden_axe", 20, Dust::Low),
    ("minecraft:wooden_hoe", 30, Dust::Low),
    ("minecraft:stone_pickaxe", 44, Dust::Low),
    ("minecraft:stone_sword", 120, Dust::Low),
    ("minecraft:stone_shovel", 65, Dust::Low),
    ("minecraft:stone_axe", 44, Dust::Low),
    ("minecraft:stone_hoe", 65, Dust::Low),
    ("minecraft:iron_pickaxe", 85, Dust::Medium),
    ("minecraft:iron_shovel", 250, Dust::Medium),
    ("minecraft:iron_sword", 125, Dust::Medium),
    ("minecraft:iron_axe", 85, Dust::Medium),
    ("minecraft:iron_hoe", 125, Dust::Medium),
    ("minecraft:golden_pickaxe", 10, Dust::Medium),
    ("minecraft:golden_shovel", 25, Dust::Medium),
    ("minecraft:golden_sword", 15, Dust::Medium),
    ("minecraft:golden_axe", 10, Dust::Medium),
    ("minecraft:golden_hoe", 15, Dust::Medium),
    ("minecraft:diamond_pickaxe", 520, Dust::High),
    ("minecraft:diamond_shovel", 1550, Dust::High),
    ("minecraft:diamond_sword", 785, Dust::High),
    ("minecraft:diamond_axe", 520, Dust::High),
    ("minecraft:diamond_hoe", 785, Dust::High),
    ("minecraft:leather_helmet", 8, Dust::Low),
    ("minecraft:leather_chestplate", 6, Dust::Low),
    ("minecraft:leather_leggings", 7, Dust::Low),
    ("minecraft:leather_boots", 7, Dust::Low),
    ("minecraft:iron_helmet", 31, Dust::Medium),
    ("minecraft:iron_chestplate", 24, Dust::Medium),
    ("minecraft:iron_leggings", 26, Dust::Medium),
    ("minecraft:iron_boots", 33, Dust::Medium),
    ("minecraft:chainmail_helmet", 16, Dust::Medium),
    ("minecraft:chainmail_chestplate", 12, Dust::Medium),
    ("minecraft:chainmail_leggings", 13, Dust::Medium),
    ("minecraft:chainmail_boots", 16, Dust::Medium),
    ("minecraft:golden_helmet", 16, Dust::Medium),
    ("minecraft:golden_chestplate", 12, Dust::Medium),
    ("minecraft:golden_leggings", 13, Dust::Medium),
    ("minecraft:golden_boots", 16, Dust::Medium),
    ("minecraft:diamond_helmet", 78, Dust::High),
    ("minecraft:diamond_chestplate", 46, Dust::High),
    ("minecraft:diamond_leggings", 52, Dust::High),
    ("minecraft:diamond_boots", 64, Dust::High),
    ("minecraft:flint_and_steel", 60, Dust::Medium),
    ("minecraft:fishing_rod", 60, Dust::Low),
    ("minecraft:shears", 235, Dust::Medium),
    ("minecraft:bow", 128, Dust::Low),
];

/// The table entry of an item: the damage one dust takes off it and the dust.
pub fn repair_of(id: &str) -> Option<(i32, Dust)> {
    REPAIR
        .iter()
        .find(|(item, _, _)| *item == id)
        .map(|&(_, value, dust)| (value, dust))
}
