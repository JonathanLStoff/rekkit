//! The infernal furnace's heart in the game: it takes what falls into the lava, smelts it for vis, throws the
//! results out by the bars, burns creatures, and smokes. When a part goes, the whole turns back.

use std::sync::{Mutex, OnceLock};

use mod_api::*;
use rekkit_hooks::{Game, machine};
use tc::aspects::list::AspectList;
use tc::bellows::{self, Facing, PART};
use tc::hungry_chest::Held;
use tc::infernal_furnace::{
    BARS, BLOCK, BURNING, DAMAGE, FIZZ, FIZZ_VOLUME, Furnace, HEART, ITEM_SPREAD, ORB_SPREAD, POP,
    SLOTS, Step, VIS, around, bellows_around, blaze, fizz_pitch, flux, flux_odds, front,
    misses_part, mouth, orbs, place, points, pop_sound, restored, sink, smoke, throw, touch_box,
};

use super::held::{self, Queue};
use crate::glue::{aura, lying_item, net_effects, smelting_bonus};

/// What the client's display tick needs, for it is asked about every block near the player.
struct Smoking {
    furnace: BlockKey,
    air: BlockKey,
    smoke: ParticleKey,
}

static SMOKING: OnceLock<Smoking> = OnceLock::new();
static LAVA: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let entity = r.block_entity_type("infernal_furnace");
    let entity = entity.blocks(&["infernal_furnace"]).build();
    if let Err(error) = r.block_entity_part(&entity, Heart) {
        log::error!("{BLOCK}: {error:?}");
    }
    r.block_part(block, Built);
    r.block_container(&block, slots());
    // What it held is lost with it.
    r.block_container_keeps_contents(&block);

    let _ = LAVA.set(r.particle_key("minecraft:lava"));
    let _ = SMOKING.set(Smoking {
        furnace: block,
        air: r.block_key("minecraft:air"),
        smoke: r.particle_key("minecraft:large_smoke"),
    });
}

/// What happened to a furnace.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    /// The heart is gone.
    HeartGone,
    /// Another part is gone.
    PartGone,
    /// Something beside the heart changed.
    Beside,
}

/// The hooks that hear of a change cannot summon a blaze, so the level's tick acts.
static CHANGES: Mutex<Queue<Change>> = Mutex::new(Queue::new());

fn changed(dimension: LevelDimension, BlockPos { x, y, z }: BlockPos, change: Change) {
    held::lock(&CHANGES).push(dimension.key().id(), [x, y, z], change);
}

/// Any part of a furnace. The wand sets the parts without telling the neighbours, so nothing is heard while it
/// forms.
struct Built;

#[mod_api::horizon_part]
impl BlockPart for Built {
    /// `BlockArcaneFurnace#a:138-158`.
    fn affect_neighbors_after_removal(
        &self,
        level: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        let heart = level.state_property(event.state, PART) == Some(HEART);
        let change = if heart {
            Change::HeartGone
        } else {
            Change::PartGone
        };
        changed(event.dimension, event.pos, change);
    }

    /// `BlockArcaneFurnace#a:116-136`.
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        if level.state_property(event.state, PART) == Some(HEART) {
            changed(event.dimension, event.pos, Change::Beside);
        }
    }
}

/// The part of a furnace at `pos`.
fn part(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    if level.block(host, pos)?.id(host) != BLOCK {
        return None;
    }
    level.block_property(host, pos, PART)
}

fn turn(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], into: &str) {
    let Some(state) = host.block_state_id(into) else {
        log::error!("{into} has no state");
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if let Err(error) = level.set_block(host, pos, state, flags) {
        log::error!("the furnace's part at {pos:?} did not turn back: {error:?}");
    }
}

/// The heart is gone: a blaze rises and the parts turn back.
fn fall_apart(host: &mut dyn ServerHost, level: LevelRef, dimension: &str, heart: [i32; 3]) {
    let nbt = Compound::default();
    let risen = host.summon(dimension, "minecraft:blaze", blaze(heart), nbt);
    if risen.is_none() {
        log::error!("no blaze rose from the furnace at {heart:?}");
    }
    for at in around(heart) {
        if let Some(into) = part(host, level, at).as_deref().and_then(restored) {
            turn(host, level, at, into);
        }
    }
}

/// `level_tick_post` on a server: takes apart the furnaces that lost a part.
pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    // The parts turned back here are heard of too. It ends, for each round leaves fewer of them.
    loop {
        let changes = held::take(host, level, &CHANGES);
        if changes.is_empty() {
            return;
        }
        for (pos, change) in changes {
            let hearts: Vec<[i32; 3]> = match change {
                Change::HeartGone => {
                    fall_apart(host, level, dimension, pos);
                    continue;
                }
                Change::PartGone => around(pos).collect(),
                Change::Beside => vec![pos],
            };
            for heart in hearts {
                if part(host, level, heart).as_deref() != Some(HEART) {
                    continue;
                }
                // A place that is not loaded is not a lost part.
                let whole = |at| !level.is_loaded(&*host, at) || part(&*host, level, at).is_some();
                if misses_part(whole, heart) {
                    // The rest follows from the heart's going.
                    turn(host, level, heart, "minecraft:air");
                }
            }
        }
    }
}

