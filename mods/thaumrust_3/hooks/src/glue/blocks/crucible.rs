//! The crucible (`BlockCrucible`, `TileCrucible`): filling it by bucket and pipe, heating it, what it melts and
//! burns, and where its aspects go.
//!
//! The engine's tank takes what pipes bring. The tick follows it and turns a full one into water.
//!
//! For a recipe made in it: [`get`] what it holds, [`eject`] the result, then [`spill`] with the aspects the recipe
//! left.

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use super::alembic;
use super::held::{self, Queue};
use super::removed::{self, Removed, Saved};
use crate::glue::aura;
use crate::glue::client::{particle_block, particles};
use crate::glue::derived_aspects::{Bonus, on_server};
use crate::glue::entities::special_items::spawn_rising_magic_item;
use crate::glue::lying_item;
use crate::glue::net_effects::{SPARKLES, block_sparkle};
use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_hooks::{Game, machine};
use tc::aspects::aspect::Aspect;
use tc::aspects::list::AspectList;
use tc::crucible::{self as rules, *};
use tc::{bellows, bellows::Facing};

const WATER: &str = "minecraft:water";
/// The sparkle where something was made in it (`performCrucibleCrafting`).
const MADE_SPARKLE: i8 = -1;

static KEY: OnceLock<BlockKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let _ = KEY.set(block);
    r.block_part(block, CrucibleBlock);
    let entity = r.block_entity_type("crucible");
    let entity = entity.blocks(&["crucible"]).build();
    if let Err(error) = r.block_entity_part(&entity, CrucibleEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
    r.block_fluids(&block, tanks());
}

/// One tank that every side fills with any liquid and none drains.
fn tanks() -> ModFluidTanks {
    let mut own = ModFluidTanks::default();
    own.tanks = vec![CAPACITY_MB as i32];
    own.inputs = vec![0];
    own.faces = std::array::from_fn(|_| vec![0]);
    own
}

/// The crucible at `pos`; none if none stands there.
pub fn get(game: &mut Game, pos: [i32; 3]) -> Option<Crucible> {
    edit(game, pos, |crucible| crucible.clone())
}

/// Replaces how much of one aspect is inside, for a command; false if no crucible stands there.
pub fn set_aspect(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |crucible| crucible.set_aspect(aspect, amount)).is_some()
}

/// Adds an aspect, for a wand that pours an alembic back; false if no crucible stands there.
pub fn add(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |crucible| crucible.add(aspect, amount)).is_some()
}

/// Takes the whole amount, and what is left spills at the crucible's next tick; or takes nothing and answers false.
#[must_use = "nothing was taken if this is false"]
pub fn take(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |crucible| crucible.take(aspect, amount)).unwrap_or(false)
}

/// Empties the crucible, dry and cold. `left` goes into the alembics beside it and then becomes flux; none spills
/// what it holds. False if no crucible stands there.
pub fn spill(game: &mut Game, pos: [i32; 3], left: Option<AspectList>) -> bool {
    let Some(held) = edit(game, pos, Crucible::spill) else {
        return false;
    };
    pour_out(game, pos, left.unwrap_or(held));
    true
}

/// Throws out `count` of `made`, which can be more than a stack, with the sparkle for the players near `by`.
pub fn eject(game: &mut Game, by: EntityRef, pos: [i32; 3], made: &ItemStack, count: u32) {
    let max = game.host.max_stack_size(made.item()).unwrap_or(1);
    for (i, size) in stacks(count, max).enumerate() {
        let mut stack = made.clone();
        let (at, first) = (outlet(pos), i == 0);
        if stack.set_count(size).is_err()
            || spawn_rising_magic_item(game.host, game.level, at, &stack, first).is_none()
        {
            log::error!("{size} items made in the crucible at {pos:?} were lost");
        }
    }
    block_sparkle(game.host, by, pos, MADE_SPARKLE, SPARKLES);
}

