pub const ARROW_BASE_DAMAGE: f64 = 2.0;
pub const ARROW_SPEED: f64 = 2.0;
pub const SICKLE_RADIUS: i32 = 3;

pub const VANILLA_SETS: [&str; 5] = ["wood", "stone", "iron", "diamond", "gold"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    pub knockback: [f64; 4],
    pub movement: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metal {
    pub name: &'static str,
    pub harvest: i32,
    pub uses: i32,
    pub speed: f64,
    pub damage: f64,
    pub enchant: i32,
    pub armour: i32,
    pub reduction: [i32; 4],
    pub weight: Option<Weight>,
}

pub const METALS: [Metal; 9] = [
    Metal {
        name: "copper",
        harvest: 1,
        uses: 175,
        speed: 4.0,
        damage: 0.75,
        enchant: 6,
        armour: 6,
        reduction: [1, 3, 3, 1],
        weight: None,
    },
    Metal {
        name: "tin",
        harvest: 1,
        uses: 200,
        speed: 4.5,
        damage: 1.0,
        enchant: 7,
        armour: 8,
        reduction: [1, 4, 3, 1],
        weight: None,
    },
    Metal {
        name: "silver",
        harvest: 2,
        uses: 200,
        speed: 6.0,
        damage: 1.5,
        enchant: 20,
        armour: 11,
        reduction: [2, 4, 4, 1],
        weight: None,
    },
    Metal {
        name: "lead",
        harvest: 1,
        uses: 150,
        speed: 5.0,
        damage: 1.0,
        enchant: 9,
        armour: 15,
        reduction: [2, 5, 4, 3],
        weight: Some(Weight {
            knockback: [0.25; 4],
            movement: -0.15,
        }),
    },
    Metal {
        name: "nickel",
        harvest: 2,
        uses: 300,
        speed: 6.5,
        damage: 2.5,
        enchant: 18,
        armour: 15,
        reduction: [2, 5, 5, 2],
        weight: None,
    },
    Metal {
        name: "electrum",
        harvest: 0,
        uses: 100,
        speed: 14.0,
        damage: 0.5,
        enchant: 30,
        armour: 8,
        reduction: [2, 4, 4, 2],
        weight: None,
    },
    Metal {
        name: "invar",
        harvest: 2,
        uses: 450,
        speed: 7.0,
        damage: 3.0,
        enchant: 16,
        armour: 21,
        reduction: [2, 7, 5, 2],
        weight: None,
    },
    Metal {
        name: "bronze",
        harvest: 2,
        uses: 500,
        speed: 6.0,
        damage: 2.0,
        enchant: 15,
        armour: 18,
        reduction: [3, 6, 6, 2],
        weight: None,
    },
    Metal {
        name: "platinum",
        harvest: 4,
        uses: 1700,
        speed: 9.0,
        damage: 4.0,
        enchant: 9,
        armour: 40,
        reduction: [3, 8, 6, 3],
        weight: Some(Weight {
            knockback: [0.2, 0.25, 0.25, 0.2],
            movement: -0.08,
        }),
    },
];

pub fn metal(name: &str) -> Option<&'static Metal> {
    METALS.iter().find(|m| m.name == name)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VanillaTool {
    pub name: &'static str,
    pub harvest: i32,
    pub uses: i32,
    pub speed: f64,
    pub damage: f64,
    pub enchant: i32,
}

pub const VANILLA_TOOLS: [VanillaTool; 5] = [
    VanillaTool {
        name: "wood",
        harvest: 0,
        uses: 59,
        speed: 2.0,
        damage: 0.0,
        enchant: 15,
    },
    VanillaTool {
        name: "stone",
        harvest: 1,
        uses: 131,
        speed: 4.0,
        damage: 1.0,
        enchant: 5,
    },
    VanillaTool {
        name: "iron",
        harvest: 2,
        uses: 250,
        speed: 6.0,
        damage: 2.0,
        enchant: 14,
    },
    VanillaTool {
        name: "diamond",
        harvest: 3,
        uses: 1561,
        speed: 8.0,
        damage: 3.0,
        enchant: 10,
    },
    VanillaTool {
        name: "gold",
        harvest: 0,
        uses: 32,
        speed: 12.0,
        damage: 0.0,
        enchant: 22,
    },
];

pub fn fishing_luck(harvest: i32) -> i32 {
    harvest / 2
}

pub fn fishing_speed(speed: f64) -> i32 {
    (speed / 5.0) as i32
}

pub fn bow_damage_multiplier(attack_damage: f64) -> f64 {
    1.0 + attack_damage / 8.0
}

pub fn arrow_damage(name: &str) -> Option<f64> {
    metal(name).map(|m| ARROW_BASE_DAMAGE * bow_damage_multiplier(m.damage))
}

pub fn sickle_area(centre: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = centre;
    (-SICKLE_RADIUS..=SICKLE_RADIUS)
        .flat_map(move |dx| (-SICKLE_RADIUS..=SICKLE_RADIUS).map(move |dz| [x + dx, y, z + dz]))
}
