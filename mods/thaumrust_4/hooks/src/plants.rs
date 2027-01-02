use mod_api::*;

pub const ID: &str = "thaumrust_4";

const PLANTS: [(&str, &[&str]); 4] = [
    ("cinderpearl", &["minecraft:sand", "minecraft:red_sand"]),
    ("shimmerleaf", &["minecraft:grass_block", "minecraft:dirt"]),
    ("vishroom", &["minecraft:grass_block", "minecraft:dirt"]),
    ("ethereal_bloom", &[]),
];

pub fn id_at(level: &dyn LevelHost, pos: [i32; 3]) -> &str {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state))
        .unwrap_or("")
}

pub struct Plant(pub &'static [&'static str]);

#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        let below = id_at(level, [x, y - 1, z]);
        Some(if self.0.is_empty() {
            crate::ground::is_support(below)
        } else {
            self.0.contains(&below)
        })
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    for (name, soil) in PLANTS {
        let block = registrar.block_key(&format!("{ID}:{name}"));
        registrar.block_part(block, Plant(soil));
    }
}
