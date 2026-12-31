use crate::features::in_ring;
use mod_api::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use twilight_forust::trees::{self, Cell, Dice, Piece, Pos, Tree, View};

static ROLLS: AtomicU64 = AtomicU64::new(1);

const BLOCKS: &[&str] = &[
    "twilight_forust:twilight_oak_log",
    "twilight_forust:twilight_oak_leaves",
    "twilight_forust:canopy_log",
    "twilight_forust:canopy_leaves",
    "twilight_forust:mangrove_log",
    "twilight_forust:mangrove_leaves",
    "twilight_forust:darkwood_log",
    "twilight_forust:darkwood_leaves",
    "twilight_forust:rainbow_oak_leaves",
    "twilight_forust:hedge",
    "twilight_forust:roots",
    "twilight_forust:twilight_oak_sapling",
    "twilight_forust:canopy_sapling",
    "twilight_forust:mangrove_sapling",
    "twilight_forust:darkwood_sapling",
    "twilight_forust:robust_twilight_oak_sapling",
    "twilight_forust:rainbow_oak_sapling",
    "twilight_forust:sortingwood_log",
    "twilight_forust:sortingwood_leaves",
    "twilight_forust:sortingwood_engine",
    "twilight_forust:sortingwood_sapling",
    "twilight_forust:minewood_log",
    "twilight_forust:minewood_leaves",
    "twilight_forust:minewood_core",
    "twilight_forust:minewood_sapling",
    "twilight_forust:timewood_log",
    "twilight_forust:timewood_leaves",
    "twilight_forust:timewood_clock",
    "twilight_forust:timewood_sapling",
    "twilight_forust:transwood_log",
    "twilight_forust:transwood_leaves",
    "twilight_forust:heart_of_transformation",
    "twilight_forust:transwood_sapling",
];

const SAPLINGS: &[(&str, Kind)] = &[
    ("twilight_forust:sortingwood_sapling", Kind::Sortingwood),
    ("twilight_forust:minewood_sapling", Kind::Minewood),
    ("twilight_forust:timewood_sapling", Kind::Timewood),
    ("twilight_forust:transwood_sapling", Kind::Transformation),
    ("twilight_forust:twilight_oak_sapling", Kind::Oak),
    ("twilight_forust:canopy_sapling", Kind::Canopy),
    ("twilight_forust:mangrove_sapling", Kind::Mangrove),
    ("twilight_forust:darkwood_sapling", Kind::Darkwood),
    ("twilight_forust:robust_twilight_oak_sapling", Kind::Hollow),
    ("twilight_forust:rainbow_oak_sapling", Kind::Rainbow),
];

const SIDES: [Pos; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

const DISTANCES: [&str; 7] = ["1", "2", "3", "4", "5", "6", "7"];

#[derive(Clone, Copy)]
pub enum Kind {
    Oak,
    Canopy,
    Mangrove,
    Darkwood,
    Hollow,
    HugeCanopy,
    Rainbow,
    Sortingwood,
    Minewood,
    Timewood,
    Transformation,
}

impl Kind {
    fn from_config(text: &str) -> Option<Kind> {
        match text {
            "oak" => Some(Kind::Oak),
            "canopy" => Some(Kind::Canopy),
            "mangrove" => Some(Kind::Mangrove),
            "darkwood" => Some(Kind::Darkwood),
            "hollow" => Some(Kind::Hollow),
            "huge_canopy" => Some(Kind::HugeCanopy),
            "rainbow" => Some(Kind::Rainbow),
            "sortingwood" => Some(Kind::Sortingwood),
            "minewood" => Some(Kind::Minewood),
            "timewood" => Some(Kind::Timewood),
            "transformation" => Some(Kind::Transformation),
            _ => None,
        }
    }

    fn log(self) -> &'static str {
        match self {
            Kind::Canopy | Kind::HugeCanopy => "twilight_forust:canopy_log",
            Kind::Mangrove => "twilight_forust:mangrove_log",
            Kind::Darkwood => "twilight_forust:darkwood_log",
            Kind::Sortingwood => "twilight_forust:sortingwood_log",
            Kind::Minewood => "twilight_forust:minewood_log",
            Kind::Timewood => "twilight_forust:timewood_log",
            Kind::Transformation => "twilight_forust:transwood_log",
            _ => "twilight_forust:twilight_oak_log",
        }
    }

    fn leaves(self) -> &'static str {
        match self {
            Kind::Canopy | Kind::HugeCanopy => "twilight_forust:canopy_leaves",
            Kind::Mangrove => "twilight_forust:mangrove_leaves",
            Kind::Darkwood => "twilight_forust:darkwood_leaves",
            Kind::Rainbow => "twilight_forust:rainbow_oak_leaves",
            Kind::Sortingwood => "twilight_forust:sortingwood_leaves",
            Kind::Minewood => "twilight_forust:minewood_leaves",
            Kind::Timewood => "twilight_forust:timewood_leaves",
            Kind::Transformation => "twilight_forust:transwood_leaves",
            _ => "twilight_forust:twilight_oak_leaves",
        }
    }

    fn heart(self) -> Option<&'static str> {
        match self {
            Kind::Sortingwood => Some("twilight_forust:sortingwood_engine"),
            Kind::Minewood => Some("twilight_forust:minewood_core"),
            Kind::Timewood => Some("twilight_forust:timewood_clock"),
            Kind::Transformation => Some("twilight_forust:heart_of_transformation"),
            _ => None,
        }
    }

    fn plan(self, view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
        match self {
            Kind::Oak => trees::oak::small(view, dice, 4, 0),
            Kind::Canopy => {
                if trees::roll(dice, 24) == 0 {
                    trees::huge_canopy::generate(view, dice)
                } else {
                    trees::canopy::generate(view, dice)
                }
            }
            Kind::Mangrove => trees::mangrove::generate(view, dice),
            Kind::Darkwood => trees::darkwood::generate(view, dice),
            Kind::Hollow => trees::hollow::generate(view, dice),
            Kind::HugeCanopy => trees::huge_canopy::generate(view, dice),
            Kind::Rainbow => {
                if trees::roll(dice, 7) == 0 {
                    trees::rainbow::large(view, dice)
                } else {
                    trees::oak::small(view, dice, 4, 3)
                }
            }
            Kind::Sortingwood => trees::magic::sorting(view),
            Kind::Minewood => trees::magic::miner(view, dice),
            Kind::Timewood => trees::hollow::time(view, dice),
            Kind::Transformation => trees::magic::transformation(view, dice),
        }
    }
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
        _ if name.ends_with("_sapling") => Cell::Plant,
        _ if name.ends_with("_leaves") => Cell::Leaves,
        _ if name.ends_with("_log") || name.ends_with("_wood") => Cell::Log,
        _ => Cell::Solid,
    }
}

