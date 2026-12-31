//! The item cannon in the world: it takes a stack from an inventory beside it and shoots it, and
//! takes its target from the pointer.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use ox::base::pointer::Pointable;
use ox::world::cannon::{Aim, Cannons, PERIOD, PICKUP_DELAY, Standing};
use rekkit_hooks::game::Game;

use super::projectile;
use crate::base::carries::carries;
use crate::base::pointer::takes_pointer;

pub const CANNON: &str = "openblocks:cannon";
const PITCH: &str = "targetPitch";
const YAW: &str = "targetYaw";
const SPEED: &str = "targetSpeed";
/// The game time of the last shot, for the recoil and the smoke on the clients.
const FIRED: &str = "fired";

/// The sides in the order the original asks them.
const SIDES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

static SMOKE: OnceLock<[ParticleKey; 2]> = OnceLock::new();

type Place = (String, [i32; 3]);

/// In single player both sides are in one process, and each turns its own.
static SERVERS: LazyLock<Mutex<Cannons<Place>>> = LazyLock::new(Mutex::default);
static CLIENTS: LazyLock<Mutex<Cannons<[i32; 3]>>> = LazyLock::new(Mutex::default);

fn lock<T>(cannons: &Mutex<T>) -> MutexGuard<'_, T> {
    cannons.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let air = r.block_key("minecraft:air");
    let smoke = ["minecraft:large_smoke", "minecraft:smoke"].map(|id| r.particle_key(id));
    let _ = SMOKE.set(smoke);
    let entity = r.block_entity_type("cannon").blocks(&["cannon"]).build();
    if let Err(error) = r.block_entity_part(&entity, Cannon { air }) {
        log::error!("{CANNON}: {error:?}");
    }
    takes_pointer(CANNON, Target);
}

pub fn server_stopped() {
    lock(&SERVERS).clear();
}

/// How the client's cannon at `pos` stands.
pub fn standing(pos: [i32; 3]) -> Standing {
    lock(&CLIENTS).at(&pos)
}

struct Cannon {
    air: BlockKey,
}

/// Whether the block under `pos` carries it (`isOnTopOfSolidBlock`).
fn stands(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> bool {
    carries(level, [x, y - 1, z], BlockFace::Up)
}

#[mod_api::horizon_part]
impl BlockPart for Cannon {
    /// Only on top of a solid block, clicked from above.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if event.context.face == Direction::Up && stands(level, event.context.pos) {
            None
        } else {
            Some(None)
        }
    }

    /// It drops when that block goes.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down || stands(level, event.pos) {
            return None;
        }
        BlockState::of(&level.block_states(), self.air, &[]).ok()
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Cannon {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        write(&mut nbt, Aim::TOLD);
        Some(nbt)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, read(&event.entity.nbt));
        if let Some(at) = fired(&event.entity.nbt) {
            sent.insert(FIRED.into(), Tag::Long(at));
        }
        Some(sent)
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        match host {
            HostSide::Server(_) => lock(&SERVERS).forget(&place(event.level, event.pos)),
            HostSide::Client(_) => lock(&CLIENTS).forget(&event.pos),
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let now = game.game_time();
        let told = read(&event.entity.nbt);
        let aim = lock(&SERVERS).tick(&place(game.level, pos), told, now);
        if now % PERIOD != 0 || game.native_neighbor_signal(pos) == 0 {
            return;
        }
        if shoot(&mut game, pos, aim).is_some() {
            event.entity.nbt.insert(FIRED.into(), Tag::Long(now));
            game.sync(pos);
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let level = host.local_player().and_then(|player| player.level(host));
        let Some(now) = level.and_then(|level| level.game_time(host)) else {
            return;
        };
        let nbt = &event.entity.nbt;
        let (aim, shot) = {
            let mut cannons = lock(&CLIENTS);
            let aim = cannons.tick(&event.pos, read(nbt), now);
            (aim, cannons.hears(&event.pos, fired(nbt), now))
        };
        let Some([large, small]) = SMOKE.get().filter(|_| shot) else {
            return;
        };
        for i in 0..20 {
            let from = aim.smoke(now.wrapping_mul(20).wrapping_add(i));
            let at = std::array::from_fn(|i| f64::from(event.pos[i]) + from[i]);
            let smoke = if i < 4 { large } else { small };
            host.add_particle(&ParticleOptions::simple(*smoke), at, [0.0; 3]);
        }
    }
}

fn place(level: LevelRef, pos: [i32; 3]) -> Place {
    (level.dimension_id().to_string(), pos)
}

/// Shoots the first stack beside it; None when there is none.
fn shoot(game: &mut Game, pos: [i32; 3], aim: Aim) -> Option<()> {
    let stack = take(game, pos)?;
    let middle = pos.map(|v| f64::from(v) + 0.5);
    if !projectile::shoot(game, middle, &stack, aim.motion(), PICKUP_DELAY) {
        log::warn!("{CANNON} at {pos:?} could not shoot; its item lies beside it");
        let _ = game.level.pop_resource(game.host, pos, stack);
        return None;
    }
    game.play_sound("openblocks:cannon.activate", middle, 0.2, 1.0);
    Some(())
}

/// Takes the whole first stack out of the first inventory that has one.
fn take(game: &mut Game, pos: [i32; 3]) -> Option<ItemStack> {
    for side in SIDES {
        let beside = std::array::from_fn(|i| pos[i] + side[i]);
        if !game.is_loaded(beside) {
            continue;
        }
        let slots = game.stored(beside);
        let first = (0..)
            .zip(slots)
            .find_map(|(slot, stack)| Some((slot, stack?)));
        if let Some((slot, stack)) = first
            && game.set_item_slot(beside, slot, None)
        {
            return Some(stack);
        }
    }
    None
}

/// What the pointer tells it.
struct Target;

impl Pointable<Game<'_>> for Target {
    fn on_pointing_start(&self, game: &mut Game<'_>, _at: [i32; 3]) {
        tell(game, "openblocks.misc.selected_cannon", &[]);
    }

    fn on_pointing_end(&self, game: &mut Game<'_>, at: [i32; 3], hit: [i32; 3]) {
        let told = Aim::at(at, hit);
        let taken = game.native_with_mod_block_entity(at, |entity| write(&mut entity.nbt, told));
        if taken.is_none() {
            return;
        }
        tell(game, "openblocks.misc.pointed_cannon", &hit);
        let now = game.game_time();
        lock(&SERVERS).turn(&place(game.level, at), told, now);
        game.sync(at);
    }
}

fn tell(game: &mut Game, key: &str, numbers: &[i32]) {
    let numbers = numbers.iter().map(|n| Text::literal(n.to_string()));
    let line = Text::translate(key, numbers.collect());
    if let Some(player) = game.player().and_then(|id| game.host.player(id)) {
        let _ = player.tell(game.host, line);
    }
}

fn read(nbt: &Compound) -> Aim {
    let number = |key: &str| match nbt.get(&key.into()) {
        Some(Tag::Double(bits)) => Some(f64::from_bits(*bits)),
        _ => None,
    };
    Aim::read(number(PITCH), number(YAW), number(SPEED))
}

fn write(nbt: &mut Compound, aim: Aim) {
    for (key, value) in [(PITCH, aim.pitch), (YAW, aim.yaw), (SPEED, aim.speed)] {
        nbt.insert(key.into(), Tag::Double(value.to_bits()));
    }
}

fn fired(nbt: &Compound) -> Option<i64> {
    match nbt.get(&FIRED.into()) {
        Some(Tag::Long(at)) => Some(*at),
        _ => None,
    }
}
