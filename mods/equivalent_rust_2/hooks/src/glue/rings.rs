//! The ring of ignition, the zero ring and Swiftwolf's Rending Gale.

use std::sync::{Mutex, MutexGuard, PoisonError};

use ee2::charge::{self, Cue, Sound};
use mod_api::*;
use rekkit_hooks::Game;

use super::arcana;
use super::charged::{self, Held, Tool};
use super::kit;
use super::projectile::{self, Shot};

const PREFIX: &str = "equivalent_rust_2:";
const IGNITION: &str = "ring_of_ignition";
const ZERO: &str = "zero_ring";
const SWIFTWOLF: &str = "swiftwolfs_rending_gale";
const NAMES: [&str; 3] = [IGNITION, ZERO, SWIFTWOLF];

/// Only the hotbar's rings run their timers, passives and active steps.
const HOTBAR: usize = 9;
const AIR: &str = "minecraft:air";
const SNOW: &str = "minecraft:snow";
const FIRE: &str = "minecraft:fire";
const ICE: &str = "minecraft:ice";
const OBSIDIAN: &str = "minecraft:obsidian";
const WATER: &str = "minecraft:water";
const LAVA: &str = "minecraft:lava";
const LOGS: [&str; 2] = ["minecraft:oak_log", "minecraft:oak_leaves"];
const ON_FIRE: &str = "minecraft:on_fire";
/// setFire(60), read as 60 seconds of 20 ticks.
const FIRE_TICKS: i32 = 60 * 20;
/// The box of the active steps, and the cube of the fire and freeze spreads, each side of the feet.
const REACH: f64 = 5.0;
const CUBE: i32 = 4;
/// The push reaches 6 blocks: its distance to the fourth power is at most 6^4.
const PUSH_REACH_4: f64 = 1296.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ring {
    Ignition,
    Zero,
    Swiftwolf,
}

fn ring_of(id: &str) -> Option<Ring> {
    match id.strip_prefix(PREFIX)? {
        IGNITION => Some(Ring::Ignition),
        ZERO => Some(Ring::Zero),
        SWIFTWOLF => Some(Ring::Swiftwolf),
        _ => None,
    }
}

pub struct Ignition;
impl Tool for Ignition {
    fn release(&self, game: &mut Game, held: &mut Held) {
        act(game, held);
    }
    fn left_click(&self, game: &mut Game, _held: &mut Held) {
        sfx(game, "wall", 1.0, 1.0);
        projectile::launch(game, Shot::Fire);
    }
}

pub struct Zero;
impl Tool for Zero {
    fn release(&self, game: &mut Game, held: &mut Held) {
        act(game, held);
    }
    fn left_click(&self, game: &mut Game, _held: &mut Held) {
        let pitch = 0.4 / (roll_unit(game) * 0.4 + 0.8);
        if let Some(at) = game.feet() {
            game.play_sound("minecraft:entity.arrow.shoot", at, 0.5, pitch);
        }
        projectile::launch(game, Shot::Ice);
    }
}

pub struct Swiftwolf;
impl Tool for Swiftwolf {
    fn release(&self, game: &mut Game, held: &mut Held) {
        act(game, held);
    }
    fn extra(&self, game: &mut Game, held: &mut Held) {
        toggle2(game, held);
    }
}

/// The right click in air is the release's effect, on the server.
struct RingUse;

#[mod_api::horizon_part]
impl ItemPart for RingUse {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let held = charged::state_of(&game, event.stack)?;
        act(&mut game, &held);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in NAMES {
        let item = r.item_key(&format!("{PREFIX}{name}"));
        r.item_part(item, RingUse);
    }
}

/// Server tick of a player: the hotbar's rings take their passive, timer and active steps, and
/// the Swiftwolf ring's flight follows whether one is switched on.
pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(base) = Game::new(host) else {
        return;
    };
    let mut game = base.with_player(player.uuid(), None);
    let me = player.entity();
    let mut wind = false;
    for slot in 0..HOTBAR {
        let Some(stack) = read(&mut game, slot) else {
            continue;
        };
        let Some(mut held) = charged::state_of(&game, &stack) else {
            continue;
        };
        if arcana::owns(&held.id) {
            held.slot = slot;
            wind |= arcana::tick(&mut game, me, &mut held);
            continue;
        }
        let Some(ring) = ring_of(&held.id) else {
            continue;
        };
        let before = held.state;
        passive(&mut game, me, ring);
        timer(&mut game, me, ring, &mut held);
        wind |= ring == Ring::Swiftwolf && held.state.active;
        if held.state != before {
            commit(&mut game, slot, &held);
        }
    }
    flight(&mut game, player, wind);
}

