pub(crate) mod bushes;
mod island;
mod sapling;

use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    let soil = r.block_key("tconstruct:crafted_soil");
    let grass = r.block_key("tconstruct:slime_grass");
    let fluid = r.block_key("tconstruct:liquid_slime");
    let air = r.block_key("minecraft:air");
    let tuft = r.block_key("tconstruct:slime_grass_tall");
    let trunk = r.block_key("tconstruct:congealed_slime");
    let leaf = r.block_key("tconstruct:slime_leaves");
    r.register_feature_type(
        "tconstruct:slime_island",
        Vec::new(),
        island::SlimeIsland {
            soil,
            grass,
            fluid,
            air,
            tuft,
            trunk,
            leaf,
        },
    );
    bushes::register(r);
    sapling::register(r);
}