fn cell_at(level: &dyn LevelHost, at: Pos) -> Cell {
    let Some(state) = level.block_state(at) else {
        return Cell::Solid;
    };
    level.state_block(state).map_or(Cell::Solid, classify)
}

struct Mix(u64);

impl Dice for Mix {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound)).unwrap_or(0)
    }
}

fn roll() -> Mix {
    let nth = ROLLS.fetch_add(1, Ordering::Relaxed);
    Mix(nth.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
}

fn coords(pos: BlockPos) -> Pos {
    [pos.x, pos.y, pos.z]
}

fn add(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

struct LevelView<'a> {
    level: &'a dyn LevelHost,
    origin: Pos,
}

impl View for LevelView<'_> {
    fn cell(&self, offset: Pos) -> Cell {
        if offset == [0, 0, 0] {
            return Cell::Air;
        }
        cell_at(self.level, add(self.origin, offset))
    }
}

fn fit(level: &dyn LevelHost, tree: Tree, origin: Pos) -> Option<Tree> {
    let mut kept = Vec::with_capacity(tree.len());
    for (offset, piece) in tree {
        let cell = cell_at(level, add(origin, offset));
        let free = matches!(cell, Cell::Air | Cell::Leaves | Cell::Plant);
        match piece {
            Piece::Leaves(_) | Piece::Hedge(_) => {
                if free {
                    kept.push((offset, piece));
                }
            }
            Piece::Root => {
                if free || cell == Cell::Soil {
                    kept.push((offset, piece));
                }
            }
            Piece::Log(_) | Piece::Core(_) => {
                if matches!(piece, Piece::Log(_))
                    && (cell == Cell::Soil || (offset[1] < 0 && !free))
                {
                    continue;
                }
                if !free {
                    return None;
                }
                kept.push((offset, piece));
            }
        }
    }
    Some(kept)
}

