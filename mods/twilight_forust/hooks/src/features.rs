use mod_api::*;
use std::cell::RefCell;
use twilight_forust::trees::{Cell, Dice, Pos, View, add};
use twilight_forust::world::small::canopy_mushroom::{self, Props};
use twilight_forust::world::small::{
    cave_stalactite, foundation, hanging_roots, hut, monolith, plant_roots, stalagmite,
    stone_circle, well, wood_roots,
};

const BLOCKS: &[&str] = &[
    "minecraft:mossy_cobblestone",
    "minecraft:stone",
    "minecraft:stone_bricks",
    "twilight_forust:root_strands",
    "twilight_forust:roots",
    "minecraft:water",
    "minecraft:oak_fence",
    "minecraft:oak_planks",
    "minecraft:oak_slab",
    "minecraft:oak_stairs",
    "minecraft:bricks",
    "twilight_forust:firefly",
    "minecraft:air",
    "minecraft:chest",
    "minecraft:spawner",
    "minecraft:obsidian",
    "minecraft:lapis_block",
    "minecraft:brown_mushroom_block",
    "minecraft:red_mushroom_block",
];

const SMALL_SIX: [Shape; 6] = [
    Shape::Circle,
    Shape::Well,
    Shape::Hut,
    Shape::Stalagmite,
    Shape::Foundation,
    Shape::Monolith,
];

const DRUID: &str = "twilight_forust:skeleton_druid";

#[derive(Clone, Copy)]
enum Shape {
    Pick,
    Circle,
    Stalagmite,
    Roots,
    PlantRoots,
    WoodRoots,
    Stalactite,
    Well,
    Foundation,
    Monolith,
    Hut,
    Mushroom,
}

type Block = (Pos, &'static str, Props);

struct Probe<'a> {
    context: RefCell<&'a mut dyn FeatureContext>,
    origin: Pos,
}

pub fn in_ring(a: Pos, b: Pos) -> bool {
    (a[0] >> 4).abs_diff(b[0] >> 4) <= 1 && (a[2] >> 4).abs_diff(b[2] >> 4) <= 1
}

fn classify(name: &str) -> Cell {
    match name {
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Cell::Air,
        "minecraft:short_grass"
        | "minecraft:grass"
        | "minecraft:tall_grass"
        | "minecraft:fern"
        | "minecraft:large_fern"
        | "minecraft:dead_bush"
        | "minecraft:snow" => Cell::Plant,
        "minecraft:dirt"
        | "minecraft:coarse_dirt"
        | "minecraft:rooted_dirt"
        | "minecraft:grass_block"
        | "minecraft:podzol"
        | "minecraft:mycelium"
        | "minecraft:mud"
        | "minecraft:moss_block" => Cell::Soil,
        "twilight_forust:roots" | "minecraft:mangrove_roots" => Cell::Log,
        "twilight_forust:hedge" => Cell::Leaves,
        "twilight_forust:root_strands" => Cell::Plant,
        name if name.ends_with("_log") || name.ends_with("_wood") => Cell::Log,
        name if name.ends_with("_leaves") => Cell::Leaves,
        _ => Cell::Solid,
    }
}

impl View for Probe<'_> {
    fn cell(&self, offset: Pos) -> Cell {
        let at = add(self.origin, offset);
        if !in_ring(at, self.origin) {
            return Cell::Solid;
        }
        let mut context = self.context.borrow_mut();
        match context.block(at) {
            None => Cell::Solid,
            Some(state) if context.is_air(state) => Cell::Air,
            Some(state) => context
                .metadata()
                .name(state.block())
                .map_or(Cell::Solid, classify),
        }
    }
}

struct Dicer<'p, 'a>(&'p Probe<'a>);

impl Dice for Dicer<'_, '_> {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        let bound = i32::try_from(bound).unwrap_or(i32::MAX);
        let roll = self.0.context.borrow_mut().random().next_int_bound(bound);
        u32::try_from(roll).unwrap_or(0)
    }
}