/// What a right click in air or a release does: a fire wall, a freeze area or the gale.
fn act(game: &mut Game, held: &Held) {
    let Some(ring) = ring_of(&held.id) else {
        return;
    };
    let charge = i32::from(held.state.charge);
    match ring {
        Ring::Ignition => {
            sfx(game, "wall", 1.0, 1.0);
            fire_wall(game, charge);
        }
        Ring::Zero => {
            sfx(game, "wall", 1.0, 1.0);
            freeze_area(game, charge);
        }
        Ring::Swiftwolf => {
            sfx(game, "gust", 0.6, 1.0);
            projectile::launch(game, Shot::Wind);
        }
    }
}

/// The passive of a hotbar ring, every tick: Ignition clears the fire under the feet, and the
/// Swiftwolf ring keeps fall distance at zero.
fn passive(game: &mut Game, me: EntityRef, ring: Ring) {
    match ring {
        Ring::Ignition => {
            if let Some(feet) = game.feet() {
                clear_fire_below(game, block_at(feet));
            }
        }
        Ring::Swiftwolf => {
            me.reset_fall_distance(game.host);
        }
        Ring::Zero => {}
    }
}

/// The fuel timer: spent per tick by each active flag (the second flag twice as fast), refilled
/// from fuel when it runs out, and the flags switch off when there is none. While running, the
/// active step of the ring runs.
fn timer(game: &mut Game, me: EntityRef, ring: Ring, held: &mut Held) {
    let one = held.kind.can_activate && held.state.active;
    let two = held.kind.can_activate2 && held.state.active2;
    let spend = i32::from(one) + 2 * i32::from(two);
    if spend == 0 {
        return;
    }
    held.state.fuel_remaining -= spend;
    if held.state.fuel_remaining <= 0 {
        charged::consume_reagent(game, &mut held.state.fuel_remaining);
    }
    if held.state.fuel_remaining <= 0 {
        if one {
            charged::toggle_base(game, held);
        }
        if two {
            toggle2(game, held);
        }
        return;
    }
    if one {
        match ring {
            Ring::Ignition => burn(game, me),
            Ring::Zero => freeze(game, me),
            Ring::Swiftwolf => {}
        }
    }
    if two {
        push(game, me);
    }
}

/// The Swiftwolf ring's second flag, as its key press and its timer switch it.
fn toggle2(game: &mut Game, held: &mut Held) {
    let roll = roll_unit(game);
    play(game, charge::toggle2(&mut held.state, held.kind, roll));
}

/// The flight a switched-on Swiftwolf ring gives a survival or adventure player. Creative and
/// spectator players keep their own flight; a player who loses the ring loses the flight again.
fn flight(game: &mut Game, player: PlayerRef, wanted: bool) {
    let uuid = player.uuid();
    let free = player.is_creative(&*game.host) == Some(true)
        || player.is_spectator(&*game.host) == Some(true);
    let was = granted(uuid);
    if !free && wanted {
        mark(uuid, true);
        set_may_fly(game, player, true);
    } else if was {
        mark(uuid, false);
        if !free {
            set_may_fly(game, player, false);
        }
    }
}

fn set_may_fly(game: &mut Game, player: PlayerRef, on: bool) {
    let Some(mut abilities) = player.abilities(&*game.host) else {
        return;
    };
    if abilities.may_fly == on {
        return;
    }
    abilities.may_fly = on;
    let entity = player.entity();
    let liquid = entity.is_in_water(&*game.host) == Some(true)
        || entity.is_in_lava(&*game.host) == Some(true);
    if !on && !liquid {
        abilities.flying = false;
    }
    player.set_abilities(game.host, abilities);
}

static GRANTED: Mutex<Vec<u128>> = Mutex::new(Vec::new());

fn granted_list() -> MutexGuard<'static, Vec<u128>> {
    GRANTED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn granted(uuid: u128) -> bool {
    granted_list().contains(&uuid)
}

fn mark(uuid: u128, on: bool) {
    let mut list = granted_list();
    list.retain(|known| *known != uuid);
    if on {
        list.push(uuid);
    }
}

