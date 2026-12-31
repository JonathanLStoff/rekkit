//! What a floating egg lifts, and how it comes down again (`TileEntityGoldenEgg.pickUpBlock`,
//! `dropBlocks`, `EntityBlock.onUpdate`).
//!
//! A lifted block is the crane's (`crane::carried`), which never loses or doubles what it holds;
//! here it only moves. It rises as long as its egg floats, and falls once that is over in any way:
//! the egg burst, broken, replaced, pushed or unloaded. One that is loaded falls: that it was
//! lifted is saved with it. Where it lands it goes back into the world.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::egg::golden_egg::{GOLDEN_EGG, middle};
use ox::egg::golden_egg_lift::{Flight, cell};
use ox::egg::golden_egg_stages::Stage;

use super::golden_egg::stage_of;
use crate::crane::carried;

const STAND_IN: u128 = 0x6f70_656e_626c_4f63_8b73_676f_6c64_6567;
const HOME: &str = "home";

/// Where it was taken from: only one an egg lifted has this.
static LIFTED: AttachmentType<Option<[i32; 3]>> = AttachmentType {
    namespace: "openblocks",
    name: "egg_lifted",
    default: || None,
    codec: Some(AttachmentCodec {
        encode: |home| {
            let mut saved = Compound::new();
            if let Some(home) = home {
                saved.insert(HOME.into(), Tag::IntArray(home.to_vec()));
            }
            Ok(saved)
        },
        decode: |saved| match saved.get(&HOME.into()) {
            Some(Tag::IntArray(home)) => Ok(home.as_slice().try_into().ok()),
            _ => Ok(None),
        },
    }),
    copy_on_death: false,
    sync: false,
};

#[derive(Clone, Copy)]
struct Lifted {
    /// None for one that came out of a save.
    egg: Option<[i32; 3]>,
    home: [i32; 3],
    flight: Flight,
}

static FLYING: LazyLock<Mutex<HashMap<EntityRef, Lifted>>> = LazyLock::new(Mutex::default);

fn flying() -> MutexGuard<'static, HashMap<EntityRef, Lifted>> {
    FLYING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn server_stopped() {
    flying().clear();
}

/// One tick of a floating egg at `egg`: in one of six it tries to lift a block around it.
pub fn try_one(host: &mut dyn ServerHost, level: LevelRef, egg: [i32; 3]) -> Option<()> {
    if !settings().egg.pick_blocks {
        return None;
    }
    let home = level.with_random(host, |random| {
        cell(egg, |below| random.next_int_bound(below).unwrap_or(0))
    })??;
    if !carried::is_liftable(&*host, level, home) {
        return None;
    }
    // Who asks: protected land is not his, so nothing is lifted there.
    let stand_in = host.fake_player(level, STAND_IN, "[OpenBlocks]")?;
    let taken = carried::take(host, level, home, middle(home), Some(stand_in));
    stand_in.remove_fake(host);
    let block = taken?;
    carried::hold(block);
    let holder = Holder::Entity(block.id());
    if let Err(error) = LIFTED.set(host.attachments(), holder, Some(home)) {
        log::warn!("a lifted block will not fall after a reload: {error:?}");
    }
    let lifted = Lifted {
        egg: Some(egg),
        home,
        flight: Flight::default(),
    };
    flying().insert(block, lifted);
    None
}

/// One out of a save: its egg does not know it any more.
pub fn entity_join_level(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.kind != carried::KIND {
        return;
    }
    let Some(block) = host.entity(event.entity) else {
        return;
    };
    let home = LIFTED.get(host.attachments(), Holder::Entity(block.id()));
    if let Ok(Some(home)) = home {
        carried::hold(block);
        let lifted = Lifted {
            egg: None,
            home,
            flight: Flight::falling(),
        };
        flying().insert(block, lifted);
    }
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let all: Vec<_> = flying().iter().map(|(&block, &one)| (block, one)).collect();
    for (block, mut one) in all {
        let Some(at) = block.level(&*host) else {
            // Gone, or saved with its chunk.
            flying().remove(&block);
            continue;
        };
        if at.dimension() != level.dimension() {
            continue;
        }
        if !one.flight.falls && !one.egg.is_some_and(|egg| floats(&*host, level, egg)) {
            one.flight = Flight::falling();
        }
        let moves = fly(host, level, block, &mut one);
        let mut flying = flying();
        if moves.is_some() {
            flying.insert(block, one);
        } else {
            flying.remove(&block);
        }
    }
}

fn floats(host: &dyn ServerHost, level: LevelRef, egg: [i32; 3]) -> bool {
    level.is_loaded(host, egg)
        && level
            .block(host, egg)
            .is_some_and(|block| block.id(host) == GOLDEN_EGG)
        && host
            .block_entity(level, egg)
            .and_then(|egg| egg.data(host))
            .is_some_and(|data| stage_of(&data) == Stage::Floating)
}

/// Its way of this tick. None once it is back in the world, or gone.
fn fly(
    host: &mut dyn ServerHost,
    level: LevelRef,
    block: EntityRef,
    one: &mut Lifted,
) -> Option<()> {
    let at = block.position(&*host)?;
    let (bottom, height) = level.height(&*host)?;
    if at[1] < f64::from(bottom) {
        // Under the world the original's is lost with all it holds. This one goes home.
        let block = carried::move_to(host, block, middle(one.home)).unwrap_or(block);
        flying().remove(&block);
        carried::put_down(host, block);
        return None;
    }
    let head = block.bounding_box(&*host)?[1][1];
    let way = one.flight.step(head, f64::from(bottom + height));
    let gone = if way == 0.0 {
        0.0
    } else {
        // While its chunk stands still, so does it.
        match block.displace(host, [0.0, way, 0.0], MoveCause::SelfMovement) {
            Some(gone) => gone[1],
            None => return Some(()),
        }
    };
    if one.flight.moved(way, gone) {
        carried::put_down(host, block);
        return None;
    }
    Some(())
}