/// Spills aspects at `pos` into the alembics on the four sides; the rest is flux.
fn pour_out(game: &mut Game, pos: [i32; 3], spilled: AspectList) {
    if spilled.is_empty() {
        return;
    }
    let sides = SPILL_SIDES.map(|side| beside(pos, side.step()));
    let (places, before): (Vec<_>, Vec<_>) = sides
        .into_iter()
        .filter_map(|at| Some((at, alembic::get(game, at)?)))
        .unzip();
    let mut after = before.clone();
    let flux = spill_into(&mut after, spilled);
    for ((at, old), new) in places.into_iter().zip(before).zip(after) {
        if let Some((aspect, amount)) = new.contents().filter(|_| new != old) {
            alembic::set(game, at, aspect, amount);
        }
    }
    if !flux.is_empty() {
        aura::spill_flux(game.host, centre(pos), &flux);
    }
}

/// Runs `f` on the crucible at `pos`. A change is saved and sent to the clients. Not for its own tick, when
/// its block entity is out of the world.
pub fn edit<R>(game: &mut Game, pos: [i32; 3], f: impl FnOnce(&mut Crucible) -> R) -> Option<R> {
    if game.native_block(pos) != BLOCK {
        return None;
    }
    let (out, changed) = game.native_with_mod_block_entity(pos, |entity| {
        let before = load(&entity.nbt);
        let mut crucible = before.clone();
        let out = f(&mut crucible);
        let changed = crucible != before;
        if changed {
            save(&mut entity.nbt, &before, &crucible);
        }
        (out, changed)
    })?;
    if changed {
        game.sync(pos);
    }
    Some(out)
}

fn load(nbt: &Compound) -> Crucible {
    machine::load(nbt).unwrap_or_default()
}

/// Saves it, and fills the tank of a full one with water, so that pipes bring no more. The tank of one that was full
/// `before` and spilled is empty.
fn save(nbt: &mut Compound, before: &Crucible, crucible: &Crucible) {
    machine::store(nbt, crucible);
    if crucible.is_full() || before.is_full() {
        let mut tank = FluidTank::new(CAPACITY_MB);
        if crucible.is_full() {
            tank.contents = Some(FluidStack::new(WATER, CAPACITY_MB));
        }
        machine::set_tanks(nbt, &[&tank]);
    }
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|at| f64::from(at) + 0.5)
}

/// `N` draws from 0 to 1.
fn draws<const N: usize>(game: &mut Game) -> [f32; N] {
    let drawn = game
        .level
        .with_random(game.host, |random| [(); N].map(|()| random.next_float()));
    drawn.unwrap_or([0.5; N])
}

/// A draw from 0 up to `bound`.
fn below(game: &mut Game, bound: i32) -> i32 {
    let level = game.level;
    let drawn = level.with_random(game.host, |random| random.next_int_bound(bound));
    drawn.and_then(Result::ok).unwrap_or(0)
}

fn beside([x, y, z]: [i32; 3], [dx, dy, dz]: [i32; 3]) -> [i32; 3] {
    [x + dx, y + dy, z + dz]
}

/// The bellows on the four sides, whichever way they look (`getBellows`).
fn bellows_around(game: &Game, pos: [i32; 3]) -> i32 {
    let sides = Facing::ALL.into_iter();
    let blocks = sides.filter(|side| game.native_block(beside(pos, side.step())) == bellows::BLOCK);
    blocks.count() as i32
}

// What touches it.

#[derive(PartialEq)]
struct Contact {
    entity: u32,
    spared: bool,
}

/// What touched a crucible in this tick: the hook that hears of it may not change the world.
static TOUCHED: Mutex<Queue<Contact>> = Mutex::new(Queue::new());
static CONTACTS: Mutex<Contacts> = Mutex::new(Contacts::new());

fn locked<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Melts and burns what touched the crucibles of this level, and spills the broken ones. Call it once per tick of
/// the level, before the aura's.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let here = held::take(host, level, &TOUCHED);
    let broken = GONE.ready(host, &SPILLS);
    if here.is_empty() && broken.is_empty() {
        return;
    }
    let mut game = Game::at(host, level);
    for (pos, contact) in here {
        meet(&mut game, pos, &contact);
    }
    for (pos, held) in broken {
        pour_out(&mut game, pos, held);
    }
}