/// The fire wall in front of the player: 3 deep, 4 high, 6 * charge + 1 wide, on air or snow
/// that has a block below. Charge 0 makes none.
pub(super) fn fire_wall(game: &mut Game, charge: i32) {
    if charge < 1 {
        return;
    }
    let (Some(feet), Some([yaw, _])) = (game.feet(), game.look()) else {
        return;
    };
    let origin = block_at(feet);
    let facing = ((f64::from(yaw) * 4.0 / 360.0 + 0.5).floor() as i32) & 3;
    for long in -1..=1 {
        for high in -2..=1 {
            for wide in -3 * charge..=3 * charge {
                let (dx, dz) = match facing {
                    3 => (long, wide),
                    2 => (wide, -long),
                    1 => (-long, wide),
                    _ => (wide, long),
                };
                let pos = add(origin, [dx, high, dz]);
                let open = matches!(game.native_block(pos).as_str(), AIR | SNOW);
                if open && game.native_block(add(pos, [0, -1, 0])) != AIR {
                    game.set_block(pos, FIRE);
                }
            }
        }
    }
}

/// The active burn: living things near the player catch fire now and then, and fire spreads
/// through the cube around the feet to the wood next to it.
pub(super) fn burn(game: &mut Game, me: EntityRef) {
    for entity in living_near(game, me) {
        if kit::roll(game, 30) == 0 {
            let _ = entity.hurt(game.host, ON_FIRE, 5.0, None, None);
            let _ = entity.set_remaining_fire_ticks(game.host, FIRE_TICKS);
        }
    }
    let Some(feet) = game.feet() else {
        return;
    };
    let origin = block_at(feet);
    for x in -CUBE..=CUBE {
        for y in -CUBE..=CUBE {
            for z in -CUBE..=CUBE {
                if !kept(x, y, z) || kit::roll(game, 120) != 0 {
                    continue;
                }
                let pos = add(origin, [x, y, z]);
                let below = add(pos, [0, -1, 0]);
                let air_over_ground =
                    game.native_block(pos) == AIR && game.native_block(below) != AIR;
                if air_over_ground || touches_wood(game, pos) {
                    game.set_block(pos, FIRE);
                }
            }
        }
    }
}

/// The zero ring's freeze area: snow on air over solid, ice on water, obsidian on a lava source,
/// each cell with a block of air above it. Its reach grows by one per charge.
pub(super) fn freeze_area(game: &mut Game, charge: i32) {
    let Some(feet) = game.feet() else {
        return;
    };
    let origin = block_at(feet);
    let reach = charge + 1;
    for x in -reach..=reach {
        for z in -reach..=reach {
            for y in -2..=1 {
                freeze_cell(game, add(origin, [x, y, z]), [1, 1, 1]);
            }
        }
    }
}

/// The zero ring's active freeze: living things moving along +X or +Z lose most of that motion,
/// and the cube around the feet freezes now and then.
pub(super) fn freeze(game: &mut Game, me: EntityRef) {
    for entity in living_near(game, me) {
        let Some(v) = entity.velocity(&*game.host) else {
            continue;
        };
        if v[0] > 0.0 || v[2] > 0.0 {
            let _ = entity.set_velocity(game.host, [v[0] * 0.2, v[1], v[2] * 0.2]);
        }
    }
    let Some(feet) = game.feet() else {
        return;
    };
    let origin = block_at(feet);
    for x in -CUBE..=CUBE {
        for y in -CUBE..=CUBE {
            for z in -CUBE..=CUBE {
                if kept(x, y, z) {
                    freeze_cell(game, add(origin, [x, y, z]), [20, 3, 3]);
                }
            }
        }
    }
}

/// The swiftwolf's push: each living thing (not a player) within 6 blocks of the player is
/// pushed away from it, its motion changed by a fixed step on X and Z.
pub(super) fn push(game: &mut Game, me: EntityRef) {
    let Some(from) = centre(game, me) else {
        return;
    };
    for entity in living_near(game, me) {
        if is_player(game, entity) {
            continue;
        }
        let Some(at) = centre(game, entity) else {
            continue;
        };
        let away = [at[0] - from[0], at[1] - from[1], at[2] - from[2]];
        let d2: f64 = away.iter().map(|a| a * a).sum();
        let d4 = d2 * d2;
        if d4 <= 0.0 || d4 > PUSH_REACH_4 {
            continue;
        }
        let raw = away.map(|a| a * (0.02 * 216.0 / d4));
        let step = |a: f64| {
            if a > 0.0 {
                0.12
            } else if a < 0.0 {
                -0.12
            } else {
                0.0
            }
        };
        let y = if raw[1] > 0.2 || raw[1] < -0.1 {
            0.12
        } else {
            raw[1]
        };
        let inc = [step(raw[0]), y, step(raw[2])];
        let Some(v) = entity.velocity(&*game.host) else {
            continue;
        };
        let _ = entity.set_velocity(game.host, std::array::from_fn(|i| v[i] + inc[i]));
    }
}

/// The cells of the spreads, all but the centre column next to the feet.
fn kept(x: i32, y: i32, z: i32) -> bool {
    (x.abs() >= 2 || y != 0) && (z.abs() >= 2 || y != 0)
}

