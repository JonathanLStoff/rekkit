use super::{Keys, block_name, config_int, config_text};
use crate::palette;
use mod_api::*;

const WATER: &str = "minecraft:water";
const OASIS_SAND: &[&str] = &[
    "minecraft:sand",
    "minecraft:red_sand",
    "minecraft:red_sandstone",
];

fn chunk_origin(origin: [i32; 3]) -> (i32, i32) {
    (
        origin[0] - origin[0].rem_euclid(16),
        origin[2] - origin[2].rem_euclid(16),
    )
}

fn column_top(context: &mut dyn FeatureContext, x: i32, z: i32) -> Option<i32> {
    context.height(HeightmapType::WorldSurfaceWg, x, z)
}

fn is_water(context: &mut dyn FeatureContext, at: [i32; 3]) -> bool {
    let Some(state) = context.block(at) else {
        return false;
    };
    block_name(&*context, state) == Some(WATER)
}

fn can_grow(context: &mut dyn FeatureContext, at: [i32; 3]) -> bool {
    let below = [at[0], at[1] - 1, at[2]];
    let (Some(here), Some(under)) = (context.block(at), context.block(below)) else {
        return false;
    };
    context.is_air(here)
        && !context.is_air(under)
        && !is_water(context, below)
        && context.ensure_can_write(at)
}

pub struct MarshFeature {
    keys: Keys,
}

impl MarshFeature {
    fn grass_walk(&self, context: &mut dyn FeatureContext, x: i32, z: i32) -> bool {
        let Some(top) = column_top(context, x, z) else {
            return false;
        };
        let at = [x, top, z];
        if !can_grow(context, at) {
            return false;
        }
        let Some(key) = self.keys.get("minecraft:grass_block") else {
            return false;
        };
        let state = context.state(key);
        context.set_block(at, state, palette::flags())
    }

    fn dirt_walk(&self, context: &mut dyn FeatureContext, x: i32, z: i32) -> bool {
        let Some(top) = column_top(context, x, z) else {
            return false;
        };
        let ground = [x, top - 1, z];
        let Some(here) = context.block(ground) else {
            return false;
        };
        let natural = block_name(&*context, here).is_some_and(palette::is_natural);
        if !natural || !context.ensure_can_write(ground) {
            return false;
        }
        let Some(key) = self.keys.get("minecraft:dirt") else {
            return false;
        };
        let state = context.state(key);
        context.set_block(ground, state, palette::flags())
    }
}

impl FeatureType for MarshFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let dirt = config_text(context, "mode").as_deref() == Some("dirt");
        let walks = config_int(context, "walks").unwrap_or(0).clamp(0, 128);
        let (x0, z0) = chunk_origin(origin);
        let mut placed = false;
        for _ in 0..walks {
            let x = x0 + context.random().next_int_bound(16);
            let z = z0 + context.random().next_int_bound(16);
            placed |= if dirt {
                self.dirt_walk(context, x, z)
            } else {
                self.grass_walk(context, x, z)
            };
        }
        Ok(placed)
    }
}

pub struct OasisFeature {
    keys: Keys,
}

impl OasisFeature {
    fn convert(&self, context: &mut dyn FeatureContext, at: [i32; 3]) -> bool {
        let Some(key) = self.keys.get("minecraft:grass_block") else {
            return false;
        };
        let Some(state) = context.block(at) else {
            return false;
        };
        let sandy = block_name(&*context, state).is_some_and(|name| OASIS_SAND.contains(&name));
        if !sandy || !context.ensure_can_write(at) {
            return false;
        }
        let grass = context.state(key);
        context.set_block(at, grass, palette::flags())
    }

    fn disc(&self, context: &mut dyn FeatureContext, centre: [i32; 3], radius: i32) -> bool {
        let mut placed = false;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx * dx + dz * dz > radius * radius {
                    continue;
                }
                for dy in -2..=2 {
                    let at = [centre[0] + dx, centre[1] + dy, centre[2] + dz];
                    placed |= self.convert(context, at);
                }
            }
        }
        placed
    }

    fn try_oasis(&self, context: &mut dyn FeatureContext, x: i32, z: i32) -> bool {
        let Some(top) = column_top(context, x, z) else {
            return false;
        };
        let water = [x, top - 1, z];
        if !is_water(context, water) {
            return false;
        }
        let radius = 2 + context.random().next_int_bound(5);
        self.disc(context, [x, top - 1, z], radius)
    }
}

impl FeatureType for OasisFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let tries = config_int(context, "tries").unwrap_or(0).clamp(0, 64);
        let (x0, z0) = chunk_origin(origin);
        let mut placed = false;
        for _ in 0..tries {
            let x = x0 + context.random().next_int_bound(16);
            let z = z0 + context.random().next_int_bound(16);
            placed |= self.try_oasis(context, x, z);
        }
        Ok(placed)
    }
}

pub fn register(registrar: &mut dyn Registrar, keys: &Keys) {
    registrar.register_feature_type(
        "marsh",
        vec![
            DatapackField::required("mode", DatapackFieldKind::Text { max_len: 8 }),
            DatapackField::required("walks", DatapackFieldKind::Int { min: 1, max: 128 }),
        ],
        MarshFeature { keys: keys.clone() },
    );
    registrar.register_feature_type(
        "oasis",
        vec![DatapackField::required(
            "tries",
            DatapackFieldKind::Int { min: 1, max: 64 },
        )],
        OasisFeature { keys: keys.clone() },
    );
}
