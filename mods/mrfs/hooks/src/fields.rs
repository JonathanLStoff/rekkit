use crate::{camouflage, network};
use mod_api::*;
use mrfs::field::{Cell, CellFlags, Jammer, Ownership, may_replace};
use rekkit_hooks::Game;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

pub const FORCE_FIELD: &str = "mrfs:force_field";
pub const CAMO: &str = "mrfs:force_field_camouflage";

pub fn is_field(name: &str) -> bool {
    name == FORCE_FIELD || name == CAMO
}
const AIR: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
const LIQUID: [&str; 2] = ["minecraft:water", "minecraft:lava"];
const REPLACEABLE: [&str; 11] = [
    "short_grass",
    "tall_grass",
    "grass",
    "fern",
    "large_fern",
    "dead_bush",
    "seagrass",
    "tall_seagrass",
    "snow",
    "vine",
    "fire",
];
const UNBREAKABLE: [&str; 8] = [
    "bedrock",
    "barrier",
    "command_block",
    "end_portal_frame",
    "end_portal",
    "structure_block",
    "jigsaw",
    "reinforced_deepslate",
];

static OWNERS: Mutex<BTreeMap<String, Ownership>> = Mutex::new(BTreeMap::new());
static LIVE: Mutex<BTreeMap<String, BTreeSet<i32>>> = Mutex::new(BTreeMap::new());
static SUSPECTS: Mutex<BTreeMap<Cell, i64>> = Mutex::new(BTreeMap::new());
static AREAS: Mutex<BTreeMap<i32, Area>> = Mutex::new(BTreeMap::new());
const ORPHAN_AFTER: i64 = 200;

struct Area {
    dim: String,
    owner: Option<u128>,
    source: Option<u64>,
    cells: BTreeSet<Cell>,
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(FORCE_FIELD);
    r.block_part(block, FieldPart);
    let camo = r.block_key(CAMO);
    r.block_part(camo, FieldPart);
}

struct FieldPart;

#[mod_api::horizon_part]
impl BlockPart for FieldPart {
    fn random_tick(&self, _: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if let Ok(mut suspects) = SUSPECTS.lock() {
            let BlockPos { x, y, z } = event.pos;
            suspects.entry([x, y, z]).or_insert(i64::MIN);
        }
        Flow::Continue
    }
}

