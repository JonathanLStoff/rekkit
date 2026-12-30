//! The experience orb that does not fly to players, as an entity of the mod's own.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use mod_api::*;
use ox::xp::xp_orb_no_fly::*;
use rekkit_hooks::game::Game;

use super::xp_orb_look;

const PATH: &str = "xp_orb_no_fly";
const KIND: &str = "openblocks:xp_orb_no_fly";
/// The original's 64 blocks.
const TRACKING_CHUNKS: i32 = 4;

/// An orb as the engine keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Wire)]
struct Kept {
    value: i16,
    age: i16,
    health: i16,
    fire: i16,
}

impl From<Orb> for Kept {
    fn from(orb: Orb) -> Self {
        Self {
            value: orb.value,
            age: orb.age,
            health: orb.health,
            fire: orb.fire,
        }
    }
}

impl From<Kept> for Orb {
    fn from(kept: Kept) -> Self {
        Self {
            value: kept.value,
            age: kept.age,
            health: kept.health,
            fire: kept.fire,
        }
    }
}

static ORB: AttachmentType<Kept> = AttachmentType {
    namespace: "openblocks",
    name: "xp_orb",
    default: || Orb::default().into(),
    codec: Some(AttachmentCodec {
        encode: |orb| {
            let mut saved = Compound::new();
            for (key, value) in [
                ("Value", orb.value),
                ("Age", orb.age),
                ("Health", orb.health),
                ("Fire", orb.fire),
            ] {
                saved.insert(key.into(), Tag::Short(value));
            }
            Ok(saved)
        },
        // What is missing or odd is that of a new orb.
        decode: |saved| {
            let new = Orb::default();
            let number = |key: &str, or: i16| match saved.get(&key.into()) {
                Some(Tag::Short(value)) => *value,
                Some(Tag::Int(value)) => i16::try_from(*value).unwrap_or(or),
                _ => or,
            };
            Ok(Kept {
                value: number("Value", new.value),
                age: number("Age", new.age).max(0),
                health: number("Health", new.health),
                fire: number("Fire", new.fire),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// When each player, by entity id, took their last orb.
static TAKEN: LazyLock<Mutex<HashMap<u32, i64>>> = LazyLock::new(Mutex::default);

struct NoFly;

impl EntityPartState for NoFly {
    type Data = Kept;
    const DATA: &'static AttachmentType<Kept> = &ORB;
}

#[mod_api::horizon_part]
impl EntityPart for NoFly {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        if tick(host, event.entity).is_none() {
            event.entity.discard(host);
        }
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        SIZE,
        SIZE,
        GeneralSavePolicy::Save,
        true,
        TRACKING_CHUNKS,
        1,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    if let Err(error) = r.entity_part_with_state(KIND, NoFly) {
        log::error!("{error}");
    }
}

/// Lets an orb worth `value` points lie at `at`; None where none can be.
pub fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    value: i16,
) -> Option<EntityRef> {
    let spawn = EntitySpawn::new(SpawnBody::General);
    let entity = level.spawn_entity(host, KIND, at, &spawn)?;
    if let Err(error) = ORB.set(host, Holder::Entity(entity.id()), Orb::worth(value).into()) {
        log::error!("{KIND} got no value: {error:?}");
        entity.discard(host);
        return None;
    }
    Some(entity)
}

/// The orbs whose box meets the box from `low` to `high`, and the points each is worth.
pub fn inside(game: &mut Game, low: [f64; 3], high: [f64; 3]) -> Vec<(EntityRef, i16)> {
    let found = game.level.entities_in(&*game.host, low, high);
    let mut orbs = found.unwrap_or_default();
    orbs.retain(|entity| {
        let kind = entity.kind(&*game.host);
        kind.is_some_and(|kind| kind.id(&*game.host) == KIND)
    });
    let host = &mut *game.host;
    orbs.into_iter()
        .filter_map(|orb| {
            let value = NoFly::edit_state(host, orb, |_, kept| kept.value).ok()?;
            Some((orb, value))
        })
        .collect()
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

/// One tick of the orb; None when it is gone.
fn tick(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let feet = entity.position(&*host)?;
    let middle = [feet[0], feet[1] + SIZE / 2.0, feet[2]];
    let inside = {
        let block = level.block(&*host, cell(middle));
        block.map_or(Surrounding::Air, |block| {
            Surrounding::of(block.id(&*host).as_ref())
        })
    };
    let orb = NoFly::edit_state(host, entity, |_, kept| {
        let mut orb = Orb::from(*kept);
        let lives = orb.lives_on(inside);
        *kept = orb.into();
        lives.then_some(orb)
    });
    let orb = match orb {
        Ok(orb) => orb?,
        Err(error) => {
            log::error!("{KIND} at {feet:?} removed, its value cannot be read: {error}");
            return None;
        }
    };
    let chance: [f32; 6] = level
        .with_random(host, |random| std::array::from_fn(|_| random.next_float()))
        .unwrap_or([0.5; 6]);
    let [a, b, c, d, push, pitch] = chance;
    let now = entity.velocity(&*host).unwrap_or_default();
    let mut asked = speed(now, inside == Surrounding::Lava, [a, b, c, d]);
    match inside {
        Surrounding::Lava => {
            let fizz = "minecraft:block.fire.extinguish";
            Game::at(host, level).play_sound(fizz, feet, 0.4, 2.0 + pitch * 0.4);
        }
        Surrounding::Water => {
            if let Some(flow) = level.fluid_flow(&*host, cell(middle)) {
                asked = carried(asked, [flow.x, flow.y, flow.z]);
            }
        }
        _ => {}
    }
    if stuck(&*host, level, feet) {
        let around = WAYS.map(|way| {
            let at = cell(middle);
            !full(&*host, level, std::array::from_fn(|i| at[i] + way[i]))
        });
        asked = pushed_out(asked, middle.map(|c| c - c.floor()), around, push);
    }
    let moved = entity
        .displace(host, asked, MoveCause::SelfMovement)
        .unwrap_or_default();
    let feet = entity.position(&*host)?;
    let under = level.block_state(&*host, cell([feet[0], feet[1] - 0.5, feet[2]]));
    let slipperiness = under
        .and_then(|state| host.block_states().friction(state))
        .unwrap_or(0.6);
    entity.set_velocity(host, after(asked, moved, slipperiness.into()));
    offer(host, level, entity, feet, orb.value)?;
    xp_orb_look::seen(entity, level, icon(orb.value));
    Some(())
}

/// Whether its box is in a block.
fn stuck(host: &dyn Host, level: LevelRef, [x, y, z]: [f64; 3]) -> bool {
    let half = SIZE / 2.0;
    let own = [x - half, y, z - half, x + half, y + SIZE, z + half];
    level.has_collisions(host, own) == Some(true)
}

/// Whether the block at `pos` fills its cell, floor and ceiling.
fn full(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let [x, y, z] = pos.map(|c| f64::from(c) + 0.5);
    [y - 0.45, y + 0.4].into_iter().all(|low| {
        let slice = [x - 0.4, low, z - 0.4, x + 0.4, low + 0.05, z + 0.4];
        level.has_collisions(host, slice) == Some(true)
    })
}

/// Gives the orb to a player who touches it: None when one took it.
fn offer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    feet: [f64; 3],
    value: i16,
) -> Option<()> {
    let half = SIZE / 2.0;
    let own = [
        [feet[0] - half, feet[1], feet[2] - half],
        [feet[0] + half, feet[1] + SIZE, feet[2] + half],
    ];
    let now = Game::at(host, level).game_time();
    for player in level.online_players(&*host).unwrap_or_default() {
        let body = player.entity();
        let touches = body.is_alive(&*host) == Some(true)
            && player.is_spectator(&*host) != Some(true)
            && body
                .bounding_box(&*host)
                .is_some_and(|body| within_reach(body, own));
        if !touches {
            continue;
        }
        {
            let mut taken = TAKEN.lock().unwrap_or_else(PoisonError::into_inner);
            if !may_take(taken.get(&body.id()).copied(), now) {
                continue;
            }
            taken.retain(|_, last| !may_take(Some(*last), now));
            taken.insert(body.id(), now);
        }
        // Gone first, so that nothing takes it twice.
        if !entity.discard(host) {
            return None;
        }
        let [a, b] = level
            .with_random(host, |random| std::array::from_fn(|_| random.next_float()))
            .unwrap_or([0.5; 2]);
        let pitch = 0.5 * ((a - b) * 0.7 + 1.8);
        Game::at(host, level).play_sound(
            "minecraft:entity.experience_orb.pickup",
            feet,
            0.1,
            pitch,
        );
        if let Ok(points @ 1..) = u32::try_from(value) {
            player.give_experience_points(host, points);
        }
        return None;
    }
    Some(())
}
