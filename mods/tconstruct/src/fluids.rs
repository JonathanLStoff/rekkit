#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fluid {
    pub id: &'static str,
    pub temperature: i32,
    pub colour: u32,
    pub light: u8,
}

pub const HOT_FROM: i32 = 300;

pub const GLUE: &str = "tconstruct:molten_glue";

pub const SLIME: &str = "tconstruct:liquid_slime";

pub const FLUIDS: &[Fluid] = &[
    Fluid {
        id: "tconstruct:molten_iron",
        temperature: 600,
        colour: 0xD9D2C4,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_gold",
        temperature: 400,
        colour: 0xF2C744,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_copper",
        temperature: 550,
        colour: 0xD0703A,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_tin",
        temperature: 400,
        colour: 0xD7DCE0,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_aluminum",
        temperature: 350,
        colour: 0xC4D0D6,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_cobalt",
        temperature: 650,
        colour: 0x3C56AC,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_ardite",
        temperature: 650,
        colour: 0xC06A2A,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_manyullyn",
        temperature: 750,
        colour: 0x7A3FA0,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_bronze",
        temperature: 500,
        colour: 0xB0803F,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_alubrass",
        temperature: 350,
        colour: 0xD9B25B,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_alumite",
        temperature: 800,
        colour: 0x8E6FB5,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_steel",
        temperature: 700,
        colour: 0x8C9298,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_pig_iron",
        temperature: 610,
        colour: 0xB9A18F,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_obsidian",
        temperature: 750,
        colour: 0x2B1B47,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_glass",
        temperature: 625,
        colour: 0xCFE8EC,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_stone",
        temperature: 800,
        colour: 0x8A8680,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_emerald",
        temperature: 575,
        colour: 0x27C27A,
        light: 0,
    },
    Fluid {
        id: GLUE,
        temperature: 125,
        colour: 0xD9B36B,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_blood",
        temperature: 80,
        colour: 0x8A0F12,
        light: 0,
    },
    Fluid {
        id: "tconstruct:molten_ender",
        temperature: 500,
        colour: 0x1E6B5C,
        light: 0,
    },
    Fluid {
        id: SLIME,
        temperature: 250,
        colour: 0x5FA8E8,
        light: 0,
    },
];

pub fn find(id: &str) -> Option<&'static Fluid> {
    FLUIDS.iter().find(|fluid| fluid.id == id)
}

pub fn is_hot(id: &str) -> bool {
    find(id).is_some_and(|fluid| fluid.temperature >= HOT_FROM)
}