/// `block_changed_by`.
pub fn changed(level: &dyn LevelHost, event: &BlockChangedByEvent<'_>) {
    GONE.changed(level, event, BLOCK, contents);
}

/// `level_load`.
pub fn level_opened(dimension: &str) {
    GONE.level_opened(dimension);
}

/// `server_stopped`: the statics outlive a world in single player.
pub fn stopped() {
    held::lock(&TOUCHED).clear();
    GONE.clear();
    *locked(&CONTACTS) = Contacts::new();
}

/// `BlockCrucible#onEntityCollidedWithBlock`.
fn meet(game: &mut Game, pos: [i32; 3], contact: &Contact) -> Option<()> {
    let boils = get(game, pos)?.is_boiling();
    let entity = game.host.entity(contact.entity)?;
    if boils && let Some(item) = game.host.item_entity(entity) {
        return melt(game, pos, entity, item);
    }
    let burns = locked(&CONTACTS).touch();
    if !burns || !boils || contact.spared {
        return None;
    }
    game.host.living(entity)?;
    entity.hurt(game.host, BURN_KIND, BURN_DAMAGE, None, None);
    let [pitch] = draws(game);
    let corner = pos.map(f64::from);
    game.play_sound(BURN_SOUND, corner, BURN_VOLUME, burn_pitch(pitch));
    if below(game, FLESH_ONE_IN) == 0 {
        add(game, pos, Aspect::Flesh, 1);
    }
    Some(())
}

/// The whole stack melts, or flies out again if it has no aspects (`TileCrucible#attemptSmelt`; there it is lost).
fn melt(game: &mut Game, pos: [i32; 3], entity: EntityRef, item: ItemEntityRef) -> Option<()> {
    let stack = item.stack(&*game.host)?;
    let at = entity.position(&*game.host)?;
    let each = on_server(&*game.host, &stack, Bonus::With);
    if each.iter().all(|(_, amount)| amount <= 0) {
        let way = throw(draws(game));
        entity.set_velocity(game.host, way);
        let [a, b] = draws(game);
        game.play_sound(POP_SOUND, at, VOLUME, pop_pitch(a, b));
        return Some(());
    }
    if !lying_item::remove(game.host, item) {
        // Never twice.
        log::error!("an item in the crucible at {pos:?} could not melt");
        return None;
    }
    edit(game, pos, |crucible| crucible.melt(&each, stack.count()))?;
    let [pitch] = draws(game);
    game.play_sound(MELT_SOUND, at, VOLUME, melt_pitch(pitch));
    game.play_sound(BOIL_SOUND, centre(pos), VOLUME, 1.0);
    Some(())
}

/// What each broken crucible held, until `tick` spills it.
static GONE: Removed<AspectList> = Removed::new();

fn contents(nbt: &Compound) -> Option<AspectList> {
    let held = load(nbt).spill();
    (!held.is_empty()).then_some(held)
}

