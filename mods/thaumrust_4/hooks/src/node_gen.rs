use crate::worldgen::classify;
use mod_api::*;
use rekkit_hooks::machine;
use tc::node::{Biome, Site, roll};
use tc::trees::{Cell, Dice};

const KEY: &str = "Node";
const AURA: &str = "thaumrust_4:aura_node";
const KNOT: &str = "thaumrust_4:silverwood_knot";
const BLOCKS: [&str; 2] = [AURA, KNOT];
const SPAN: i32 = 5;

struct Roll<'a>(&'a mut dyn FeatureContext);

impl Dice for Roll<'_> {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        let bound = i32::try_from(bound).unwrap_or(i32::MAX);
        u32::try_from(self.0.random().next_int_bound(bound)).unwrap_or(0)
    }
}

fn count(context: &mut dyn FeatureContext, origin: [i32; 3]) -> Site {
    let mut site = Site::default();
    for dx in -SPAN..=SPAN {
        for dy in -SPAN..=SPAN {
            for dz in -SPAN..=SPAN {
                let at = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                let Some(state) = context.block(at) else {
                    continue;
                };
                if context.is_air(state) {
                    continue;
                }
                let name = context.metadata().name(state.block()).unwrap_or_default();
                match name {
                    "minecraft:water" => site.water += 1,
                    "minecraft:lava" => site.lava += 1,
                    "minecraft:stone" => site.stone += 1,
                    _ if matches!(classify(name), Cell::Leaves | Cell::Plant) => site.foliage += 1,
                    _ => {}
                }
            }
        }
    }
    site
}

pub struct NodeFeature {
    keys: Vec<(&'static str, BlockKey)>,
}

impl FeatureType for NodeFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let block = match context.config().get("block") {
            Some(DatapackValue::Text(text)) if text == "silverwood_knot" => KNOT,
            _ => AURA,
        };
        let aura = match context.config().get("aura") {
            Some(DatapackValue::Int(n)) => i32::try_from(*n).unwrap_or(0),
            _ => 0,
        };
        let rarity = match context.config().get("rarity") {
            Some(DatapackValue::Int(n)) => u32::try_from(*n).unwrap_or(1).max(1),
            _ => 1,
        };
        let mut site = count(context, origin);
        site.silverwood = block == KNOT;
        let biome = Biome {
            aura,
            tag: None,
            taint: false,
        };
        let node = roll(&mut Roll(&mut *context), biome, site, rarity);
        let mut nbt = Compound::new();
        if !machine::put(&mut nbt, KEY, &node) {
            return Ok(false);
        }
        let Some(key) = self
            .keys
            .iter()
            .find(|(known, _)| *known == block)
            .map(|(_, key)| *key)
        else {
            return Ok(false);
        };
        if !context.ensure_can_write(origin) {
            return Ok(false);
        }
        let state = context.state(key);
        context.set_block(
            origin,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
        Ok(context.block_entity(origin, nbt))
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let keys = BLOCKS
        .iter()
        .map(|name| (*name, registrar.block_key(name)))
        .collect();
    registrar.register_feature_type(
        "node",
        vec![
            DatapackField::required(
                "aura",
                DatapackFieldKind::Int {
                    min: 0,
                    max: 100_000,
                },
            ),
            DatapackField::required(
                "rarity",
                DatapackFieldKind::Int {
                    min: 1,
                    max: 100_000,
                },
            ),
            DatapackField::required("block", DatapackFieldKind::Text { max_len: 64 }),
        ],
        NodeFeature { keys },
    );
}
