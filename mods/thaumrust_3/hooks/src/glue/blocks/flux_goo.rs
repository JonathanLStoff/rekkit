//! Flux goo in the world: it slows what is in it, softens falls and falls itself, a layer at a time.
//!
//! The block's own tick can make no entity, so it queues, and the end of the level's tick acts.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use super::held::{self, Queue};
use crate::glue::entities::falling_goo::{self, FALLING_GOO};
use mod_api::*;
use tc::flux_goo::{
    BLOCK, Contact, LAYERS, Relief, TICK_RATE, chunks_around, layers, slowed, whole_fall,
};

/// A fall that goo has softened.
struct Fall {
    relief: Relief,
    /// The goo it was in last.
    cell: [i32; 3],
    /// Counts the ticks of the part of the level that has the entity.
    ticks: i64,
}

/// The falls that goo has softened, by dimension and entity, until they end.
#[derive(Default)]
struct Falls(HashMap<(String, i32), Fall>);

impl Falls {
    fn enter(&mut self, key: (String, i32), distance: f64, cell: [i32; 3], layers: u8) {
        let fall = self.0.entry(key).or_insert_with(|| Fall {
            relief: Relief::default(),
            cell,
            ticks: 0,
        });
        fall.cell = cell;
        fall.relief.enter(distance, cell, layers, fall.ticks);
    }

    /// The falls in a level, with the last goo of each.
    fn of(&self, dimension: &str) -> Vec<(i32, [i32; 3])> {
        let falls = self.0.iter().filter(|((of, _), _)| of == dimension);
        falls.map(|((_, id), fall)| (*id, fall.cell)).collect()
    }

    /// A part of the level ticked. `falling` says whether the entity still falls, `None` where this part does not
    /// have it: then it is gone if this part holds the goo it was in, and else it is another part's.
    fn ticked(&mut self, key: &(String, i32), falling: Option<bool>, held: bool) {
        match falling {
            Some(true) => {
                if let Some(fall) = self.0.get_mut(key) {
                    fall.ticks += 1;
                }
            }
            None if !held => {}
            _ => {
                self.0.remove(key);
            }
        }
    }

    /// What counts of an entity's fall, if goo softened it.
    fn left(&self, entity: u32, distance: f64) -> Option<f64> {
        let mut falls = self.0.iter();
        let (_, fall) = falls.find(|((_, id), _)| id.cast_unsigned() == entity)?;
        Some(fall.relief.left(distance))
    }
}

/// Goo to look at in this tick.
static DUE: Mutex<Queue<()>> = Mutex::new(Queue::new());

static FALLS: LazyLock<Mutex<Falls>> = LazyLock::new(Mutex::default);

thread_local! {
    /// The entity that is being moved on this thread, the client's or a level's.
    static CONTACT: RefCell<Contact> = RefCell::default();
}

/// Never held while the world changes: that calls the hooks here.
fn falls() -> MutexGuard<'static, Falls> {
    FALLS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, FluxGoo);
    r.block_part(block, super::step_sound::GORE);
}

pub fn stopped() {
    held::lock(&DUE).clear();
    *falls() = Falls::default();
}

/// The end of a level's tick.
pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    let softened = falls().of(dimension);
    for (id, cell) in softened {
        let falling = is_falling(host, level, id, cell);
        let held = level.is_loaded(host, cell);
        falls().ticked(&(dimension.to_string(), id), falling, held);
    }
    for (pos, ()) in held::take(host, level, &DUE) {
        try_to_fall(host, level, pos);
    }
}

/// Whether an entity is neither on the ground nor in water; `None` where this part of the level does not have it.
fn is_falling(host: &dyn ServerHost, level: LevelRef, id: i32, goo: [i32; 3]) -> Option<bool> {
    let entity = host.entity(id.cast_unsigned())?;
    let [x, _, z] = entity.position(host)?.map(|c| c.floor() as i32);
    // The goo's height: the entity's own may be outside the level.
    if !level.is_loaded(host, [x, goo[1], z]) {
        return None;
    }
    Some(!entity.on_ground(host)? && entity.is_in_water(host) != Some(true))
}

