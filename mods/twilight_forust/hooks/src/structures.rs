use mod_api::*;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};
use twilight_forust::structures::grid;
use twilight_forust::structures::{self as layout, Block, Kind, Part, Plan, Pos};
use twilight_forust::world::Atlas;
use twilight_forust::world::terrain::{biome_name, cave_base};

const NAMESPACE: &str = "twilight_forust";
const KINDS: [Kind; 12] = [
    Kind::HollowHill1,
    Kind::HollowHill2,
    Kind::HollowHill3,
    Kind::HedgeMaze,
    Kind::NagaCourtyard,
    Kind::QuestGrove,
    Kind::HydraLair,
    Kind::LichTower,
    Kind::Labyrinth,
    Kind::DarkTower,
    Kind::HollowTree,
    Kind::LeafSphere,
];

fn name(kind: Kind) -> &'static str {
    match kind {
        Kind::HollowHill1 => "hollow_hill_1",
        Kind::HollowHill2 => "hollow_hill_2",
        Kind::HollowHill3 => "hollow_hill_3",
        Kind::HedgeMaze => "hedge_maze",
        Kind::NagaCourtyard => "naga_courtyard",
        Kind::QuestGrove => "quest_grove",
        Kind::HydraLair => "hydra_lair",
        Kind::LichTower => "lich_tower",
        Kind::Labyrinth => "labyrinth",
        Kind::DarkTower => "dark_tower",
        Kind::HollowTree => "hollow_tree_trunk",
        Kind::LeafSphere => "leaf_sphere",
    }
}

fn full_name(id: &str) -> String {
    if id.contains(':') {
        id.to_string()
    } else {
        format!("{NAMESPACE}:{id}")
    }
}

const PLAN_CACHE_SIZE: usize = 8;

type PlanCache = Mutex<VecDeque<((Kind, i64), Arc<Plan>)>>;

fn cached_plan(kind: Kind, seed: i64) -> Arc<Plan> {
    static CACHE: OnceLock<PlanCache> = OnceLock::new();
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(VecDeque::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, plan)) = cache.iter().find(|(key, _)| *key == (kind, seed)) {
        return plan.clone();
    }
    if cache.len() >= PLAN_CACHE_SIZE {
        cache.pop_front();
    }
    let plan = Arc::new(layout::plan(kind, seed as u64, [0, 0, 0]));
    cache.push_back(((kind, seed), plan.clone()));
    plan
}

fn resolve(
    metadata: &dyn BlockMetadata,
    keys: &HashMap<String, BlockKey>,
    block: Block,
) -> Result<BlockState, StructureError> {
    let id = full_name(block.id);
    let key = *keys
        .get(&id)
        .ok_or_else(|| StructureError(format!("structure block {id} not registered")))?;
    let constraints: Vec<StateConstraint> = block
        .props
        .iter()
        .map(|(name, value)| StateConstraint::new(*name, *value))
        .collect();
    BlockState::of(metadata, key, &constraints)
        .map_err(|error| StructureError(format!("structure block {id}: {error:?}")))
}

fn resolve_all(
    metadata: &dyn BlockMetadata,
    keys: &HashMap<String, BlockKey>,
    plan: &Plan,
) -> Result<HashMap<Block, BlockState>, StructureError> {
    let mut states = HashMap::new();
    for (_, part) in &plan.parts {
        if let Part::Set(block) | Part::Fill(block) | Part::Container { block, .. } = *part
            && let std::collections::hash_map::Entry::Vacant(slot) = states.entry(block)
        {
            slot.insert(resolve(metadata, keys, block)?);
        }
    }
    Ok(states)
}

fn saved_seed(tag: &Compound) -> Result<i64, StructureError> {
    match tag.get(&"seed".into()) {
        Some(Tag::IntArray(values)) if values.len() == 2 => {
            Ok((i64::from(values[0]) << 32) | i64::from(values[1] as u32))
        }
        _ => Err(StructureError("missing or invalid saved seed".into())),
    }
}