/// One cell of a freeze. `odds` holds the 1-in-n chance of snow, ice and obsidian.
fn freeze_cell(game: &mut Game, pos: [i32; 3], odds: [u32; 3]) {
    let here = game.native_block(pos);
    let above = add(pos, [0, 1, 0]);
    if here == AIR {
        let below = add(pos, [0, -1, 0]);
        if solid(game, below) && kit::roll(game, odds[0]) == 0 {
            game.set_block(pos, SNOW);
        }
    } else if game.native_block(above) == AIR {
        if here == WATER && kit::roll(game, odds[1]) == 0 {
            game.set_block(pos, ICE);
        } else if here == LAVA
            && game.native_block_property(pos, "level").as_deref() == Some("0")
            && kit::roll(game, odds[2]) == 0
        {
            game.set_block(pos, OBSIDIAN);
        }
    }
}

/// shortcut: solid is approximated as "not air, water, lava, fire or snow"; the block's solid
/// material flag is not read.
fn solid(game: &Game, pos: [i32; 3]) -> bool {
    !matches!(
        game.native_block(pos).as_str(),
        AIR | WATER | LAVA | FIRE | SNOW
    )
}

/// Clears the fire on the nine cells one below the feet.
pub(super) fn clear_fire_below(game: &mut Game, origin: [i32; 3]) {
    for dx in -1..=1 {
        for dz in -1..=1 {
            let pos = add(origin, [dx, -1, dz]);
            if game.native_block(pos) == FIRE {
                game.set_block(pos, AIR);
            }
        }
    }
}

fn touches_wood(game: &Game, pos: [i32; 3]) -> bool {
    let faces: [[i32; 3]; 7] = [
        [0, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    faces
        .iter()
        .any(|d| LOGS.contains(&game.native_block(add(pos, *d)).as_str()))
}

/// The living things in the box around the feet, the player's own entity left out.
pub(super) fn living_near(game: &mut Game, me: EntityRef) -> Vec<EntityRef> {
    let Some(feet) = game.feet() else {
        return Vec::new();
    };
    let min = feet.map(|v| v - REACH);
    let max = feet.map(|v| v + REACH);
    let found = game
        .level
        .entities_in(game.host, min, max)
        .unwrap_or_default();
    let mut living = Vec::new();
    for entity in found {
        if entity != me && game.host.living(entity).is_some() {
            living.push(entity);
        }
    }
    living
}

pub(super) fn is_player(game: &Game, entity: EntityRef) -> bool {
    entity
        .kind(&*game.host)
        .is_some_and(|kind| kind.id(&*game.host) == "minecraft:player")
}

fn centre(game: &Game, entity: EntityRef) -> Option<[f64; 3]> {
    let [min, max] = entity.bounding_box(&*game.host)?;
    Some(std::array::from_fn(|i| (min[i] + max[i]) / 2.0))
}

fn block_at(feet: [f64; 3]) -> [i32; 3] {
    feet.map(|v| v.floor() as i32)
}

fn add(a: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| a[i] + d[i])
}

/// A uniform value in 0..1, as the charged module's pitches take it.
pub(super) fn roll_unit(game: &mut Game) -> f32 {
    f32::from(u16::try_from(kit::roll(game, 1000)).unwrap_or(0)) / 1000.0
}

/// A sound of this mod at the feet.
pub(super) fn sfx(game: &mut Game, name: &str, volume: f32, pitch: f32) {
    if let Some(at) = game.feet() {
        kit::sound(game, at, name, volume, pitch);
    }
}

/// Plays a toggle's cue at the feet.
fn play(game: &mut Game, cue: Option<Cue>) {
    let Some(cue) = cue else {
        return;
    };
    let name = match cue.sound {
        Sound::ChargeTick => "chargetick",
        Sound::Flash => "flash",
        Sound::Break => "break",
        Sound::Heal => "heal",
    };
    sfx(game, name, cue.volume, cue.pitch);
}

/// The stack in a player's inventory slot, as the engine has it.
pub(super) fn read(game: &mut Game, slot: usize) -> Option<ItemStack> {
    let stack = game.slot(slot)?;
    game.engine(&stack)
}

/// Writes the held state into `slot`, but only when the same item is still there.
pub(super) fn commit(game: &mut Game, slot: usize, held: &Held) {
    let Some(mut now) = read(game, slot) else {
        return;
    };
    if game.item_id(now.item()) != held.id {
        return;
    }
    charged::save(game, &mut now, held);
    let copy = game.stack(&now);
    game.set_slot(slot, Some(&copy));
}