/// `server_stopped`: nothing is left for the next world.
pub fn stopped() {
    held::lock(&CHANGES).clear();
}

/// Slots that no pipe, hopper or player reaches.
fn slots() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: Default::default(),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: None,
    }
}

/// `block_animate_tick`: the lava smokes where the block above it is air.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(smoking) = SMOKING.get() else {
        return;
    };
    if event.state.block() != smoking.furnace {
        return;
    }
    let pos = event.pos;
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let [x, y, z] = pos;
    if level.block_property(&*host, pos, PART).as_deref() != Some(HEART)
        || level.block(&*host, [x, y + 1, z]) != Some(smoking.air)
    {
        return;
    }
    for _ in 0..3 {
        let draws = std::array::from_fn(|_| event.random.next_float());
        let puff = ParticleOptions::simple(smoking.smoke);
        host.add_particle(&puff, smoke(pos, draws), [0.0; 3]);
    }
}

/// Two random numbers in 0..1 from the level.
fn draws(game: &mut Game) -> [f32; 2] {
    let level = game.level;
    level
        .with_random(game.host, |random| [(); 2].map(|()| random.next_float()))
        .unwrap_or([0.5; 2])
}

fn smelted(game: &Game, stack: &ItemStack) -> Option<RecipeMatch> {
    let kind = Identifier::parse("minecraft:smelting").ok()?;
    let input = RecipeInput::Single(stack.clone());
    game.level.recipe_for(&*game.host, &kind, &input).ok()?
}

/// The first slot with something to smelt, and what that makes.
fn next(game: &Game, items: &[Option<ItemStack>]) -> Option<(usize, RecipeMatch)> {
    let mut slots = items.iter().enumerate();
    slots.find_map(|(slot, stack)| Some((slot, smelted(game, stack.as_ref()?)?)))
}

fn count_bellows(game: &Game, pos: [i32; 3]) -> u32 {
    bellows_around(|at| game.native_block(at) == bellows::BLOCK, pos)
}

/// An item burns up: a fizz and a spark.
fn burn_up(game: &mut Game, pos: [i32; 3]) {
    let [a, b] = draws(game);
    let centre = pos.map(|at| f64::from(at) + 0.5);
    game.play_sound(FIZZ, centre, FIZZ_VOLUME, fizz_pitch(a, b));
    let [a, b] = draws(game).map(f64::from);
    let [x, y, z] = pos.map(f64::from);
    if let Some(lava) = LAVA.get() {
        let lava = ParticleOptions::simple(*lava);
        let at = [x + a, y + 1.0, z + b];
        let level = game.level;
        level.send_particles(game.host, &lava, None, at, [0.0; 3], 0.0, 1);
    }
}

/// Takes in an item that lies on the floor of the lava; true if the slots changed.
fn swallow(
    game: &mut Game,
    items: &mut [Option<ItemStack>],
    item: ItemEntityRef,
    lying: ItemStack,
    pos: [i32; 3],
) -> bool {
    let kind = ItemResource::of(&lying);
    let held: Vec<Option<Held>> = items
        .iter()
        .map(|slot| {
            slot.as_ref().map(|stack| Held {
                alike: kind.matches(stack),
                count: stack.count(),
            })
        })
        .collect();
    let max = game.host.max_stack_size(lying.item()).unwrap_or(1);
    let Some(slot) = place(&held, lying.count(), max) else {
        return false;
    };
    let smelts = smelted(game, &lying).is_some();
    // Out of the world first: a refusal must not double the items.
    if !lying_item::remove(game.host, item) {
        return false;
    }
    if !smelts {
        burn_up(game, pos);
        return false;
    }
    let there = held[slot].as_ref().map_or(0, |held| held.count);
    items[slot] = kind.to_stack(there + lying.count());
    true
}

/// What the lava does to what is in it; true if the slots changed.
fn touch(game: &mut Game, items: &mut [Option<ItemStack>], pos: [i32; 3]) -> bool {
    let [low, high] = touch_box(pos);
    let touching = game.level.entities_in(&*game.host, low, high);
    let mut changed = false;
    for entity in touching.unwrap_or_default() {
        if entity.is_alive(&*game.host) == Some(false) {
            continue;
        }
        if let Some(item) = game.host.item_entity(entity) {
            if entity.on_ground(&*game.host) == Some(true)
                && let Some(lying) = item.stack(&*game.host)
            {
                changed |= swallow(game, items, item, lying, pos);
            }
            // Also one left lying: it is gone from the world if it was taken.
            let at = entity.position(&*game.host);
            if let (Some(at), Some(velocity)) = (at, entity.velocity(&*game.host)) {
                entity.set_velocity(game.host, sink(at, velocity, pos));
            }
        } else if game.host.living(entity).is_some()
            && entity.fire_immune(&*game.host) == Some(false)
        {
            entity.hurt(game.host, "minecraft:lava", DAMAGE, None, None);
            let burning = entity.fire_ticks(&*game.host).unwrap_or(0);
            if burning < BURNING {
                entity.set_remaining_fire_ticks(game.host, BURNING);
            }
        }
    }
    changed
}