fn saved_pos(tag: &Compound, key: &str) -> Result<Pos, StructureError> {
    match tag.get(&key.into()) {
        Some(Tag::IntArray(values)) if values.len() == 3 => Ok([values[0], values[1], values[2]]),
        _ => Err(StructureError(format!("missing or invalid saved {key}"))),
    }
}

#[derive(Debug)]
struct FeaturePiece {
    kind: Kind,
    seed: i64,
    base: Pos,
    min: Pos,
    max: Pos,
    chest: BlockKey,
    spawner: BlockKey,
    states: HashMap<Block, BlockState>,
}

impl StructurePiece for FeaturePiece {
    fn bounding_box(&self) -> BoundingBox {
        BoundingBox::new(self.min, self.max)
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let plan = cached_plan(self.kind, self.seed);
        let chunk = context.chunk();
        for (rel, part) in &plan.parts {
            let at = [
                self.base[0] + rel[0],
                self.base[1] + rel[1],
                self.base[2] + rel[2],
            ];
            if at[0].div_euclid(16) != chunk.x || at[2].div_euclid(16) != chunk.z {
                continue;
            }
            match *part {
                Part::Set(block) => {
                    if let Some(state) = self.states.get(&block) {
                        context.set_block(at, *state);
                    }
                }
                Part::Fill(block) => {
                    if let Some(state) = self.states.get(&block) {
                        let open = context
                            .block(at)
                            .is_some_and(|current| !context.solid_render(current));
                        if open {
                            context.set_block(at, *state);
                        }
                    }
                }
                Part::Chest { table, facing } => {
                    let state = context.state_with(self.chest, &[("facing", facing)]);
                    context.set_block(at, state);
                    let mut nbt = Compound::new();
                    nbt.insert("id".into(), Tag::String("minecraft:chest".into()));
                    nbt.insert(
                        "LootTable".into(),
                        Tag::String(format!("{NAMESPACE}:chests/{table}").as_str().into()),
                    );
                    let loot_seed = self.seed
                        ^ (i64::from(at[0]) << 32)
                        ^ i64::from(at[2])
                        ^ (i64::from(at[1]) << 16);
                    nbt.insert("LootTableSeed".into(), Tag::Long(loot_seed));
                    context.block_entity(at, nbt);
                }
                Part::Container { block, items } => {
                    if let Some(state) = self.states.get(&block) {
                        context.set_block(at, *state);
                    }
                    let mut nbt = Compound::new();
                    nbt.insert("id".into(), Tag::String("minecraft:dispenser".into()));
                    let stacks = items
                        .iter()
                        .map(|&(slot, item, count)| {
                            let mut stack = Compound::new();
                            stack.insert("Slot".into(), Tag::Byte(slot as i8));
                            stack.insert("id".into(), Tag::String(item.into()));
                            stack.insert("count".into(), Tag::Int(i32::from(count)));
                            Tag::Compound(stack)
                        })
                        .collect();
                    nbt.insert("Items".into(), Tag::List(stacks));
                    context.block_entity(at, nbt);
                }
                Part::Spawner { mob } => {
                    let state = context.state(self.spawner);
                    context.set_block(at, state);
                    let mut entity = Compound::new();
                    entity.insert("id".into(), Tag::String(full_name(mob).as_str().into()));
                    let mut spawn = Compound::new();
                    spawn.insert("entity".into(), Tag::Compound(entity));
                    let mut nbt = Compound::new();
                    nbt.insert("id".into(), Tag::String("minecraft:mob_spawner".into()));
                    nbt.insert("SpawnData".into(), Tag::Compound(spawn));
                    context.block_entity(at, nbt);
                }
                Part::Mob { kind: mob } => {
                    let mut nbt = Compound::new();
                    nbt.insert("id".into(), Tag::String(full_name(mob).as_str().into()));
                    nbt.insert(
                        "Pos".into(),
                        Tag::List(vec![
                            Tag::Double((f64::from(at[0]) + 0.5).to_bits()),
                            Tag::Double(f64::from(at[1]).to_bits()),
                            Tag::Double((f64::from(at[2]) + 0.5).to_bits()),
                        ]),
                    );
                    context.entity(nbt);
                }
            }
        }
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        tag.insert(
            "seed".into(),
            Tag::IntArray(vec![(self.seed >> 32) as i32, self.seed as i32]),
        );
        tag.insert("base".into(), Tag::IntArray(self.base.to_vec()));
        tag.insert("min".into(), Tag::IntArray(self.min.to_vec()));
        tag.insert("max".into(), Tag::IntArray(self.max.to_vec()));
    }
}