pub fn sweep_orphans(game: &mut Game, now: i64) {
    let Ok(mut suspects) = SUSPECTS.lock() else {
        return;
    };
    suspects.retain(|pos, first| {
        if *first == i64::MIN {
            *first = now;
        }
        if !game.is_loaded(*pos) || !is_field(&game.native_block(*pos)) {
            return false;
        }
        if owner(game, *pos).is_some() {
            return false;
        }
        if now - *first < ORPHAN_AFTER {
            return true;
        }
        put(game, *pos, "minecraft:air", None);
        false
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laid {
    Placed,
    Adopted,
    Refused,
}

pub fn dimension(game: &Game) -> String {
    game.level.dimension().id(&*game.host).unwrap_or_default()
}

pub fn clear() {
    if let Ok(mut owners) = OWNERS.lock() {
        owners.clear();
    }
    if let Ok(mut live) = LIVE.lock() {
        live.clear();
    }
    if let Ok(mut areas) = AREAS.lock() {
        areas.clear();
    }
}

pub fn guard(
    game: &Game,
    projector: i32,
    owner: Option<u128>,
    source: Option<u64>,
    cells: &[Cell],
) {
    if let Ok(mut areas) = AREAS.lock() {
        if cells.is_empty() {
            areas.remove(&projector);
        } else {
            let area = Area {
                dim: dimension(game),
                owner,
                source,
                cells: cells.iter().copied().collect(),
            };
            areas.insert(projector, area);
        }
    }
}

fn guarded_by_other(
    game: &Game,
    projector: i32,
    cell: Cell,
) -> Option<(Option<u64>, Option<u128>)> {
    let dim = dimension(game);
    let areas = AREAS.lock().ok()?;
    let mine = areas.get(&projector).and_then(|a| a.owner);
    areas
        .iter()
        .find(|(id, a)| **id != projector && a.dim == dim && a.cells.contains(&cell))
        .filter(|(_, a)| a.owner != mine)
        .map(|(_, a)| (a.source, a.owner))
}

fn protected(game: &Game, projector: i32, cell: Cell) -> bool {
    guarded_by_other(game, projector, cell).is_some()
}

fn fused_partner(game: &Game, projector: i32, cell: Cell, source: u64) -> bool {
    let dim = dimension(game);
    AREAS.lock().is_ok_and(|areas| {
        areas.iter().any(|(id, a)| {
            *id != projector && a.dim == dim && a.source == Some(source) && a.cells.contains(&cell)
        })
    })
}

fn with<R>(game: &Game, f: impl FnOnce(&mut Ownership) -> R) -> Option<R> {
    let mut map = OWNERS.lock().ok()?;
    Some(f(map.entry(dimension(game)).or_default()))
}

pub fn mark(game: &Game, projector: i32, on: bool) {
    if let Ok(mut live) = LIVE.lock() {
        let set = live.entry(dimension(game)).or_default();
        if on {
            set.insert(projector);
        } else {
            set.remove(&projector);
        }
    }
}

pub fn any(game: &Game) -> bool {
    LIVE.lock().is_ok_and(|live| {
        live.get(&dimension(game))
            .is_some_and(|set| !set.is_empty())
    })
}

pub fn set_jammer(game: &Game, projector: i32, center: Cell, range: u32, on: bool) {
    with(game, |o| {
        o.remove_jammer(center);
        if on {
            o.add_jammer(Jammer {
                center,
                range,
                source: projector as u64,
            });
        }
    });
}

pub fn owner(game: &Game, cell: Cell) -> Option<i32> {
    with(game, |o| o.owner(cell)).flatten().map(|p| p as i32)
}

fn flags(game: &Game, pos: Cell, cutter: bool) -> CellFlags {
    let name = game.native_block(pos);
    let short = name.strip_prefix("minecraft:").unwrap_or(&name);
    let air = AIR.contains(&name.as_str());
    let liquid = LIQUID.contains(&name.as_str());
    CellFlags {
        air,
        replaceable: air || liquid || REPLACEABLE.contains(&short),
        liquid,
        unbreakable: UNBREAKABLE.contains(&short),
        container: !game.item_slots(pos).is_empty(),
        block_entity: game.host.block_entity(game.level, pos).is_some(),
        protected: false,
        breaker: cutter,
    }
}

fn put(game: &mut Game, pos: Cell, block: &str, property: Option<(&str, &str)>) -> bool {
    let mut name = Compound::default();
    name.insert("Name".into(), Tag::String(block.into()));
    if let Some((key, value)) = property {
        let mut set = Compound::default();
        set.insert(key.into(), Tag::String(value.into()));
        name.insert("Properties".into(), Tag::Compound(set));
    }
    let Some(state) = game.host.block_state_from_nbt(&name) else {
        return false;
    };
    game.level
        .set_block(game.host, pos, state, BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

pub fn lay(
    game: &mut Game,
    projector: i32,
    pos: Cell,
    kind: &str,
    cutter: Option<bool>,
    source: Option<u64>,
    look: Option<&str>,
) -> Laid {
    if !game.is_loaded(pos) {
        return Laid::Refused;
    }
    let (low, height) = game.native_world_height();
    if pos[1] < low || pos[1] >= low + height {
        return Laid::Refused;
    }
    let me = projector as u64;
    let placed = is_field(&game.native_block(pos));
    if let Some(src) = source.filter(|src| fused_partner(game, projector, pos, *src)) {
        with(game, |o| o.claim(pos, me, src, true));
        if placed {
            put(game, pos, "minecraft:air", None);
        }
        return Laid::Adopted;
    }
    let current = owner(game, pos);
    if current.is_some_and(|p| p != projector) {
        return Laid::Refused;
    }
    if current.is_none() {
        let mut found = flags(game, pos, cutter.is_some());
        found.protected = protected(game, projector, pos);
        if !placed && !may_replace(found) {
            return Laid::Refused;
        }
        with(game, |o| {
            o.claim(pos, me, source.unwrap_or(0), source.is_some())
        });
    }
    if placed {
        match (look, camouflage::look(game, pos)) {
            (None, None) => return Laid::Adopted,
            (Some(want), Some(old)) if want == old => return Laid::Adopted,
            (Some(want), Some(_)) => {
                camouflage::set(game, pos, want);
                return Laid::Adopted;
            }
            _ => {}
        }
    } else {
        let found = flags(game, pos, cutter.is_some());
        if !(found.air || found.replaceable || found.liquid) {
            let home = network::find(game, projector).unwrap_or(pos);
            let pick = rekkit_hooks::Stack {
                item: "minecraft:iron_pickaxe".into(),
                count: 1,
                damage: 0,
                extra: None,
            };
            for stack in game.block_drops_with(pos, &pick) {
                let rest = if cutter == Some(true) {
                    store_beside(game, home, stack)
                } else {
                    Some(stack)
                };
                if let Some(rest) = rest {
                    game.pop_resource(home, rest);
                }
            }
        }
    }
    let ok = match look {
        Some(id) => {
            let ok = put(game, pos, CAMO, None);
            if ok {
                camouflage::set(game, pos, id);
            }
            ok
        }
        None => put(game, pos, FORCE_FIELD, Some(("kind", kind))),
    };
    if ok { Laid::Placed } else { Laid::Refused }
}

pub fn remove(game: &mut Game, pos: Cell) -> bool {
    if !is_field(&game.native_block(pos)) || owner(game, pos).is_some() {
        return false;
    }
    put(game, pos, "minecraft:air", None)
}

pub fn clear_replaceable(game: &mut Game, pos: Cell) -> bool {
    if !game.is_loaded(pos) || owner(game, pos).is_some() {
        return false;
    }
    let found = flags(game, pos, false);
    if found.air || !may_replace(found) {
        return false;
    }
    put(game, pos, "minecraft:air", None)
}

fn store_beside(
    game: &mut Game,
    home: Cell,
    stack: rekkit_hooks::Stack,
) -> Option<rekkit_hooks::Stack> {
    const SIDES: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    for side in SIDES {
        let at = [home[0] + side[0], home[1] + side[1], home[2] + side[2]];
        let slots = game.stored(at);
        let Some(slot) = slots.iter().position(Option::is_none) else {
            continue;
        };
        let Some(item) = game.engine(&stack) else {
            return Some(stack);
        };
        if game.set_item_slot(at, slot as u32, Some(item)) {
            return None;
        }
    }
    Some(stack)
}

pub fn overlapping(game: &Game, projector: i32, center: Cell, range: u32) -> Vec<i32> {
    let dim = dimension(game);
    let Ok(areas) = AREAS.lock() else {
        return Vec::new();
    };
    let range = i64::from(range);
    areas
        .iter()
        .filter(|(id, a)| **id != projector && a.dim == dim)
        .filter(|(_, a)| {
            a.cells
                .iter()
                .any(|c| (0..3).all(|i| (i64::from(c[i]) - i64::from(center[i])).abs() <= range))
        })
        .map(|(id, _)| *id)
        .collect()
}

pub fn occupied(game: &Game, cells: &[Cell]) -> BTreeSet<Cell> {
    let mut out = BTreeSet::new();
    let Some(first) = cells.first() else {
        return out;
    };
    let mut lo = *first;
    let mut hi = *first;
    for c in cells {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(c[axis]);
            hi[axis] = hi[axis].max(c[axis] + 1);
        }
    }
    let Some(found) = game
        .level
        .entities_in(&*game.host, lo.map(f64::from), hi.map(f64::from))
    else {
        return out;
    };
    for mob in found {
        if game.host.living(mob).is_none() {
            continue;
        }
        let Some([x, y, z]) = mob.position_at(&*game.host, 0.0) else {
            continue;
        };
        out.insert([x.floor() as i32, y.floor() as i32, z.floor() as i32]);
    }
    out
}

pub fn release(game: &Game, projector: i32, cells: &[Cell]) -> Vec<Cell> {
    with(game, |o| {
        o.release(projector as u64);
        cells
            .iter()
            .copied()
            .filter(|c| o.owner(*c).is_none())
            .collect()
    })
    .unwrap_or_default()
}