fn leaf_distances(tree: &Tree) -> BTreeMap<Pos, u32> {
    let leaves: BTreeSet<Pos> = tree
        .iter()
        .filter(|(_, piece)| matches!(piece, Piece::Leaves(_)))
        .map(|(offset, _)| *offset)
        .collect();
    let mut dist = BTreeMap::new();
    let mut queue = VecDeque::new();
    for (offset, piece) in tree {
        if matches!(piece, Piece::Log(_) | Piece::Core(_)) {
            dist.insert(*offset, 0);
            queue.push_back(*offset);
        }
    }
    while let Some(at) = queue.pop_front() {
        let d = dist[&at];
        for side in SIDES {
            let next = add(at, side);
            if leaves.contains(&next) && !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn log_axis(pieces: &BTreeMap<Pos, Piece>, at: Pos) -> &'static str {
    let mut horizontal = None;
    for side in SIDES {
        if !matches!(
            pieces.get(&add(at, side)),
            Some(Piece::Log(_) | Piece::Core(_))
        ) {
            continue;
        }
        if side[1] != 0 {
            return "y";
        }
        if horizontal.is_none() {
            horizontal = Some(if side[0] != 0 { "x" } else { "z" });
        }
    }
    horizontal.unwrap_or("y")
}

type Placed = (Pos, &'static str, Vec<(&'static str, &'static str)>);

fn placements(kind: Kind, tree: &Tree) -> Vec<Placed> {
    let pieces: BTreeMap<Pos, Piece> = tree.iter().copied().collect();
    let distances = leaf_distances(tree);
    tree.iter()
        .map(|(offset, piece)| match piece {
            Piece::Core(_) => match kind.heart() {
                Some(heart) => (*offset, heart, vec![("active", "false")]),
                None => (
                    *offset,
                    kind.log(),
                    vec![("axis", log_axis(&pieces, *offset))],
                ),
            },
            Piece::Log(_) => (
                *offset,
                kind.log(),
                vec![("axis", log_axis(&pieces, *offset))],
            ),
            Piece::Leaves(_) => {
                let d = distances.get(offset).copied().unwrap_or(u32::MAX);
                let shown = DISTANCES[(d.clamp(1, 7) - 1) as usize];
                let persistent = if d > 6 { "true" } else { "false" };
                (
                    *offset,
                    kind.leaves(),
                    vec![("persistent", persistent), ("distance", shown)],
                )
            }
            Piece::Hedge(_) => (
                *offset,
                kind.leaves(),
                vec![("persistent", "true"), ("distance", "7")],
            ),
            Piece::Root => (*offset, "twilight_forust:roots", Vec::new()),
        })
        .collect()
}

fn grow_sapling(level: &mut dyn LevelWriteHost, pos: Pos, kind: Kind) {
    let mut dice = roll();
    let view = LevelView {
        level: &*level,
        origin: pos,
    };
    let Some(tree) = kind.plan(&view, &mut dice) else {
        return;
    };
    let Some(tree) = fit(&*level, tree, pos) else {
        return;
    };
    if tree.is_empty() {
        return;
    }
    let Some(air) = level.block_state_id("minecraft:air") else {
        return;
    };
    level.set_block(
        pos,
        air,
        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
    );
    for (offset, name, props) in placements(kind, &tree) {
        let Some(mut state) = level.block_state_id(name) else {
            continue;
        };
        for (key, value) in props {
            if let Some(next) = level.state_with_property(state, key, value) {
                state = next;
            }
        }
        level.set_block(
            add(pos, offset),
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

struct Sapling(Kind);

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let above = [event.pos.x, event.pos.y + 1, event.pos.z];
        if level.raw_brightness(above, 0) >= 9 && roll().below(7) == 0 {
            grow_sapling(level, coords(event.pos), self.0);
        }
        Flow::Cancel
    }

    fn is_valid_bonemeal_target(
        &self,
        _: LevelSide,
        _: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(true)
    }

    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent) {
        event.success = true;
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        grow_sapling(level, coords(event.pos), self.0);
    }
}

struct Probe<'a> {
    context: RefCell<&'a mut dyn FeatureContext>,
    origin: Pos,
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

pub struct TreeFeature {
    keys: Vec<(&'static str, BlockKey)>,
}

impl FeatureType for TreeFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let kind = match context.config().get("kind") {
            Some(DatapackValue::Text(text)) => Kind::from_config(text),
            _ => None,
        };
        let Some(kind) = kind else {
            return Ok(false);
        };
        let tree = {
            let probe = Probe {
                context: RefCell::new(context),
                origin,
            };
            let mut dice = Dicer(&probe);
            kind.plan(&probe, &mut dice)
        };
        let Some(tree) = tree else {
            return Ok(false);
        };
        let mut placed = Vec::with_capacity(tree.len());
        for (offset, name, props) in placements(kind, &tree) {
            let Some((_, key)) = self.keys.iter().find(|(known, _)| *known == name) else {
                return Ok(false);
            };
            placed.push((add(origin, offset), *key, props));
        }
        if !placed
            .iter()
            .all(|(at, _, _)| context.ensure_can_write(*at))
        {
            return Ok(false);
        }
        for (at, key, props) in placed {
            let state = context.state_with(key, props.as_slice());
            context.set_block(
                at,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
        Ok(true)
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    for (name, kind) in SAPLINGS {
        let block = registrar.block_key(name);
        registrar.block_part(block, Sapling(*kind));
    }
    let keys = BLOCKS
        .iter()
        .map(|name| (*name, registrar.block_key(name)))
        .collect();
    registrar.register_feature_type(
        "tree",
        vec![DatapackField::required(
            "kind",
            DatapackFieldKind::Text { max_len: 16 },
        )],
        TreeFeature { keys },
    );
}