fn plain(blocks: Vec<(Pos, &'static str)>) -> Vec<Block> {
    blocks
        .into_iter()
        .map(|(at, name)| (at, name, Props::new()))
        .collect()
}

pub struct Small {
    shape: Shape,
    keys: Vec<(&'static str, BlockKey)>,
}

impl FeatureType for Small {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let shape = match self.shape {
            Shape::Pick => {
                let pick = usize::try_from(context.random().next_int_bound(6)).unwrap_or(0);
                SMALL_SIX[pick]
            }
            shape => shape,
        };
        let plan = {
            let probe = Probe {
                context: RefCell::new(context),
                origin,
            };
            let mut dice = Dicer(&probe);
            match shape {
                Shape::Pick => None,
                Shape::Circle => stone_circle::plan(&probe).map(plain),
                Shape::Stalagmite => stalagmite::plan(&probe, &mut dice).map(plain),
                Shape::Roots => hanging_roots::plan(&probe, &mut dice, 5 - origin[1]).map(plain),
                Shape::PlantRoots => {
                    Some(plain(plant_roots::plan(&probe, &mut dice, 5 - origin[1])))
                }
                Shape::WoodRoots => wood_roots::plan(&probe, &mut dice, origin[1]).map(plain),
                Shape::Stalactite => cave_stalactite::plan(&probe, &mut dice).map(plain),
                Shape::Well => well::plan(&probe, &mut dice),
                Shape::Foundation => foundation::plan(&probe, &mut dice).map(plain),
                Shape::Monolith => monolith::plan(&probe, &mut dice).map(plain),
                Shape::Hut => hut::plan(&probe, &mut dice),
                Shape::Mushroom => canopy_mushroom::plan(&probe, &mut dice),
            }
        };
        let Some(blocks) = plan else {
            return Ok(false);
        };
        let mut placed = Vec::with_capacity(blocks.len());
        for (offset, name, props) in blocks {
            let Some((_, key)) = self.keys.iter().find(|(known, _)| *known == name) else {
                return Ok(false);
            };
            let at = add(origin, offset);
            if !in_ring(at, origin) {
                return Ok(false);
            }
            placed.push((at, *key, name, props));
        }
        if !placed
            .iter()
            .all(|(at, _, _, _)| context.ensure_can_write(*at))
        {
            return Ok(false);
        }
        for (at, key, name, props) in placed {
            let state = context.state_with(key, props.as_slice());
            context.set_block(
                at,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
            match name {
                "minecraft:chest" => {
                    let mut nbt = Compound::new();
                    nbt.insert("id".into(), Tag::String("minecraft:chest".into()));
                    nbt.insert(
                        "LootTable".into(),
                        Tag::String("twilight_forust:chests/basement".into()),
                    );
                    let loot_seed =
                        (i64::from(at[0]) << 32) ^ i64::from(at[2]) ^ (i64::from(at[1]) << 16);
                    nbt.insert("LootTableSeed".into(), Tag::Long(loot_seed));
                    context.block_entity(at, nbt);
                }
                "minecraft:spawner" => {
                    let mut entity = Compound::new();
                    entity.insert("id".into(), Tag::String(DRUID.into()));
                    let mut spawn = Compound::new();
                    spawn.insert("entity".into(), Tag::Compound(entity));
                    let mut nbt = Compound::new();
                    nbt.insert("id".into(), Tag::String("minecraft:mob_spawner".into()));
                    nbt.insert("SpawnData".into(), Tag::Compound(spawn));
                    context.block_entity(at, nbt);
                }
                _ => {}
            }
        }
        Ok(true)
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let keys: Vec<(&'static str, BlockKey)> = BLOCKS
        .iter()
        .map(|name| (*name, registrar.block_key(name)))
        .collect();
    for (name, shape) in [
        ("small", Shape::Pick),
        ("hanging_roots", Shape::Roots),
        ("plant_roots", Shape::PlantRoots),
        ("canopy_mushroom", Shape::Mushroom),
        ("wood_roots", Shape::WoodRoots),
        ("cave_stalactite", Shape::Stalactite),
    ] {
        registrar.register_feature_type(
            name,
            Vec::new(),
            Small {
                shape,
                keys: keys.clone(),
            },
        );
    }
}