/// `BlockFluxGoo#tryToFall`.
fn try_to_fall(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let [x, y, z] = pos;
    // It may have changed since it was queued.
    if !is_goo(host, level, pos) || !falling_goo::can_fall_into(host, level, [x, y - 1, z]) {
        return;
    }
    if chunks_around(pos).all(|at| level.is_loaded(host, at)) {
        falling_goo::drop_goo(host, level, pos);
        return;
    }
    let (Some(goo), Some(shape)) = (level.block_state(host, pos), level.dimension_shape(host))
    else {
        return;
    };
    let open = |y| falling_goo::can_fall_into(host, level, [x, y, z]);
    let end = whole_fall(y, shape.min_y, open);
    level.remove_block(host, pos, false);
    if let Some(y) = end {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if let Err(error) = level.set_block(host, [x, y, z], goo, flags) {
            log::error!("flux goo at {pos:?} is lost on its way down: {error:?}");
        }
    }
}

fn is_goo(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let block = level.block(host, pos);
    block.is_some_and(|block| block.id(host) == BLOCK)
}

/// `living_fall`: what the goo took of the fall does not count. It is forgotten by the level's tick, once the
/// entity stands, as this may be asked on both sides.
pub fn fall(event: &mut LivingFallEvent<'_>) {
    if let Some(left) = falls().left(event.entity, event.distance) {
        event.distance = left;
    }
}

fn cell(BlockPos { x, y, z }: BlockPos) -> [i32; 3] {
    [x, y, z]
}

struct FluxGoo;

#[mod_api::horizon_part]
impl BlockPart for FluxGoo {
    /// `onEntityCollidedWithBlock`. A player is moved by its own client; the falling goo slows itself.
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let layers = layers(level.state_property(event.state, LAYERS));
        if layers == 1 || event.kind == FALLING_GOO {
            return;
        }
        let Some(swept) = level.swept_entity() else {
            return;
        };
        let cell = cell(event.pos);
        let client = level.is_client_side();
        if !client && swept.living && swept.fall_distance > 0.0 {
            let key = (event.dimension.to_string(), event.entity);
            falls().enter(key, swept.fall_distance, cell, layers);
        }
        if client || event.kind != "minecraft:player" {
            let motion = [swept.position, swept.velocity];
            let factor = CONTACT.with_borrow_mut(|c| c.enter(event.entity, motion, cell, layers));
            let velocity = slowed(swept.velocity, factor, swept.living);
            // The kind of effect only gives the order among this step's writes.
            event.run_after(InsideEffect::Extinguish, EntityWrite::SetMovement(velocity));
        }
    }

    /// Also hears a change of the layers.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        level.schedule_block_tick(cell(event.pos), event.state.block(), TICK_RATE);
        Flow::Continue
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        level.schedule_block_tick(cell(event.pos), event.state.block(), TICK_RATE);
    }

    fn tick_block(&self, _: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        queue(event.dimension.key().id(), cell(event.pos));
        Flow::Continue
    }

    fn random_tick(&self, _: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        queue(event.dimension.key().id(), cell(event.pos));
        Flow::Continue
    }
}

fn queue(dimension: &str, pos: [i32; 3]) {
    let mut due = held::lock(&DUE);
    if !due.contains(dimension, pos) {
        due.push(dimension, pos, ());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: &str = "test:split";
    const GOO: [i32; 3] = [20, 64, 0];

    fn softened() -> (Falls, (String, i32)) {
        let mut falls = Falls::default();
        let key = (LEVEL.to_string(), 7);
        falls.enter(key.clone(), 10.0, GOO, 8);
        (falls, key)
    }

    #[test]
    fn goo_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&DUE, || ());
    }

    #[test]
    fn a_fall_stays_softened_while_other_parts_tick() {
        let (mut falls, key) = softened();
        let left = falls.left(7, 10.0);
        assert!(left.is_some_and(|left| left < 10.0));
        // Another part has neither the entity nor the goo.
        falls.ticked(&key, None, false);
        assert_eq!(falls.of(LEVEL), [(7, GOO)]);
        assert_eq!(falls.left(7, 10.0), left);
        // Nor is its tick one of the entity's: the same goo does not count again.
        falls.enter(key.clone(), 10.0, GOO, 8);
        assert_eq!(falls.left(7, 10.0), left);
        // The entity's own part: a new tick, then the landing.
        falls.ticked(&key, Some(true), true);
        falls.enter(key.clone(), 10.0, GOO, 8);
        assert!(falls.left(7, 10.0) < left);
        falls.ticked(&key, Some(false), true);
        assert_eq!(falls.left(7, 10.0), None);
    }

    #[test]
    fn a_fall_ends_when_the_part_with_its_goo_has_no_such_entity() {
        let (mut falls, key) = softened();
        falls.ticked(&key, None, true);
        assert!(falls.of(LEVEL).is_empty());
    }
}
