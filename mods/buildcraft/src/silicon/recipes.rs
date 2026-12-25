//! What the assembly table makes (`AssemblyRecipe.assemblyRecipes`, filled by `BuildCraftTransport`,
//! `BuildCraftSilicon.loadRecipes` and `ItemFacade.addFacade`).

/// One recipe: it takes one of each input and `mj` of laser power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    pub out: &'static str,
    pub count: u32,
    pub mj: f32,
    pub inputs: &'static [&'static str],
}

const fn recipe(out: &'static str, count: u32, mj: f32, inputs: &'static [&'static str]) -> Recipe {
    Recipe {
        out,
        count,
        mj,
        inputs,
    }
}

/// `ItemFacade.addFacade`: this many structure pipes and one block make `FACADES` facades of it.
pub const FACADE_PIPES: u32 = 3;
pub const FACADES: u32 = 6;
pub const FACADE_MJ: f32 = 8_000.0;

#[rustfmt::skip]
pub const RECIPES: &[Recipe] = &[
    recipe("buildcraft:pipe_wire_red", 8, 500.0, &["minecraft:red_dye", "minecraft:redstone", "minecraft:iron_ingot"]),
    recipe("buildcraft:pipe_wire_blue", 8, 500.0, &["minecraft:lapis_lazuli", "minecraft:redstone", "minecraft:iron_ingot"]),
    recipe("buildcraft:pipe_wire_green", 8, 500.0, &["minecraft:green_dye", "minecraft:redstone", "minecraft:iron_ingot"]),
    recipe("buildcraft:pipe_wire_yellow", 8, 500.0, &["minecraft:yellow_dye", "minecraft:redstone", "minecraft:iron_ingot"]),
    recipe("buildcraft:redstone_chipset", 1, 10_000.0, &["minecraft:redstone"]),
    recipe("buildcraft:iron_chipset", 1, 20_000.0, &["minecraft:redstone", "minecraft:iron_ingot"]),
    recipe("buildcraft:golden_chipset", 1, 40_000.0, &["minecraft:redstone", "minecraft:gold_ingot"]),
    recipe("buildcraft:diamond_chipset", 1, 80_000.0, &["minecraft:redstone", "minecraft:diamond"]),
    recipe("buildcraft:pulsating_chipset", 2, 40_000.0, &["minecraft:redstone", "minecraft:ender_pearl"]),
    recipe("buildcraft:pipe_gate", 1, 20_000.0, &["buildcraft:redstone_chipset"]),
    recipe("buildcraft:pipe_gate_autarchic", 1, 10_000.0, &["buildcraft:pipe_gate", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
    recipe("buildcraft:pipe_gate_iron_and", 1, 40_000.0, &["buildcraft:iron_chipset", "buildcraft:pipe_wire_red"]),
    recipe("buildcraft:pipe_gate_autarchic_iron_and", 1, 20_000.0, &["buildcraft:pipe_gate_iron_and", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
    recipe("buildcraft:pipe_gate_iron_or", 1, 40_000.0, &["buildcraft:iron_chipset", "buildcraft:pipe_wire_red"]),
    recipe("buildcraft:pipe_gate_autarchic_iron_or", 1, 20_000.0, &["buildcraft:pipe_gate_iron_or", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
    recipe("buildcraft:pipe_gate_gold_and", 1, 80_000.0, &["buildcraft:golden_chipset", "buildcraft:pipe_wire_red", "buildcraft:pipe_wire_blue"]),
    recipe("buildcraft:pipe_gate_autarchic_gold_and", 1, 40_000.0, &["buildcraft:pipe_gate_gold_and", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
    recipe("buildcraft:pipe_gate_gold_or", 1, 80_000.0, &["buildcraft:golden_chipset", "buildcraft:pipe_wire_red", "buildcraft:pipe_wire_blue"]),
    recipe("buildcraft:pipe_gate_autarchic_gold_or", 1, 40_000.0, &["buildcraft:pipe_gate_gold_or", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
    recipe("buildcraft:pipe_gate_diamond_and", 1, 160_000.0, &["buildcraft:diamond_chipset", "buildcraft:pipe_wire_red", "buildcraft:pipe_wire_blue", "buildcraft:pipe_wire_green", "buildcraft:pipe_wire_yellow"]),
    recipe("buildcraft:pipe_gate_autarchic_diamond_and", 1, 80_000.0, &["buildcraft:pipe_gate_diamond_and", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
    recipe("buildcraft:pipe_gate_diamond_or", 1, 160_000.0, &["buildcraft:diamond_chipset", "buildcraft:pipe_wire_red", "buildcraft:pipe_wire_blue", "buildcraft:pipe_wire_green", "buildcraft:pipe_wire_yellow"]),
    recipe("buildcraft:pipe_gate_autarchic_diamond_or", 1, 80_000.0, &["buildcraft:pipe_gate_diamond_or", "buildcraft:pulsating_chipset", "buildcraft:iron_chipset"]),
];