/// The saved copy of [`GONE`], so that a stop before the next tick loses nothing.
static SPILLS: Saved<AspectList> = AttachmentType {
    namespace: "thaumrust_3",
    name: "crucible_spills",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |spills| {
            let bytes = serde_json::to_vec(spills).map_err(|_| AttachmentError::Decode)?;
            Ok([("spills".into(), Tag::ByteArray(bytes))].into())
        },
        decode: |saved| match saved.get(&"spills".into()) {
            Some(Tag::ByteArray(bytes)) => {
                serde_json::from_slice(bytes).map_err(|_| AttachmentError::Decode)
            }
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

// What a client shows.

struct Seen {
    dimension: String,
    watched: Watched,
}

static SEEN: Mutex<Seen> = Mutex::new(Seen {
    dimension: String::new(),
    watched: Watched::new(),
});

/// How often a melted stack makes the crucible boil up.
const BOILS: u32 = 10;

/// `client_tick_post`: froth on the crucibles in view, what runs over, and bubbles in the colours of their aspects
/// (`TileCrucible#handleColors`).
pub fn client_tick(host: &mut dyn ClientHost) {
    let shown = {
        let mut seen = locked(&SEEN);
        if host.local_player().is_none() {
            seen.watched.clear();
            return;
        }
        if host.is_paused() {
            return;
        }
        if seen.dimension != host.dimension() {
            seen.dimension = host.dimension().into();
            seen.watched.clear();
        }
        let level = host.level(host.dimension());
        let block = |pos| level.and_then(|level| level.block(&*host, pos));
        seen.watched
            .tick(|pos| block(pos).is_some() && block(pos) == KEY.get().copied())
    };
    for one in shown {
        show(host, &one);
    }
}

fn show(host: &mut dyn ClientHost, one: &Shown) {
    let height = one.crucible.fluid_height();
    let colours = one.crucible.colours();
    if one.melts && !colours.is_empty() {
        for _ in 0..BOILS {
            particle_block::crucible_boil(host, one.pos, height, &colours, 1);
        }
    }
    if !one.crucible.is_full() {
        return;
    }
    if one.crucible.is_boiling() {
        particle_block::crucible_froth(host, froth(one.pos, height, particles::draws()));
        if one.crucible.total() > LEAKS_ABOVE {
            for _ in 0..2 {
                for at in overflow(one.pos, particles::draws()) {
                    particle_block::crucible_froth_down(host, at);
                }
            }
        }
    }
    let kinds = i32::try_from(colours.len()).unwrap_or(0);
    if kinds > 0 && particles::below(BUBBLE_ONE_IN) == 0 {
        let colour = colours[particles::below(kinds) as usize];
        let places = [(); 2].map(|()| particles::below(BUBBLE_PLACES));
        let at = bubble(one.pos, height, places);
        particle_block::crucible_bubble(host, at, rules::rgb(colour));
    }
}

/// `block_animate_tick`: a boiling one with aspects in it pops now and then.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    if KEY.get() != Some(&event.state.block()) {
        return;
    }
    let bubbles = locked(&SEEN)
        .watched
        .get(event.pos)
        .is_some_and(|crucible| crucible.is_boiling() && !crucible.aspects().is_empty());
    if !bubbles {
        return;
    }
    if let Some((volume, pitch)) = lava_pop([(); 3].map(|()| event.random.next_float())) {
        let mut sound = SoundPlay::at(LAVA_POP, SoundSource::Blocks, centre(event.pos));
        sound.volume = volume;
        sound.pitch = pitch;
        host.play_local_sound(&sound, 0);
    }
}

struct CrucibleBlock;

#[mod_api::horizon_part]
impl BlockPart for CrucibleBlock {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if level.is_client_side() {
            return;
        }
        let BlockPos { x, y, z } = event.pos;
        let contact = Contact {
            entity: event.entity.cast_unsigned(),
            spared: is_spared(event.kind),
        };
        // A creature that moves in steps is told more than once a tick.
        held::lock(&TOUCHED).push_new(event.dimension, [x, y, z], contact);
    }

    /// A water bucket fills it and comes back empty. A full one leaves the bucket to the game.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.stack?.item().id(&*host) != WATER_BUCKET {
            return None;
        }
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let living = host.living(player.entity())?;
        let mut game = Game::at(host, level);
        let empty = ItemStack::new(game.key(BUCKET)?, 1)?;
        if !edit(&mut game, click.pos, Crucible::pour_bucket)? {
            return None;
        }
        let hand = match click.hand {
            Hand::Main => EquipmentSlot::MainHand,
            Hand::Off => EquipmentSlot::OffHand,
        };
        if let Err(error) = living.set_equipment(game.host, hand, Some(empty)) {
            log::error!("the bucket was not emptied: {error:?}");
        }
        let [a, b] = draws(&mut game);
        game.play_sound(FILL_SOUND, centre(click.pos), FILL_VOLUME, fill_pitch(a, b));
        Some(InteractionResult::Success)
    }
}

