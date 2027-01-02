#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Melt {
    pub fluid: &'static str,
    pub amount: u32,
    pub temperature: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuel {
    pub fluid: &'static str,
    pub temperature: u32,
    pub duration: u32,
    pub drain: u32,
}

pub const COOLEST_MELT: i32 = 75;
pub const START_TEMPERATURE: u32 = 20;
pub const HEAT_SCALE: u32 = 100;

pub const FUELS: &[Fuel] = &[Fuel {
    fluid: "minecraft:lava",
    temperature: 1300,
    duration: 80,
    drain: 15,
}];

const METALS: &[(&str, &str, i32)] = &[
    ("iron", "tconstruct:molten_iron", 600),
    ("gold", "tconstruct:molten_gold", 400),
    ("copper", "tconstruct:molten_copper", 550),
    ("tin", "tconstruct:molten_tin", 400),
    ("aluminum", "tconstruct:molten_aluminum", 350),
    ("cobalt", "tconstruct:molten_cobalt", 650),
    ("ardite", "tconstruct:molten_ardite", 650),
    ("manyullyn", "tconstruct:molten_manyullyn", 750),
    ("bronze", "tconstruct:molten_bronze", 500),
    ("alubrass", "tconstruct:molten_alubrass", 350),
    ("alumite", "tconstruct:molten_alumite", 800),
    ("steel", "tconstruct:molten_steel", 700),
    ("pig_iron", "tconstruct:molten_pig_iron", 610),
];

const ORE_KINDS: &[(&str, u32)] = &[("ingots", 144), ("ores", 288), ("storage_blocks", 1296)];

