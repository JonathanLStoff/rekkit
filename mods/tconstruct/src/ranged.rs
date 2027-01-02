#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ammo {
    Arrow,
    Bolt,
    Javelin,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangedKind {
    pub id: &'static str,
    pub parts: &'static [&'static str],
    pub minimum_draw: f32,
    pub zoom: f32,
    pub accuracy: [f32; 2],
    pub fixed_speed: Option<f32>,
    pub ammo: Option<Ammo>,
    pub base_attack: u32,
    pub damage_mod: f32,
}

pub const KINDS: &[RangedKind] = &[
    RangedKind {
        id: "shortbow",
        parts: &["bow_limb", "bowstring", "arrow_shaft", "fletching"],
        minimum_draw: 0.5,
        zoom: 1.2,
        accuracy: [1.0, 1.0],
        fixed_speed: None,
        ammo: Some(Ammo::Arrow),
        base_attack: 2,
        damage_mod: 1.0,
    },
    RangedKind {
        id: "longbow",
        parts: &["bow_limb", "bowstring", "arrow_shaft", "fletching"],
        minimum_draw: 0.5,
        zoom: 1.7,
        accuracy: [7.5, 3.33],
        fixed_speed: None,
        ammo: Some(Ammo::Arrow),
        base_attack: 3,
        damage_mod: 1.0,
    },
    RangedKind {
        id: "crossbow",
        parts: &["crossbow_limb", "crossbow_body", "bowstring"],
        minimum_draw: 0.5,
        zoom: 1.2,
        accuracy: [1.0, 1.0],
        fixed_speed: None,
        ammo: Some(Ammo::Bolt),
        base_attack: 3,
        damage_mod: 1.0,
    },
    RangedKind {
        id: "throwing_knife",
        parts: &["knife_blade", "rod"],
        minimum_draw: 0.6,
        zoom: 1.0,
        accuracy: [10.0, 1.0],
        fixed_speed: Some(2.2),
        ammo: None,
        base_attack: 2,
        damage_mod: 1.0,
    },
    RangedKind {
        id: "shuriken",
        parts: &["shuriken_blade"],
        minimum_draw: 0.5,
        zoom: 1.0,
        accuracy: [0.0, 0.0],
        fixed_speed: Some(1.9),
        ammo: None,
        base_attack: 2,
        damage_mod: 1.2,
    },
    RangedKind {
        id: "javelin",
        parts: &["javelin_head", "rod"],
        minimum_draw: 0.5,
        zoom: 1.5,
        accuracy: [2.5, 0.5],
        fixed_speed: Some(2.0),
        ammo: None,
        base_attack: 4,
        damage_mod: 1.0,
    },
];

pub fn kind(id: &str) -> Option<&'static RangedKind> {
    KINDS.iter().find(|kind| kind.id == id)
}

pub fn ammo_fill(ammo: Ammo) -> f32 {
    match ammo {
        Ammo::Arrow | Ammo::Bolt => 1.0,
        Ammo::Javelin => 0.2,
    }
}

pub fn ammo_per_craft(ammo: Ammo) -> u32 {
    match ammo {
        Ammo::Arrow | Ammo::Bolt => 4,
        Ammo::Javelin => 1,
    }
}

pub const AMMO_RECIPES: &[(Ammo, &[&str])] = &[
    (Ammo::Arrow, &["arrowhead", "arrow_shaft", "fletching"]),
    (Ammo::Bolt, &["bolt_head", "arrow_shaft", "fletching"]),
];

pub fn ammo_recipe(parts: &[&str]) -> Option<Ammo> {
    AMMO_RECIPES
        .iter()
        .find(|(_, recipe)| recipe.iter().eq(parts.iter()))
        .map(|(ammo, _)| *ammo)
}

pub fn ammo_cap(durability: u32, ammo: Ammo) -> u32 {
    let cap = (durability as f32 * ammo_fill(ammo)).ceil() as u32;
    cap.max(1)
}

pub fn ammo_fill_stack(count: u32, cap: u32, added: u32) -> (u32, u32) {
    let total = count.saturating_add(added);
    if total <= cap {
        (total, 0)
    } else {
        (cap, total - cap)
    }
}

pub fn search_rank(in_hotbar: bool, tool_ammo: bool) -> u8 {
    match (in_hotbar, tool_ammo) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

pub fn draw_ticks(limb_draw_speed: u32) -> u32 {
    limb_draw_speed
}

pub fn progress(held_ticks: u32, draw_ticks: u32) -> f32 {
    if draw_ticks == 0 {
        return 0.0;
    }
    (held_ticks as f32 / draw_ticks as f32).min(1.0)
}

pub fn can_release(progress: f32, minimum: f32) -> bool {
    progress >= minimum
}

pub fn accuracy(range: [f32; 2], progress: f32) -> f32 {
    range[0] - (range[0] - range[1]) * progress
}

pub fn launch_speed(flight_speed: f32, progress: f32) -> f32 {
    flight_speed * progress
}

pub fn damage(
    speed: f32,
    base_attack: f32,
    total_attack: f32,
    arrow: bool,
    ammo_modifier: f32,
) -> f32 {
    let mut damage = speed * base_attack + (total_attack - base_attack);
    if arrow {
        damage = (damage - total_attack / 2.0).max(0.0);
    }
    damage * ammo_modifier
}

pub fn break_chance(percent: f32) -> f32 {
    (percent / 100.0).clamp(0.0, 1.0)
}

pub fn costs_durability(unbreaking: u32, roll: &mut dyn FnMut(u32) -> u32) -> bool {
    roll(10) >= unbreaking.min(10)
}

pub fn can_shoot(amount: u32) -> bool {
    amount > 0
}
