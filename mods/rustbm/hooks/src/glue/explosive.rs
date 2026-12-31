use super::blast;
use super::protection;
<<<<<<< HEAD
=======
use rustbm::blasts::Source;
use rustbm::explosive::{Facing, Kind, What, blast_fuse};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::blasts::Source;
use rustbm::explosive::{Facing, Kind, What, blast_fuse};
use std::sync::Mutex;

<<<<<<< HEAD
pub(super) const TNT: &str = "minecraft:tnt";
const TELL_EVERY: i16 = 20;
=======
const TNT: &str = "minecraft:tnt";
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
const NAMESPACE: &str = "rustbm:";
const KIND_TAG: &str = "icbm_kind:";
const FACING_TAG: &str = "icbm_facing:";

const LABELS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const FIRE: [&str; 3] = ["minecraft:fire", "minecraft:lava", "minecraft:flowing_lava"];

const SIDES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

const EYE: f64 = 0.2;

static CHECK: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let block = r.block_key(&block_id(kind));
        r.block_part(block, Explosive);
    }
}

pub(super) fn block_id(kind: Kind) -> String {
    format!("{NAMESPACE}{}", kind.block())
}

fn kind_of(id: &str) -> Option<Kind> {
    let name = id.strip_prefix(NAMESPACE)?;
    Kind::ALL.into_iter().find(|kind| kind.block() == name)
}

pub(super) fn is_explosive(game: &Game, pos: [i32; 3]) -> bool {
    kind_of(&game.native_block(pos)).is_some()
}

fn queue(list: &Mutex<Vec<(String, [i32; 3])>>, dimension: &str, pos: [i32; 3]) {
    if let Ok(mut list) = list.lock() {
        list.push((dimension.to_string(), pos));
    }
}

fn at(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

struct Explosive;

#[mod_api::horizon_part]
impl BlockPart for Explosive {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        queue(&CHECK, event.dimension.key().id(), at(event.pos));
    }

    fn can_survive(&self, _: &dyn LevelHost, _: &mut CanSurviveEvent) -> Option<bool> {
        Some(true)
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        queue(&CHECK, event.dimension.key().id(), at(event.pos));
        Flow::Continue
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let pos = event.pos;
        if refused(host, event.level, pos) {
            return;
        }
        let Some(player) = event.placer.and_then(|placer| placer.uuid(host)) else {
            return;
        };
        let mut game = Game::at(host, event.level).with_player(player, None);
        let (Some([yaw, _]), Some(feet)) = (game.look(), game.feet()) else {
            return;
        };
        let near =
            (feet[0] - f64::from(pos[0])).abs() < 2.0 && (feet[2] - f64::from(pos[2])).abs() < 2.0;
        let facing = Facing::placed(yaw, near, feet[1] + EYE - f64::from(pos[1]));
        game.native_set_block_property(pos, "facing", LABELS[usize::from(facing.index())]);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        if rekkit_core::materials::is_wrench(&id) {
            let label = game.native_block_property(pos, "facing")?;
            let facing = Facing::ALL
                .into_iter()
                .find(|facing| LABELS[usize::from(facing.index())] == label)?;
            let turned = facing.turned();
            game.native_set_block_property(pos, "facing", LABELS[usize::from(turned.index())]);
            return Some(InteractionResult::Success);
        }
        if id != "minecraft:flint_and_steel" {
            return None;
        }
        let level = game.level;
        prime(&mut *game.host, level, pos, false);
        game.damage_held(1);
        Some(InteractionResult::Success)
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let Some(level) = Game::new(host).map(|game| game.level) else {
            return;
        };
        prime(host, level, at(event.pos), true);
    }
}

fn refused(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let mut game = Game::at(host, level);
    let id = game.native_block(pos);
    let Some(kind) = kind_of(&id) else {
        return false;
    };
    if !protection::banned(
        &*game.host,
        game.level.dimension_id(),
        pos,
        What::Kind(kind),
    ) {
        return false;
    }
    game.set_block(pos, "minecraft:air");
    let at = [0, 1, 2].map(|i| f64::from(pos[i]) + 0.5);
    protection::drop_item(&mut game, &id, at, 0);
    true
}

pub(super) fn prime(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], short: bool) {
    let mut game = Game::at(host, level);
    let id = game.native_block(pos);
    let Some(kind) = kind_of(&id) else {
        return;
    };
    if protection::banned(
        &*game.host,
        game.level.dimension_id(),
        pos,
        What::Kind(kind),
    ) {
        return;
    }
    let facing = game
        .native_block_property(pos, "facing")
        .and_then(|label| {
            Facing::ALL
                .into_iter()
                .find(|f| LABELS[usize::from(f.index())] == label)
        })
        .unwrap_or(Facing::South);
    let fuse = if short {
        blast_fuse(kind, roll(game.host, level, 1000))
    } else {
        kind.fuse()
    };
    let turn = f64::from(roll(game.host, level, 628)) / 100.0;
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let hop = [-turn.sin() * 0.02, 0.2, -turn.cos() * 0.02];
    game.set_block(pos, "minecraft:air");
    let mut state = Compound::default();
    state.insert("Name".into(), Tag::String(id.as_str().into()));
    let tags = [
        format!("{KIND_TAG}{}", kind.id()),
        format!("{FACING_TAG}{}", facing.index()),
    ];
    let mut nbt = Compound::default();
    nbt.insert("block_state".into(), Tag::Compound(state));
    nbt.insert("fuse".into(), Tag::Short(fuse as i16));
    nbt.insert("Motion".into(), motion(hop));
    nbt.insert(
        "Tags".into(),
        Tag::List(
            tags.into_iter()
                .map(|tag| Tag::String(tag.as_str().into()))
                .collect(),
        ),
    );
    let dimension = game.host.dimension();
    let lit = game.host.summon(dimension, TNT, at, nbt);
    if let Some(entity) = lit {
        rekkit_hooks::lit::tell(game.host, entity, &block_id(kind), facing.index(), fuse);
    }
    game.play_sound("minecraft:entity.tnt.primed", at, 1.0, 1.0);
}

