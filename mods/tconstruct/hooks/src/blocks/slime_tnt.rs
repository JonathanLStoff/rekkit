use std::collections::VecDeque;
use std::sync::Mutex;

use mod_api::*;
use rekkit_hooks::Game;

const QUEUE_CAP: usize = 4096;
const DRAIN_PER_TICK: usize = 256;
const SLIME: &str = "tconstruct:slime_explosive";
const TNT: &str = "minecraft:tnt";
const AIR: &str = "minecraft:air";
const ARROW: &str = "minecraft:arrow";
const FLINT: &str = "minecraft:flint_and_steel";
const PRIMED_SOUND: &str = "minecraft:entity.tnt.primed";
const POWER: f32 = 5.0;
pub(crate) const LIT_FUSE: i16 = 80;
const CHAIN_FUSE: i16 = 20;

fn at(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn prime(game: &mut Game, dimension: &str, pos: [i32; 3], fuse: i16) {
    if game.native_block(pos) != SLIME {
        return;
    }
    let centre = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let mut nbt = Compound::default();
    nbt.insert("fuse".into(), Tag::Short(fuse));
    nbt.insert("explosion_power".into(), Tag::Float(POWER.to_bits()));
    if game.host.summon(dimension, TNT, centre, nbt).is_none() {
        return;
    }
    game.set_block(pos, AIR);
    game.play_sound(PRIMED_SOUND, centre, 1.0, 1.0);
}

pub(crate) fn ignite(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], fuse: i16) {
    let mut game = Game::at(host, level);
    prime(&mut game, level.dimension_id(), pos, fuse);
}

static QUEUE: Mutex<VecDeque<(String, [i32; 3])>> = Mutex::new(VecDeque::new());

fn queue(dimension: &str, pos: [i32; 3]) {
    let Ok(mut queue) = QUEUE.lock() else {
        return;
    };
    if queue.len() < QUEUE_CAP {
        queue.push_back((dimension.to_string(), pos));
    }
}

pub fn drain(host: &mut dyn ServerHost) {
    let jobs: Vec<(String, [i32; 3])> = {
        let Ok(mut queue) = QUEUE.lock() else {
            return;
        };
        let take = queue.len().min(DRAIN_PER_TICK);
        queue.drain(..take).collect()
    };
    for (dimension, pos) in jobs {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let mut game = Game::at(&mut *host, level);
        if game.native_block(pos) == SLIME && game.level.has_neighbor_signal(&*game.host, pos) {
            prime(&mut game, &dimension, pos, LIT_FUSE);
        }
    }
}

pub fn stopped() {
    if let Ok(mut queue) = QUEUE.lock() {
        queue.clear();
    }
}

fn burning(host: &mut dyn ServerHost, arrow: EntityRef) -> bool {
    arrow.fire_ticks(host).is_some_and(|ticks| ticks > 0)
}

pub(crate) fn strike(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let mut game = Game::at(host, level);
    if game.native_block(pos) != SLIME {
        return false;
    }
    prime(&mut game, level.dimension_id(), pos, LIT_FUSE);
    true
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    if event.kind != ARROW {
        return;
    }
    let Some(arrow) = host.entity(event.projectile) else {
        return;
    };
    if !burning(host, arrow) {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    ignite(host, level, event.block, LIT_FUSE);
}

struct Slime;

#[mod_api::horizon_part]
impl BlockPart for Slime {
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        level.schedule_block_tick(at(event.pos), event.state.block(), 1);
    }

    fn tick_block(&self, _: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        queue(event.dimension.key().id(), at(event.pos));
        Flow::Cancel
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.item_id(held.item()) != FLINT {
            return None;
        }
        game.damage_held(1);
        let dimension = game.level.dimension_id();
        prime(&mut game, dimension, pos, LIT_FUSE);
        Some(InteractionResult::Success)
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let Some(level) = host.level(event.explosion.dimension) else {
            return;
        };
        ignite(host, level, at(event.pos), CHAIN_FUSE);
    }
}

pub(crate) fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key(SLIME);
    registrar.block_part(block, Slime);
}
