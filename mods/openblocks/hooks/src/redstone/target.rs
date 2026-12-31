use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::redstone::target::{HELD, can_be_taken, in_cell, rests_at, strength, touches_again};
use rekkit_hooks::game::Game;

use super::{Side, fallen, on_solid, truth};

const TARGET: &str = "openblocks:target";

const FACING: &str = "facing";
const ACTIVE: &str = "active";
const STRENGTH: &str = "strength";

const ARROWS: [&str; 3] = [
    "minecraft:arrow",
    "minecraft:spectral_arrow",
    "minecraft:trident",
];

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let air = r.block_key("minecraft:air");
    let entity = r.block_entity_type("target").blocks(&["target"]).build();
    if let Err(error) = r.block_entity_part(&entity, Target { air }) {
        log::error!("{TARGET}: {error:?}");
    }
}

type Place = (String, [i32; 3]);

#[derive(Default)]
struct Boards {
    last: Option<u32>,
    hits: HashMap<Place, u8>,
    held: HashMap<Place, i32>,
}

static BOARDS: LazyLock<Mutex<Boards>> = LazyLock::new(Mutex::default);

fn boards() -> MutexGuard<'static, Boards> {
    BOARDS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn hears() -> bool {
    !boards().held.is_empty()
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    if event.cancelled || event.entity.is_some() || !ARROWS.contains(&event.kind) {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let velocity = host
        .entity(event.projectile)
        .and_then(|arrow| arrow.velocity(host))
        .unwrap_or_default();
    let game = Game::at(host, level);
    if game.native_block(event.block) != TARGET || !is_active(&game, event.block) {
        return;
    }
    let along_x = game
        .native_block_property(event.block, FACING)
        .is_some_and(|facing| looks_along_x(&facing));
    let at = rests_at(event.at, velocity);
    let mut boards = boards();
    boards.last = Some(event.projectile);
    boards.hits.insert(
        (event.dimension.to_string(), event.block),
        strength(at, event.block, along_x),
    );
}

struct Target {
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Target {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let context = &event.context;
        if context.face != Direction::Up || !on_solid(level, context.pos) {
            return Some(None);
        }
        let facing = Side::towards_player(context.yaw).name;
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down || on_solid(level, event.pos) {
            return None;
        }
        fallen(level, self.air)
    }

    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if level.is_client_side() || !ARROWS.contains(&event.kind) {
            return;
        }
        let Some(arrow) = level.swept_entity() else {
            return;
        };
        let BlockPos { x, y, z } = event.pos;
        if arrow.velocity == [0.0; 3] || !in_cell(arrow.position, [x, y, z]) {
            return;
        }
        let Ok(id) = u32::try_from(event.entity) else {
            return;
        };
        let active = level.state_property(event.state, ACTIVE) == Some("true");
        let along_x = level
            .state_property(event.state, FACING)
            .is_some_and(looks_along_x);
        let mut boards = boards();
        if touches_again(&mut boards.last, id) && active {
            boards.hits.insert(
                (event.dimension.to_string(), [x, y, z]),
                strength(arrow.position, [x, y, z], along_x),
            );
        }
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        event.signal = level
            .state_property(event.state, STRENGTH)
            .and_then(|strength| strength.parse().ok())
            .unwrap_or(0);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Target {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        nbt.insert(ACTIVE.into(), Tag::Byte(0));
        Some(nbt)
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        if let HostSide::Server(_) = host {
            let place = (event.level.dimension_id().to_string(), event.pos);
            let mut boards = boards();
            boards.held.remove(&place);
            boards.hits.remove(&place);
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        score(&mut game, pos);

        let powered = game.native_neighbor_signal(pos) > 0;
        if powered != is_active(&game, pos) {
            drop_arrows(&mut game, pos);
            let name = if powered {
                "openblocks:target.open"
            } else {
                "openblocks:target.close"
            };
            game.play_sound(name, pos.map(|v| f64::from(v) + 0.5), 0.5, 1.0);
            game.native_set_block_property(pos, ACTIVE, truth(powered));
        }
        let saved = Tag::Byte(i8::from(powered));
        if event.entity.nbt.get(&ACTIVE.into()) == Some(&saved) {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            event.entity.nbt.insert(ACTIVE.into(), saved);
        }
    }
}

fn score(game: &mut Game, pos: [i32; 3]) {
    let place = (game.level.dimension_id().to_string(), pos);
    let (hit, held) = {
        let mut boards = boards();
        (boards.hits.remove(&place), boards.held.get(&place).copied())
    };
    if held.is_none() {
        give(game, pos, 0);
    }
    if let Some(strength) = hit {
        give(game, pos, strength);
    }
    let left = match hit {
        Some(_) => HELD - 1,
        None => (held.unwrap_or(0) - 1).max(0),
    };
    if left == 0 && held == Some(1) {
        give(game, pos, 0);
    }
    boards().held.insert(place, left);
}

fn give(game: &mut Game, pos: [i32; 3], strength: u8) {
    let strength = strength.to_string();
    if game.native_block_property(pos, STRENGTH).as_ref() != Some(&strength) {
        game.native_set_block_property(pos, STRENGTH, &strength);
    }
}

fn drop_arrows(game: &mut Game, pos: [i32; 3]) {
    let low = pos.map(|v| f64::from(v) - 0.1);
    let high = pos.map(|v| f64::from(v) + 1.1);
    let found = game.level.entities_in(&*game.host, low, high);
    for arrow in found.unwrap_or_default() {
        let kind = arrow.kind(&*game.host);
        let is_arrow = kind.is_some_and(|kind| ARROWS.contains(&kind.id(&*game.host).as_str()));
        if !is_arrow {
            continue;
        }
        let Some(nbt) = arrow.nbt(game.host) else {
            continue;
        };
        let byte = |key: &str| match nbt.get(&key.into()) {
            Some(Tag::Byte(value)) => *value,
            _ => 0,
        };
        if !can_be_taken(byte("inGround") != 0, byte("pickup"), byte("shake")) {
            continue;
        }
        let Some(item) = nbt.get(&"item".into()).cloned() else {
            continue;
        };
        arrow.discard(game.host);
        drop_item(game, pos, item);
    }
}

fn drop_item(game: &mut Game, pos: [i32; 3], item: Tag) {
    let scatter = game
        .level
        .with_random(game.host, |random| {
            [(); 3].map(|()| f64::from(random.next_float()) * 0.7 + 0.15)
        })
        .unwrap_or([0.5; 3]);
    let at = std::array::from_fn(|i| f64::from(pos[i]) + scatter[i]);
    let mut nbt = Compound::default();
    nbt.insert("Item".into(), item);
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    let dimension = game.level.dimension_id();
    game.host.summon(dimension, "minecraft:item", at, nbt);
}

fn is_active(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block_property(pos, ACTIVE).as_deref() == Some("true")
}

fn looks_along_x(facing: &str) -> bool {
    matches!(facing, "east" | "west")
}