struct CrucibleEntity;

#[mod_api::horizon_part]
impl BlockPart for CrucibleEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for CrucibleEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let nbt = &mut event.entity.nbt;
        let before = load(nbt);
        let mut crucible = before.clone();
        let mut tank = machine::tank(nbt, 0, CAPACITY_MB).amount_mb();
        let spills = crucible.spills_next();
        if spills {
            if crucible.is_full() {
                tank = 0;
            }
            let spilled = crucible.spill();
            pour_out(&mut game, pos, spilled);
        }
        let mut told = crucible.tick(
            tank,
            || is_heat_source(&game.native_block(beside(pos, [0, -1, 0]))),
            || bellows_around(&game, pos),
        );
        if let Some(aspect) = crucible.leak(|bound| below(&mut game, bound)) {
            let point = [(aspect, 1)].into_iter().collect();
            aura::spill_flux(game.host, pos.map(f64::from), &point);
            told |= crucible.total() <= LEAKS_ABOVE;
        }
        if crucible == before {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        save(nbt, &before, &crucible);
        if told || spills {
            game.sync(pos);
        }
    }

    fn pre_remove_side_effects(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if let Some(held) = contents(&event.entity.nbt) {
            let BlockPos { x, y, z } = event.pos;
            removed::save(level, &SPILLS, [x, y, z], held);
        }
    }

    /// Draws nothing itself: it tells which crucibles are in view.
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let nbt = &event.entity.nbt;
        locked(&SEEN).watched.drawn(event.pos, || load(nbt));
    }

    /// The clients get all of it, for what draws the fluid.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_side_fills_the_tank_and_none_drains_it() {
        let own = tanks();
        assert_eq!(own.tanks, [1000]);
        assert_eq!(own.faces, [(); 6].map(|()| vec![0]));
        assert_eq!(own.inputs, [0]);
        assert!(own.outputs.is_empty());
        assert!(own.filters.is_empty());
    }

    #[test]
    fn the_save_keeps_it_and_the_tank_of_a_full_one_is_full_of_water() {
        let mut nbt = Compound::default();
        let mut lava = FluidTank::new(CAPACITY_MB);
        lava.contents = Some(FluidStack::new("minecraft:lava", 400));
        machine::set_tanks(&mut nbt, &[&lava]);

        let fresh = load(&nbt);
        let mut part = fresh.clone();
        part.tick(400, || false, || 0);
        part.set_aspect(Aspect::Fire, 12);
        save(&mut nbt, &fresh, &part);
        assert_eq!(load(&nbt), part);
        assert_eq!(machine::tank(&nbt, 0, CAPACITY_MB), lava);

        let mut full = part.clone();
        assert!(full.pour_bucket());
        save(&mut nbt, &part, &full);
        assert_eq!(load(&nbt), full);
        let tank = machine::tank(&nbt, 0, CAPACITY_MB);
        assert_eq!(tank.contents, Some(FluidStack::new(WATER, CAPACITY_MB)));

        let mut spilled = full.clone();
        assert_eq!(spilled.spill().amount(Aspect::Fire), 12);
        save(&mut nbt, &full, &spilled);
        assert_eq!(load(&nbt), Crucible::default());
        assert_eq!(machine::tank(&nbt, 0, CAPACITY_MB).amount_mb(), 0);
    }

    #[test]
    fn broken_crucibles_spill_once_also_after_a_reload() {
        let held = [(Aspect::Fire, 700), (Aspect::Water, 3)];
        let [west, east] = held.map(|one| [one].into_iter().collect::<AspectList>());
        removed::tests::saved_until_its_part_ticks(&SPILLS, west, east);
    }

    #[test]
    fn what_touched_it_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&TOUCHED, || Contact {
            entity: 7,
            spared: false,
        });
    }
}