struct Feature {
    kind: Kind,
    keys: Arc<HashMap<String, BlockKey>>,
}

impl Feature {
    fn piece(
        &self,
        seed: i64,
        base: Pos,
        min: Pos,
        max: Pos,
        states: HashMap<Block, BlockState>,
    ) -> FeaturePiece {
        FeaturePiece {
            kind: self.kind,
            seed,
            base,
            min,
            max,
            chest: self.keys["minecraft:chest"],
            spawner: self.keys["minecraft:spawner"],
            states,
        }
    }
}

impl StructureType for Feature {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let chunk = context.chunk();
        if !matches!(self.kind, Kind::HollowTree | Kind::LeafSphere) {
            if !grid::is_centre([chunk.x, chunk.z]) {
                return None;
            }
            let seed_world = context.seed();
            let centre = Atlas::new(seed_world).biome_at(chunk.x * 16 + 8, chunk.z * 16 + 8);
            if grid::feature(seed_world as u64, [chunk.x, chunk.z], biome_name(centre))
                != Some(self.kind)
            {
                return None;
            }
        }
        let random = context.random();
        let seed = random.next_long();
        let (x, z) = (chunk.x * 16 + 8, chunk.z * 16 + 8);
        let ground = match self.kind {
            Kind::HollowHill1 => cave_base(1),
            Kind::HollowHill2 | Kind::HydraLair => cave_base(2),
            Kind::HollowHill3 => cave_base(3),
            _ => context.base_height(x, z, HeightmapType::WorldSurfaceWg),
        };
        let base = [x, ground, z];
        let plan = cached_plan(self.kind, seed);
        let (lo, hi) = plan.bounds()?;
        let states = resolve_all(context.metadata(), &self.keys, &plan).ok()?;
        let min = [base[0] + lo[0], base[1] + lo[1], base[2] + lo[2]];
        if matches!(self.kind, Kind::HollowTree | Kind::LeafSphere)
            && context.base_height(x, z, HeightmapType::OceanFloorWg) != ground
        {
            return None;
        }
        let max = [base[0] + hi[0], base[1] + hi[1], base[2] + hi[2]];
        Some(FoundStructure {
            position: base,
            pieces: vec![Arc::new(self.piece(seed, base, min, max, states))],
        })
    }

    fn load_piece(
        &self,
        metadata: &dyn BlockMetadata,
        tag: &Compound,
    ) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let seed = saved_seed(tag)?;
        let plan = cached_plan(self.kind, seed);
        let states = resolve_all(metadata, &self.keys, &plan)?;
        Ok(Arc::new(self.piece(
            seed,
            saved_pos(tag, "base")?,
            saved_pos(tag, "min")?,
            saved_pos(tag, "max")?,
            states,
        )))
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let mut ids: Vec<String> = vec!["minecraft:chest".into(), "minecraft:spawner".into()];
    for kind in KINDS {
        for seed in 0..4 {
            for (_, part) in &layout::plan(kind, seed, [0, 0, 0]).parts {
                if let Part::Set(block) | Part::Fill(block) | Part::Container { block, .. } = part {
                    ids.push(full_name(block.id));
                }
            }
        }
    }
    ids.sort();
    ids.dedup();
    let keys: Arc<HashMap<String, BlockKey>> = Arc::new(
        ids.into_iter()
            .map(|id| {
                let key = registrar.block_key(&id);
                (id, key)
            })
            .collect(),
    );
    for kind in KINDS {
        registrar.register_structure_type(
            name(kind),
            Feature {
                kind,
                keys: keys.clone(),
            },
        );
    }
}
