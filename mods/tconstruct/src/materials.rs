#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub index: u8,
    pub id: &'static str,
    pub name: &'static str,
    pub harvest: u8,
    pub durability: u32,
    pub speed: u32,
    pub attack: u32,
    pub handle: f32,
    pub reinforced: u8,
    pub stonebound: f32,
    pub style: &'static str,
    pub colour: u32,
}

pub const MATERIALS: &[Material] = &[
    Material {
        index: 0,
        id: "wood",
        name: "Wood",
        harvest: 1,
        durability: 97,
        speed: 350,
        attack: 0,
        handle: 1.0,
        reinforced: 0,
        stonebound: 0.0,
        style: "yellow",
        colour: 7690273,
    },
    Material {
        index: 1,
        id: "stone",
        name: "Stone",
        harvest: 1,
        durability: 131,
        speed: 400,
        attack: 1,
        handle: 0.5,
        reinforced: 0,
        stonebound: 1.0,
        style: "gray",
        colour: 8355711,
    },
    Material {
        index: 2,
        id: "iron",
        name: "Iron",
        harvest: 2,
        durability: 250,
        speed: 600,
        attack: 2,
        handle: 1.3,
        reinforced: 1,
        stonebound: 0.0,
        style: "white",
        colour: 14342874,
    },
    Material {
        index: 3,
        id: "flint",
        name: "Flint",
        harvest: 1,
        durability: 171,
        speed: 525,
        attack: 2,
        handle: 0.7,
        reinforced: 0,
        stonebound: 0.0,
        style: "dark gray",
        colour: 4737096,
    },
    Material {
        index: 4,
        id: "cactus",
        name: "Cactus",
        harvest: 1,
        durability: 150,
        speed: 500,
        attack: 2,
        handle: 1.0,
        reinforced: 0,
        stonebound: -1.0,
        style: "dark green",
        colour: 1206539,
    },
    Material {
        index: 5,
        id: "bone",
        name: "Bone",
        harvest: 1,
        durability: 200,
        speed: 400,
        attack: 1,
        handle: 1.0,
        reinforced: 0,
        stonebound: 0.0,
        style: "yellow",
        colour: 15592394,
    },
    Material {
        index: 6,
        id: "obsidian",
        name: "Obsidian",
        harvest: 3,
        durability: 89,
        speed: 700,
        attack: 2,
        handle: 0.8,
        reinforced: 3,
        stonebound: 0.0,
        style: "light purple",
        colour: 11173877,
    },
    Material {
        index: 7,
        id: "netherrack",
        name: "Netherrack",
        harvest: 2,
        durability: 131,
        speed: 400,
        attack: 1,
        handle: 1.2,
        reinforced: 0,
        stonebound: 1.0,
        style: "dark red",
        colour: 8598072,
    },
    Material {
        index: 8,
        id: "slime",
        name: "Slime",
        harvest: 0,
        durability: 500,
        speed: 150,
        attack: 0,
        handle: 1.5,
        reinforced: 0,
        stonebound: 0.0,
        style: "green",
        colour: 7254117,
    },
    Material {
        index: 9,
        id: "paper",
        name: "Paper",
        harvest: 0,
        durability: 30,
        speed: 200,
        attack: 0,
        handle: 0.3,
        reinforced: 0,
        stonebound: 0.0,
        style: "white",
        colour: 16777215,
    },
    Material {
        index: 10,
        id: "cobalt",
        name: "Cobalt",
        harvest: 4,
        durability: 800,
        speed: 1400,
        attack: 3,
        handle: 1.75,
        reinforced: 2,
        stonebound: 0.0,
        style: "dark aqua",
        colour: 2324189,
    },
    Material {
        index: 11,
        id: "ardite",
        name: "Ardite",
        harvest: 4,
        durability: 500,
        speed: 800,
        attack: 3,
        handle: 2.0,
        reinforced: 0,
        stonebound: 2.0,
        style: "dark red",
        colour: 10825728,
    },
    Material {
        index: 12,
        id: "manyullyn",
        name: "Manyullyn",
        harvest: 5,
        durability: 1200,
        speed: 900,
        attack: 4,
        handle: 2.5,
        reinforced: 0,
        stonebound: 0.0,
        style: "dark purple",
        colour: 7551141,
    },
    Material {
        index: 13,
        id: "copper",
        name: "Copper",
        harvest: 1,
        durability: 180,
        speed: 500,
        attack: 2,
        handle: 1.15,
        reinforced: 0,
        stonebound: 0.0,
        style: "red",
        colour: 13394960,
    },
    Material {
        index: 14,
        id: "bronze",
        name: "Bronze",
        harvest: 2,
        durability: 550,
        speed: 800,
        attack: 2,
        handle: 1.3,
        reinforced: 1,
        stonebound: 0.0,
        style: "gold",
        colour: 13277526,
    },
    Material {
        index: 15,
        id: "alumite",
        name: "Alumite",
        harvest: 4,
        durability: 700,
        speed: 800,
        attack: 3,
        handle: 1.3,
        reinforced: 2,
        stonebound: 0.0,
        style: "light purple",
        colour: 16754665,
    },
    Material {
        index: 16,
        id: "steel",
        name: "Steel",
        harvest: 4,
        durability: 750,
        speed: 1000,
        attack: 4,
        handle: 1.3,
        reinforced: 2,
        stonebound: 0.0,
        style: "gray",
        colour: 10526880,
    },
    Material {
        index: 17,
        id: "blue_slime",
        name: "Blue Slime",
        harvest: 0,
        durability: 1200,
        speed: 150,
        attack: 0,
        handle: 2.0,
        reinforced: 0,
        stonebound: 0.0,
        style: "aqua",
        colour: 6729392,
    },
    Material {
        index: 18,
        id: "pig_iron",
        name: "Pig Iron",
        harvest: 3,
        durability: 250,
        speed: 600,
        attack: 2,
        handle: 1.3,
        reinforced: 1,
        stonebound: 0.0,
        style: "red",
        colour: 15771812,
    },
];