pub(super) fn chain_tnt(game: &mut Game, pos: [i32; 3]) -> bool {
    if game.native_block(pos) != TNT {
        return false;
    }
    let fuse = 10 + roll(game.host, game.level, 20);
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let mut nbt = Compound::default();
    nbt.insert("fuse".into(), Tag::Short(fuse as i16));
    game.set_block(pos, "minecraft:air");
    let dimension = game.level.dimension_id().to_string();
    game.host.summon(&dimension, TNT, at, nbt);
    true
}

fn motion(values: [f64; 3]) -> Tag {
    Tag::List(values.map(|v| Tag::Double(v.to_bits())).into())
}

fn roll(host: &mut dyn ServerHost, level: LevelRef, n: u32) -> u32 {
    let bound = i32::try_from(n).unwrap_or(i32::MAX);
    let roll = level.with_random(host, |random| random.next_int_bound(bound));
    roll.and_then(Result::ok).map_or(0, i32::unsigned_abs)
}

pub(super) fn is_lit(tags: &[String]) -> bool {
    lit_of(tags).is_some()
}

pub(super) fn lit_of(tags: &[String]) -> Option<(Kind, Facing)> {
    let kind = tags
        .iter()
        .find_map(|tag| Kind::from_id(tag.strip_prefix(KIND_TAG)?.parse().ok()?))?;
    let facing = tags
        .iter()
        .find_map(|tag| Facing::from_index(tag.strip_prefix(FACING_TAG)?.parse().ok()?))?;
    Some((kind, facing))
}

fn fire_beside(game: &Game, pos: [i32; 3]) -> bool {
    SIDES.iter().any(|d| {
        let near = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
        FIRE.contains(&game.native_block(near).as_str())
    })
}

fn due(list: &Mutex<Vec<(String, [i32; 3])>>, dimension: &str) -> Vec<[i32; 3]> {
    let Ok(mut list) = list.lock() else {
        return Vec::new();
    };
    let (mine, rest) = std::mem::take(&mut *list)
        .into_iter()
        .partition::<Vec<_>, _>(|(at, _)| at == dimension);
    *list = rest;
    mine.into_iter().map(|(_, pos)| pos).collect()
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    for pos in due(&CHECK, level.dimension_id()) {
        let primed = {
            let game = Game::at(host, level);
            is_explosive(&game, pos)
                && (game.native_neighbor_signal(pos) > 0 || fire_beside(&game, pos))
        };
        if primed {
            prime(host, level, pos, false);
        }
    }
}

fn ban_lit(host: &mut dyn ServerHost, entity: EntityRef, kind: Kind) -> bool {
    let Some(at) = entity.position(&*host) else {
        return false;
    };
    let cell = at.map(|c| c.floor() as i32);
    if !protection::banned(&*host, host.dimension(), cell, What::Kind(kind)) {
        return false;
    }
    entity.discard(host);
    if let Some(mut game) = Game::new(host) {
        protection::drop_item(&mut game, &block_id(kind), at, 0);
    }
    true
}

pub fn fly(host: &mut dyn ServerHost, event: &mut EntityTickPreEvent<'_>) {
    if event.kind != TNT {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some((kind, facing)) = lit_of(&entity.tags(&*host).unwrap_or_default()) else {
        return;
    };
    if ban_lit(host, entity, kind) {
        event.cancelled = true;
        return;
    }
    let fuse = entity
        .nbt(host)
        .and_then(|nbt| match nbt.get(&"fuse".into()) {
            Some(Tag::Short(fuse)) => Some(*fuse),
            _ => None,
        });
    if fuse.is_some_and(|fuse| fuse <= 1) {
        burst(host, entity, kind, facing);
        event.cancelled = true;
    } else if let Some(fuse) = fuse.filter(|fuse| fuse % TELL_EVERY == 0) {
        rekkit_hooks::lit::tell(
            host,
            event.entity,
            &block_id(kind),
            facing.index(),
            fuse as u32,
        );
    }
}

const HALF_HEIGHT: f64 = 0.49;

pub(super) fn burst(host: &mut dyn ServerHost, entity: EntityRef, kind: Kind, facing: Facing) {
    let Some([x, y, z]) = entity.position(&*host) else {
        return;
    };
    entity.discard(host);
    let dimension = host.dimension();
    let source = Source {
        dig: facing.step(),
        ..Source::default()
    };
    blast::start(dimension, What::Kind(kind), source, [x, y + HALF_HEIGHT, z]);
}