const ITEMS: &[(&str, Melt)] = &[
    (
        "tconstruct:meatblock",
        Melt {
            fluid: "tconstruct:molten_blood",
            amount: 5,
            temperature: 200,
        },
    ),
    (
        "tconstruct:strange_food",
        Melt {
            fluid: "tconstruct:molten_blood",
            amount: 160,
            temperature: 80,
        },
    ),
    (
        "tconstruct:stone_shard",
        Melt {
            fluid: "tconstruct:molten_stone",
            amount: 4,
            temperature: 800,
        },
    ),
    (
        "tconstruct:iron_shard",
        Melt {
            fluid: "tconstruct:molten_iron",
            amount: 72,
            temperature: 600,
        },
    ),
    (
        "tconstruct:obsidian_shard",
        Melt {
            fluid: "tconstruct:molten_obsidian",
            amount: 72,
            temperature: 750,
        },
    ),
    (
        "tconstruct:cobalt_shard",
        Melt {
            fluid: "tconstruct:molten_cobalt",
            amount: 72,
            temperature: 650,
        },
    ),
    (
        "tconstruct:ardite_shard",
        Melt {
            fluid: "tconstruct:molten_ardite",
            amount: 72,
            temperature: 650,
        },
    ),
    (
        "tconstruct:manyullyn_shard",
        Melt {
            fluid: "tconstruct:molten_manyullyn",
            amount: 72,
            temperature: 750,
        },
    ),
    (
        "tconstruct:copper_shard",
        Melt {
            fluid: "tconstruct:molten_copper",
            amount: 72,
            temperature: 550,
        },
    ),
    (
        "tconstruct:bronze_shard",
        Melt {
            fluid: "tconstruct:molten_bronze",
            amount: 72,
            temperature: 500,
        },
    ),
    (
        "tconstruct:alumite_shard",
        Melt {
            fluid: "tconstruct:molten_alumite",
            amount: 72,
            temperature: 800,
        },
    ),
    (
        "tconstruct:steel_shard",
        Melt {
            fluid: "tconstruct:molten_steel",
            amount: 72,
            temperature: 700,
        },
    ),
    (
        "tconstruct:glue",
        Melt {
            fluid: "tconstruct:molten_glue",
            amount: 144,
            temperature: 125,
        },
    ),
    (
        "minecraft:ender_pearl",
        Melt {
            fluid: "tconstruct:molten_ender",
            amount: 250,
            temperature: 500,
        },
    ),
    (
        "tconstruct:ender_block",
        Melt {
            fluid: "tconstruct:molten_ender",
            amount: 1000,
            temperature: 550,
        },
    ),
    (
        "minecraft:ice",
        Melt {
            fluid: "minecraft:water",
            amount: 1000,
            temperature: 75,
        },
    ),
    (
        "minecraft:packed_ice",
        Melt {
            fluid: "minecraft:water",
            amount: 500,
            temperature: 75,
        },
    ),
    (
        "minecraft:snow_block",
        Melt {
            fluid: "minecraft:water",
            amount: 250,
            temperature: 75,
        },
    ),
    (
        "minecraft:iron_ore",
        Melt {
            fluid: "tconstruct:molten_iron",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "minecraft:gold_ore",
        Melt {
            fluid: "tconstruct:molten_gold",
            amount: 288,
            temperature: 400,
        },
    ),
    (
        "minecraft:iron_block",
        Melt {
            fluid: "tconstruct:molten_iron",
            amount: 1296,
            temperature: 600,
        },
    ),
    (
        "minecraft:gold_block",
        Melt {
            fluid: "tconstruct:molten_gold",
            amount: 1296,
            temperature: 400,
        },
    ),
    (
        "minecraft:obsidian",
        Melt {
            fluid: "tconstruct:molten_obsidian",
            amount: 288,
            temperature: 800,
        },
    ),
    (
        "minecraft:glass",
        Melt {
            fluid: "tconstruct:molten_glass",
            amount: 1000,
            temperature: 625,
        },
    ),
    (
        "minecraft:glass_pane",
        Melt {
            fluid: "tconstruct:molten_glass",
            amount: 250,
            temperature: 625,
        },
    ),
    (
        "tconstruct:clear_glass",
        Melt {
            fluid: "tconstruct:molten_glass",
            amount: 1000,
            temperature: 500,
        },
    ),
    (
        "tconstruct:clear_glass_pane",
        Melt {
            fluid: "tconstruct:molten_glass",
            amount: 250,
            temperature: 350,
        },
    ),
    (
        "minecraft:cobblestone",
        Melt {
            fluid: "tconstruct:molten_stone",
            amount: 18,
            temperature: 800,
        },
    ),
    (
        "minecraft:stone_bricks",
        Melt {
            fluid: "tconstruct:molten_stone",
            amount: 18,
            temperature: 800,
        },
    ),
    (
        "minecraft:end_stone",
        Melt {
            fluid: "tconstruct:molten_ender",
            amount: 5760,
            temperature: 800,
        },
    ),
    (
        "minecraft:emerald",
        Melt {
            fluid: "tconstruct:molten_emerald",
            amount: 640,
            temperature: 525,
        },
    ),
    (
        "minecraft:emerald_block",
        Melt {
            fluid: "tconstruct:molten_emerald",
            amount: 5760,
            temperature: 800,
        },
    ),
    (
        "tconstruct:crafted_soil",
        Melt {
            fluid: "tconstruct:molten_stone",
            amount: 36,
            temperature: 600,
        },
    ),
    (
        "tconstruct:iron_gravel_ore",
        Melt {
            fluid: "tconstruct:molten_iron",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "tconstruct:gold_gravel_ore",
        Melt {
            fluid: "tconstruct:molten_gold",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "tconstruct:copper_gravel_ore",
        Melt {
            fluid: "tconstruct:molten_copper",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "tconstruct:tin_gravel_ore",
        Melt {
            fluid: "tconstruct:molten_tin",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "tconstruct:aluminum_gravel_ore",
        Melt {
            fluid: "tconstruct:molten_aluminum",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "tconstruct:cobalt_gravel_ore",
        Melt {
            fluid: "tconstruct:molten_cobalt",
            amount: 288,
            temperature: 600,
        },
    ),
    (
        "tconstruct:glue_block",
        Melt {
            fluid: "tconstruct:molten_glue",
            amount: 1296,
            temperature: 250,
        },
    ),
    (
        "minecraft:gold_ingot",
        Melt {
            fluid: "tconstruct:molten_gold",
            amount: 144,
            temperature: 380,
        },
    ),
    (
        "minecraft:gold_nugget",
        Melt {
            fluid: "tconstruct:molten_gold",
            amount: 16,
            temperature: 380,
        },
    ),
];

fn metal_entry(metal: &str) -> Option<(&'static str, i32)> {
    METALS
        .iter()
        .find(|(name, _, _)| *name == metal)
        .map(|(_, fluid, temperature)| (*fluid, *temperature))
}

fn ore_melt(key: &str) -> Option<Melt> {
    let (kind, metal) = key.strip_prefix("c:")?.split_once('/')?;
    let &(_, amount) = ORE_KINDS.iter().find(|(name, _)| *name == kind)?;
    let (fluid, temperature) = metal_entry(metal)?;
    Some(Melt {
        fluid,
        amount,
        temperature,
    })
}

pub fn find(key: &str) -> Option<Melt> {
    match ITEMS.iter().find(|(id, _)| *id == key) {
        Some((_, melt)) => Some(*melt),
        None => ore_melt(key),
    }
}

pub fn fuel(fluid: &str) -> Option<&'static Fuel> {
    FUELS.iter().find(|fuel| fuel.fluid == fluid)
}

pub fn melt_point(melt: &Melt) -> u32 {
    let degrees = if melt.temperature <= 20 {
        COOLEST_MELT
    } else {
        melt.temperature
    };
    u32::try_from(degrees).unwrap_or(0).saturating_mul(10)
}

pub fn heat_step(heat: u32, internal: u32, melt: &Melt) -> u32 {
    heat.saturating_add(internal)
        .min(melt_point(melt).saturating_mul(HEAT_SCALE))
}

pub fn is_melted(heat: u32, melt: &Melt) -> bool {
    heat >= melt_point(melt).saturating_mul(HEAT_SCALE)
}