pub fn find(id: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|material| material.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BowLimb {
    pub index: u8,
    pub draw_speed: u32,
    pub max_speed: f32,
}

pub const BOW_LIMBS: &[BowLimb] = &[
    BowLimb {
        index: 0,
        draw_speed: 18,
        max_speed: 3.0,
    },
    BowLimb {
        index: 1,
        draw_speed: 90,
        max_speed: 1.0,
    },
    BowLimb {
        index: 2,
        draw_speed: 54,
        max_speed: 5.2,
    },
    BowLimb {
        index: 3,
        draw_speed: 90,
        max_speed: 1.0,
    },
    BowLimb {
        index: 4,
        draw_speed: 20,
        max_speed: 3.4,
    },
    BowLimb {
        index: 5,
        draw_speed: 38,
        max_speed: 3.0,
    },
    BowLimb {
        index: 6,
        draw_speed: 109,
        max_speed: 1.0,
    },
    BowLimb {
        index: 7,
        draw_speed: 80,
        max_speed: 1.0,
    },
    BowLimb {
        index: 8,
        draw_speed: 28,
        max_speed: 4.2,
    },
    BowLimb {
        index: 9,
        draw_speed: 10,
        max_speed: 1.1,
    },
    BowLimb {
        index: 10,
        draw_speed: 45,
        max_speed: 5.3,
    },
    BowLimb {
        index: 11,
        draw_speed: 55,
        max_speed: 4.9,
    },
    BowLimb {
        index: 12,
        draw_speed: 50,
        max_speed: 5.0,
    },
    BowLimb {
        index: 13,
        draw_speed: 40,
        max_speed: 4.9,
    },
    BowLimb {
        index: 14,
        draw_speed: 45,
        max_speed: 5.1,
    },
    BowLimb {
        index: 15,
        draw_speed: 45,
        max_speed: 5.0,
    },
    BowLimb {
        index: 16,
        draw_speed: 60,
        max_speed: 5.5,
    },
    BowLimb {
        index: 17,
        draw_speed: 21,
        max_speed: 4.0,
    },
    BowLimb {
        index: 18,
        draw_speed: 42,
        max_speed: 5.2,
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrowHead {
    pub index: u8,
    pub mass: f32,
    pub break_chance: f32,
}

pub const ARROW_HEADS: &[ArrowHead] = &[
    ArrowHead {
        index: 0,
        mass: 0.69,
        break_chance: 0.5,
    },
    ArrowHead {
        index: 1,
        mass: 2.05,
        break_chance: 1.0,
    },
    ArrowHead {
        index: 2,
        mass: 3.3,
        break_chance: 0.8,
    },
    ArrowHead {
        index: 3,
        mass: 1.325,
        break_chance: 1.0,
    },
    ArrowHead {
        index: 4,
        mass: 0.76,
        break_chance: 1.0,
    },
    ArrowHead {
        index: 5,
        mass: 1.69,
        break_chance: 1.0,
    },
    ArrowHead {
        index: 6,
        mass: 2.4,
        break_chance: 1.0,
    },
    ArrowHead {
        index: 7,
        mass: 1.5,
        break_chance: 1.3,
    },
    ArrowHead {
        index: 8,
        mass: 0.22,
        break_chance: 0.0,
    },
    ArrowHead {
        index: 9,
        mass: 0.69,
        break_chance: 10.0,
    },
    ArrowHead {
        index: 10,
        mass: 3.0,
        break_chance: 2.0,
    },
    ArrowHead {
        index: 11,
        mass: 1.25,
        break_chance: 2.0,
    },
    ArrowHead {
        index: 12,
        mass: 2.25,
        break_chance: 1.0,
    },
    ArrowHead {
        index: 13,
        mass: 2.7,
        break_chance: 1.1,
    },
    ArrowHead {
        index: 14,
        mass: 3.2,
        break_chance: 1.2,
    },
    ArrowHead {
        index: 15,
        mass: 1.1,
        break_chance: 0.7,
    },
    ArrowHead {
        index: 16,
        mass: 3.6,
        break_chance: 0.9,
    },
    ArrowHead {
        index: 17,
        mass: 0.22,
        break_chance: 0.0,
    },
    ArrowHead {
        index: 18,
        mass: 3.0,
        break_chance: 0.5,
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bowstring {
    pub index: u8,
    pub value: u32,
    pub durability: f32,
    pub draw_speed: f32,
    pub flight_speed: f32,
    pub colour: u32,
}

pub const BOWSTRINGS: &[Bowstring] = &[Bowstring {
    index: 0,
    value: 2,
    durability: 1.0,
    draw_speed: 1.0,
    flight_speed: 1.0,
    colour: 15658734,
}];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fletching {
    pub index: u8,
    pub value: u32,
    pub accuracy: f32,
    pub break_chance: f32,
    pub modifier: f32,
    pub colour: u32,
}

pub const FLETCHINGS: &[Fletching] = &[
    Fletching {
        index: 0,
        value: 2,
        accuracy: 95.0,
        break_chance: 0.05,
        modifier: 1.0,
        colour: 16777215,
    },
    Fletching {
        index: 2,
        value: 2,
        accuracy: 100.0,
        break_chance: 0.005,
        modifier: 0.8,
        colour: 8570995,
    },
    Fletching {
        index: 3,
        value: 2,
        accuracy: 100.0,
        break_chance: 0.005,
        modifier: 0.8,
        colour: 7653575,
    },
    Fletching {
        index: 4,
        value: 2,
        accuracy: 98.0,
        break_chance: 0.02,
        modifier: 1.4,
        colour: 7661767,
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrowShaft {
    pub index: u8,
    pub mass: f32,
    pub flight: f32,
    pub ratio: f32,
    pub colour: u32,
}

pub const ARROW_SHAFTS: &[ArrowShaft] = &[
    ArrowShaft {
        index: 0,
        mass: 1.0,
        flight: 1.0,
        ratio: 0.15,
        colour: 8807718,
    },
    ArrowShaft {
        index: 1,
        mass: 0.95,
        flight: 1.8,
        ratio: 0.02,
        colour: 15591103,
    },
    ArrowShaft {
        index: 2,
        mass: 1.5,
        flight: 0.5,
        ratio: 0.66,
        colour: 13107079,
    },
    ArrowShaft {
        index: 3,
        mass: 1.2,
        flight: 0.9,
        ratio: 0.08,
        colour: 16773933,
    },
];

pub const ITEMS: &[(&str, &str, u32)] = &[
    ("minecraft:iron_ingot", "iron", 2),
    ("minecraft:iron_nugget", "iron", 1),
    ("minecraft:stone", "stone", 2),
    ("minecraft:cobblestone", "stone", 2),
    ("minecraft:flint", "flint", 2),
    ("minecraft:slime_ball", "slime", 2),
    ("minecraft:paper", "paper", 2),
    ("minecraft:bone", "bone", 2),
    ("tconstruct:cobalt_ingot", "cobalt", 2),
    ("tconstruct:ardite_ingot", "ardite", 2),
    ("tconstruct:manyullyn_ingot", "manyullyn", 2),
    ("minecraft:copper_ingot", "copper", 2),
    ("tconstruct:bronze_ingot", "bronze", 2),
    ("tconstruct:alumite_ingot", "alumite", 2),
    ("tconstruct:steel_ingot", "steel", 2),
    ("tconstruct:pig_iron_ingot", "pig_iron", 2),
    ("tconstruct:obsidian_ingot", "obsidian", 2),
    ("tconstruct:blue_slime_crystal", "blue_slime", 2),
    ("tconstruct:cobalt_nugget", "cobalt", 1),
    ("tconstruct:ardite_nugget", "ardite", 1),
    ("tconstruct:manyullyn_nugget", "manyullyn", 1),
    ("minecraft:copper_nugget", "copper", 1),
    ("tconstruct:bronze_nugget", "bronze", 1),
    ("tconstruct:alumite_nugget", "alumite", 1),
    ("tconstruct:steel_nugget", "steel", 1),
    ("tconstruct:pig_iron_nugget", "pig_iron", 1),
    ("tconstruct:obsidian_nugget", "obsidian", 1),
];

pub const TAGS: &[(&str, &str, u32)] = &[
    ("c:ingots/iron", "iron", 2),
    ("c:nuggets/iron", "iron", 1),
    ("c:ingots/copper", "copper", 2),
    ("c:nuggets/copper", "copper", 1),
    ("c:ingots/bronze", "bronze", 2),
    ("c:ingots/steel", "steel", 2),
    ("c:ingots/cobalt", "cobalt", 2),
    ("c:nuggets/cobalt", "cobalt", 1),
    ("c:ingots/ardite", "ardite", 2),
    ("c:ingots/manyullyn", "manyullyn", 2),
    ("c:ingots/alumite", "alumite", 2),
    ("c:ingots/obsidian", "obsidian", 2),
    ("c:ingots/pig_iron", "pig_iron", 2),
];

pub fn from_item(id: &str, tags: &[&str]) -> Option<(&'static str, u32)> {
    ITEMS
        .iter()
        .find(|row| row.0 == id)
        .or_else(|| TAGS.iter().find(|row| tags.contains(&row.0)))
        .map(|row| (row.1, row.2))
}

pub fn value_of(material: &str) -> Option<u32> {
    ITEMS
        .iter()
        .chain(TAGS.iter())
        .find(|row| row.1 == material)
        .map(|row| row.2)
}