fn throw_item(game: &mut Game, pos: [i32; 3], side: Facing, stack: ItemStack) {
    let [x, y, z] = mouth(pos, side);
    let [a, b] = draws(game);
    let level = game.level;
    match level.spawn_item(game.host, x, y, z, stack, 0) {
        Ok(Some(item)) => {
            item.set_velocity(game.host, throw(side, ITEM_SPREAD, a, b));
        }
        Ok(None) => {}
        Err(error) => log::error!("an infernal furnace lost its result: {error:?}"),
    }
}

/// The compound of an experience orb thrown at this speed.
fn orb(value: u32, motion: [f64; 3]) -> Compound {
    let value = i16::try_from(value).unwrap_or(i16::MAX);
    let motion = motion.map(|c| Tag::Double(c.to_bits()));
    [
        ("Value".into(), Tag::Short(value)),
        ("Motion".into(), Tag::List(motion.into())),
    ]
    .into()
}

/// Throws out what one item made, with its bonus, its flux and its xp.
fn eject(game: &mut Game, pos: [i32; 3], input: &ItemStack, made: RecipeMatch) {
    let bellows = count_bellows(game, pos);
    let is_bars = |at| {
        game.native_block(at) == BLOCK
            && game.native_block_property(at, PART).as_deref() == Some(BARS)
    };
    let side = front(is_bars, pos);
    let level = game.level;

    let count = made.output.count();
    let bonus = smelting_bonus::roll(game.host, level, input, &made.output, bellows);
    throw_item(game, pos, side, made.output);
    if let Some(bonus) = bonus {
        throw_item(game, pos, side, bonus);
    }

    let spilled = level.with_random(game.host, |random| {
        (random.next_int_bound(flux_odds(bellows)) == Ok(0)).then(|| random.next_boolean())
    });
    if let Some(Some(heads)) = spilled {
        let mut list = AspectList::default();
        list.add(flux(heads), 1);
        aura::spill_flux(game.host, pos.map(f64::from), &list);
    }

    let [draw, _] = draws(game);
    let dimension = game.host.dimension().to_string();
    for value in orbs(points(count, made.experience, draw)) {
        let [a, b] = draws(game);
        let nbt = orb(value, throw(side, ORB_SPREAD, a, b));
        let at = mouth(pos, side);
        let host = &mut *game.host;
        if host
            .summon(&dimension, "minecraft:experience_orb", at, nbt)
            .is_none()
        {
            log::error!("an infernal furnace lost {value} xp");
        }
    }

    net_effects::furnace_sparks(game.host, level, pos, side);
    let [a, b] = draws(game);
    let (volume, pitch) = pop_sound(a, b);
    let centre = pos.map(|at| f64::from(at) + 0.5);
    game.play_sound(POP, centre, volume, pitch);
}

struct Heart;

#[mod_api::horizon_part]
impl BlockPart for Heart {}

#[mod_api::horizon_part]
impl BlockEntityPart for Heart {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // An idle one writes nothing back.
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        // The other pieces of the furnace are the same block, and only the heart does anything.
        if game.native_block_property(pos, PART).as_deref() != Some(HEART) {
            return;
        }

        let mut items = event.entity.items.clone();
        items.resize(SLOTS, None);
        let mut changed = touch(&mut game, &mut items, pos);

        let before: Furnace = machine::load(&event.entity.nbt).unwrap_or_default();
        let mut furnace = before.clone();
        match furnace.tick() {
            Step::Cooking => {}
            Step::Idle => {
                if next(&game, &items).is_some() {
                    furnace.start(count_bellows(&game, pos));
                }
            }
            Step::Done => {
                if let Some((slot, made)) = next(&game, &items)
                    && aura::draw_vis(game.host, pos.map(f64::from), VIS, true)
                    && let Some(input) = items[slot].take()
                {
                    let left = input.count().saturating_sub(1);
                    items[slot] = ItemResource::of(&input).to_stack(left);
                    changed = true;
                    eject(&mut game, pos, &input, made);
                }
            }
        }

        if changed {
            event.entity.items = items;
        }
        if furnace != before {
            machine::store(&mut event.entity.nbt, &furnace);
        }
        if changed || furnace != before {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&CHANGES, || Change::HeartGone);
    }

    #[test]
    fn no_side_reaches_the_slots() {
        let own = slots();
        assert_eq!(own.slots, 32);
        assert!(own.faces.iter().all(Vec::is_empty));
        assert!(own.inputs.is_empty() && own.outputs.is_empty());
        assert!(own.menu.is_none());
    }

    #[test]
    fn an_orb_has_its_points_and_speed() {
        let nbt = orb(3, [0.13, 0.0, -0.01]);
        assert_eq!(nbt.get(&"Value".into()), Some(&Tag::Short(3)));
        let speed = [0.13_f64, 0.0, -0.01].map(|c| Tag::Double(c.to_bits()));
        let speed = Tag::List(speed.into());
        assert_eq!(nbt.get(&"Motion".into()), Some(&speed));
    }
}
