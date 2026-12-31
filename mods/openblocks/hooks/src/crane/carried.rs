//! A block out of the world as an entity, with all it holds (`EntityMountedBlock`): a magnet's
//! load, and what the golden egg lifts. With nobody to hold it, it goes back into the world in its
//! next tick, also after its chunk was away; where it cannot, it drops itself and its contents.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::crane::carried::*;
use ox::crane::whitelist::{Block, LEFT, LIFTED, lifts_block};

use super::{control, draw_carried};

const PATH: &str = "mounted_block";
pub const KIND: &str = "openblocks:mounted_block";
/// The original's 64 blocks.
pub const TRACKING_CHUNKS: i32 = 4;
/// Who puts it down, as the original's stand-in does: not where he may build nothing.
const STAND_IN: u128 = 0x6f70_656e_626c_4f63_8b73_6372_616e_6521;
/// So many ticks a dropped item waits for a hand.
const PICKUP_DELAY: u32 = 10;
/// The only block that hurts it: the original puts itself out in each tick, and the harm of fire
/// and lava never reaches it (`EntityBlock.onUpdate`, `dealFireDamage`).
const CACTUS: &str = "minecraft:cactus";
/// What it would drop into these is lost.
const BURNS: [&str; 3] = ["minecraft:lava", "minecraft:fire", "minecraft:soul_fire"];
/// The game's tags of what comes up again after it was pressed.
const PRESSED: [&str; 2] = ["minecraft:buttons", "minecraft:pressure_plates"];

const STATE: &str = "BlockState";
const DATA: &str = "TileEntity";

/// What it is and holds. This is never sent to a client.
#[derive(Clone, Debug, Default, PartialEq)]
struct Cargo {
    /// As a structure file has it. Empty when a command made it from nothing.
    state: Compound,
    data: Option<Compound>,
}

static CARGO: AttachmentType<Cargo> = AttachmentType {
    namespace: "openblocks",
    name: "mounted_block",
    default: Cargo::default,
    codec: Some(AttachmentCodec {
        encode: |cargo| {
            let mut saved = Compound::new();
            saved.insert(STATE.into(), Tag::Compound(cargo.state.clone()));
            if let Some(data) = &cargo.data {
                saved.insert(DATA.into(), Tag::Compound(data.clone()));
            }
            Ok(saved)
        },
        decode: |saved| {
            let part = |key: &str| match saved.get(&key.into()) {
                Some(Tag::Compound(part)) => Some(part.clone()),
                _ => None,
            };
            Ok(Cargo {
                state: part(STATE).unwrap_or_default(),
                data: part(DATA),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Those that someone holds. Never saved: after a reload nobody holds one.
static HELD: LazyLock<Mutex<HashSet<EntityRef>>> = LazyLock::new(Mutex::default);

fn held() -> MutexGuard<'static, HashSet<EntityRef>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Those an explosion reached. They drop what they hold in their next tick: in the same one the
/// explosion would take that as well.
static BLOWN: LazyLock<Mutex<HashSet<EntityRef>>> = LazyLock::new(Mutex::default);

fn blown() -> MutexGuard<'static, HashSet<EntityRef>> {
    BLOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// It stays an entity until `let_go`, or until it is gone.
pub fn hold(entity: EntityRef) {
    held().insert(entity);
}

/// It goes back into the world in its next tick.
pub fn let_go(entity: EntityRef) {
    held().remove(&entity);
}

pub fn server_stopped() {
    held().clear();
    blown().clear();
}

struct Mounted;

#[mod_api::horizon_part]
impl EntityPart for Mounted {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let declared = r
        .declare_general_entity(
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
        )
        .and_then(|()| r.set_general_entity_pickable(PATH, true));
    if let Err(error) = declared {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    r.entity_part(KIND, Mounted);
}

pub fn is_one(host: &dyn Host, entity: EntityRef) -> bool {
    entity.kind(host).is_some_and(|kind| kind.id(host) == KIND)
}

/// None when it is gone or its data cannot be read: then it stays as it is, and so does all in it.
fn cargo(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Cargo> {
    if !host.entity_is_valid(entity) || !is_one(&*host, entity) {
        return None;
    }
    match CARGO.get(host.attachments(), Holder::Entity(entity.id())) {
        Ok(cargo) => Some(cargo),
        Err(error) => {
            log::debug!("{KIND}: what it holds cannot be read: {error:?}");
            None
        }
    }
}

// ---- out of the world ------------------------------------------------------

/// Whether a magnet or a golden egg may take the block at `pos` (`MagnetWhitelists.testBlock`).
pub fn is_liftable(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    look_at(host, level, pos).unwrap_or(false)
}

fn look_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    let state = level.block_state(host, pos)?;
    let states = host.block_states();
    let key = state.block();
    let collision = match states.collision(state)? {
        StateCollision::Fixed(parts) | StateCollision::Contextual(parts) => parts,
        _ => Vec::new(),
    };
    Some(lifts_block(&Block {
        id: &key.id(host),
        is_air: states.is_air(state)?,
        hardness: states.destroy_speed(state)?,
        collision: &collision,
        is_lifted: is_in(host, key, &LIFTED),
        is_left: is_in(host, key, &LEFT),
        has_block_entity: states.has_block_entity(state) == Some(true)
            || host.block_entity(level, pos).is_some(),
    }))
}

fn is_in(host: &dyn ServerHost, block: BlockKey, tags: &[&str]) -> bool {
    let mut tags = tags.iter();
    tags.any(|tag| host.block_in_tag(block, tag) == Some(true))
}

/// Takes the block at `pos` out of the world, if it may be lifted: the entity it is now, with its
/// feet at `at`, which nobody holds yet. `player` is asked whether he may break it.
pub fn take(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    at: [f64; 3],
    player: Option<PlayerRef>,
) -> Option<EntityRef> {
    if !is_liftable(&*host, level, pos) {
        return None;
    }
    if let Some(player) = player
        && (player.may_interact(&*host, pos) != Some(true)
            || player.break_canceled(host, pos) != Some(false))
    {
        return None;
    }
    let state = level.block_state(&*host, pos)?;
    let data = match host.block_entity(level, pos) {
        Some(entity) => {
            // Loot nobody has seen yet is rolled where the chest stood.
            if let Err(error) = entity.unpack_loot_table(host) {
                log::debug!("the loot at {pos:?} is not rolled: {error:?}");
            }
            // One that cannot be read must not be lost: then the block stays.
            Some(entity.data(&*host)?)
        }
        None => None,
    };
    let cargo = Cargo {
        state: host.block_state_nbt(alone_state(&*host, state))?,
        data,
    };
    let water = state
        .property(&host.block_states(), "waterlogged")
        .is_ok_and(|wet| wet == Some("true"));
    let left = if water {
        "minecraft:water"
    } else {
        "minecraft:air"
    };
    let left = host.block_state_id(left)?;
    let entity = spawn(host, level, at, cargo.clone())?;
    let flags = update()
        | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS
        | BlockUpdateFlags::SUPPRESS_DROPS;
    let gone = level.set_block(host, pos, left, flags) == Ok(true);
    if !gone {
        log::warn!("the block at {pos:?} is not lifted: it stays");
        entity.discard(host);
        return None;
    }
    if entity.position(&*host).is_some() {
        return Some(entity);
    }
    // Another mod kept it out of the world.
    if !place(host, level, pos, &cargo) {
        spill(host, level, at, &cargo);
    }
    None
}

fn update() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

/// The state of a block that has no neighbours.
fn alone_state(host: &dyn ServerHost, state: BlockState) -> BlockState {
    let states = host.block_states();
    let is_pressed = is_in(host, state.block(), &PRESSED);
    let mut changes = Vec::new();
    let read = state.visit_properties(&states, |name, value| {
        let up = is_pressed.then(|| released(name, value)).flatten();
        if let Some(new) = alone(name, value).or(up) {
            changes.push((name.to_owned(), new));
        }
    });
    if read.is_err() {
        return state;
    }
    changes.iter().fold(state, |state, (name, value)| {
        state.with(&states, name, value).unwrap_or(state)
    })
}

/// One that holds `cargo`; None, with nothing done, where it cannot be.
fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    cargo: Cargo,
) -> Option<EntityRef> {
    let spawned = host.transaction(|host, _| {
        let spawn = EntitySpawn::new(SpawnBody::General);
        let entity = level.spawn_entity(host, KIND, at, &spawn).ok_or(())?;
        let holder = Holder::Entity(entity.id());
        if CARGO.set(host.attachments(), holder, cargo).is_ok() {
            Ok(entity)
        } else {
            entity.discard(host);
            Err(())
        }
    });
    if spawned.is_err() {
        log::warn!("{KIND} does not appear at {at:?}");
    }
    spawned.ok().filter(|&entity| host.entity_is_valid(entity))
}

// ---- on the way ------------------------------------------------------------

fn tick(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let at = entity.position(&*host)?;
    let cargo = cargo(host, entity)?;
    if at[1] < VOID || cargo.state.is_empty() {
        entity.discard(host);
        return None;
    }
    draw_carried::seen(entity, level, &cargo.state);
    let state = host.block_state_from_nbt(&cargo.state);
    let height = state.map_or(1.0, |state| height(&shape(&*host, state)));
    if entity
        .dimensions(&*host)
        .is_some_and(|[_, has]| (has - height).abs() > 0.001)
    {
        entity.set_dimensions(host, SIZE, height);
    }
    let hurts = touches(at, height).any(|cell| {
        let block = level.block(&*host, cell);
        block.is_some_and(|block| block.id(&*host) == CACTUS)
    });
    let is_blown = blown().remove(&entity);
    if hurts || is_blown {
        hit(host, entity);
        return None;
    }
    // Its own statement: the lock must be free again before the game is asked anything.
    let is_held = held().contains(&entity);
    // One whose block the game does not know any more waits for the mod to come back.
    if !is_held && state.is_some() {
        put_down(host, entity);
    }
    Some(())
}

/// What one runs into, or what one sees of a block nobody runs into (a button, a plate).
fn shape(host: &dyn ServerHost, state: BlockState) -> Vec<[f64; 6]> {
    let solid = match host.block_states().collision(state) {
        Some(StateCollision::Fixed(parts) | StateCollision::Contextual(parts)) => parts,
        _ => Vec::new(),
    };
    if solid.is_empty() {
        host.state_outline(state).unwrap_or_default()
    } else {
        solid
    }
}

/// Moves it to `at`, through everything. The game teleports no entity of a mod: from too far away
/// a new one there takes its place, and is given back.
pub fn move_to(host: &mut dyn ServerHost, entity: EntityRef, at: [f64; 3]) -> Option<EntityRef> {
    const REACH: f64 = 60.0;
    let from = entity.position(&*host)?;
    let way: [f64; 3] = std::array::from_fn(|i| at[i] - from[i]);
    if way.iter().all(|c| c.abs() < 1e-6) {
        return Some(entity);
    }
    if way.iter().all(|c| c.abs() < REACH) {
        entity.set_no_physics(host, true);
        entity.displace(host, way, MoveCause::SelfMovement);
        entity.set_no_physics(host, false);
        let there = entity.position(&*host)?;
        if there.iter().zip(at).all(|(a, b)| (a - b).abs() < 0.01) {
            return Some(entity);
        }
    }
    let level = entity.level(&*host)?;
    let cargo = cargo(host, entity)?;
    let new = spawn(host, level, at, cargo)?;
    if !entity.discard(host) {
        new.discard(host);
        return Some(entity);
    }
    let was_held = held().remove(&entity);
    if was_held {
        hold(new);
    }
    Some(new)
}

// ---- back into the world ---------------------------------------------------

/// Puts it down in the first free cell, or drops it and all it holds. Once: whoever takes the
/// entity out of the world has what is in it. In the midst of lava or fire, where the original
/// drops it to burn, it takes the place of those.
pub fn put_down(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let at = entity.position(&*host)?;
    let cargo = cargo(host, entity)?;
    if !entity.discard(host) {
        return None;
    }
    let_go(entity);
    let is_down = [is_air, burns].iter().any(|is_open| {
        let mut cells = cells(at).into_iter();
        cells.any(|cell| {
            is_open(&*host, level, cell)
                && may_build(host, level, cell)
                && place(host, level, cell, &cargo)
        })
    });
    if !is_down {
        spill(host, level, at, &cargo);
    }
    Some(())
}

/// Any harm makes it drop itself and all it holds (`EntityBlock.attackEntityFrom`; the original
/// loses what is in it).
pub fn hit(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let at = entity.position(&*host)?;
    let cargo = cargo(host, entity)?;
    if !entity.discard(host) {
        return None;
    }
    let_go(entity);
    spill(host, level, at, &cargo);
    Some(())
}

/// Whether a block can be put into `cell`: only air makes room.
pub fn is_air(host: &dyn ServerHost, level: LevelRef, cell: [i32; 3]) -> bool {
    level.is_loaded(host, cell)
        && level
            .block_state(host, cell)
            .is_some_and(|state| host.block_states().is_air(state) == Some(true))
}

fn burns(host: &dyn ServerHost, level: LevelRef, cell: [i32; 3]) -> bool {
    level.is_loaded(host, cell)
        && level
            .block(host, cell)
            .is_some_and(|block| BURNS.contains(&&*block.id(host)))
}

fn may_build(host: &mut dyn ServerHost, level: LevelRef, cell: [i32; 3]) -> bool {
    let Some(stand_in) = host.fake_player(level, STAND_IN, "[OpenBlocks]") else {
        return true;
    };
    let may = stand_in.may_interact(&*host, cell) != Some(false);
    stand_in.remove_fake(host);
    may
}

/// False with nothing done, or with the block there and all it held beside it.
fn place(host: &mut dyn ServerHost, level: LevelRef, cell: [i32; 3], cargo: &Cargo) -> bool {
    let Some(state) = host.block_state_from_nbt(&cargo.state) else {
        return false;
    };
    let state = fitted(host, level, cell, state);
    if host.block_states().is_air(state) != Some(false)
        || level.set_block(host, cell, state, update()) != Ok(true)
    {
        return false;
    }
    if let Some(data) = &cargo.data
        && !give_back(host, level, cell, data)
    {
        let middle = cell.map(|c| f64::from(c) + 0.5);
        spill_contents(host, level, middle, data);
    }
    true
}

/// `state` as its new neighbours make it. One that needs a ground and has none stays as it is, as
/// in the original: it falls off when one of its neighbours changes, and drops itself then.
fn fitted(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cell: [i32; 3],
    state: BlockState,
) -> BlockState {
    // Merely asked, a cactus begins to fall.
    if state.block().id(&*host) == CACTUS {
        return state;
    }
    let fitted = level.update_from_neighbour_shapes_typed(host, cell, state);
    let states = host.block_states();
    fitted
        .ok()
        .filter(|&fitted| states.is_air(fitted) == Some(false))
        .unwrap_or(state)
}

/// Gives the block just put down its data. False when it takes none.
fn give_back(host: &mut dyn ServerHost, level: LevelRef, cell: [i32; 3], data: &Compound) -> bool {
    let Some(entity) = host.block_entity(level, cell) else {
        log::warn!("the block put down at {cell:?} keeps no data any more");
        return false;
    };
    match entity.replace_data(host, data.clone()) {
        Ok(true) => true,
        // Nothing to change, or it takes no data at all.
        Ok(false) => entity.data(&*host).as_ref() == Some(data),
        Err(error) => {
            log::error!("the block put down at {cell:?} takes no data: {error:?}");
            false
        }
    }
}

fn spill(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], cargo: &Cargo) {
    for stack in stacks(&*host, cargo) {
        drop_stack(host, level, at, stack);
    }
    if let Some(data) = &cargo.data {
        spill_contents(host, level, at, data);
    }
}

/// The block itself. One without an item drops only what it holds.
fn stacks(host: &dyn ServerHost, cargo: &Cargo) -> Vec<ItemStack> {
    let Some(state) = host.block_state_from_nbt(&cargo.state) else {
        return Vec::new();
    };
    let states = host.block_states();
    let id = state.block().id(host);
    let pieces = pieces(&id, |name| state.property(&states, name).ok().flatten());
    let stack = |piece: Piece| {
        let item = match &piece.item {
            Some(id) => host.item_key(&Identifier::parse(id).ok()?)?,
            None => host.block_item(state.block())?,
        };
        let stack = ItemStack::new(item, piece.count)?;
        let Some(bites) = piece.bites else {
            return Some(stack);
        };
        // As the block's number on the original's item: it is put down with what was eaten.
        let mut saved = stack.to_saved_nbt(host)?;
        let mut eaten = Compound::new();
        eaten.insert("bites".into(), Tag::String(bites.as_str().into()));
        let mut components = Compound::new();
        components.insert("minecraft:block_state".into(), Tag::Compound(eaten));
        saved.insert("components".into(), Tag::Compound(components));
        ItemStack::from_saved_nbt(host, &saved)
    };
    pieces.into_iter().filter_map(stack).collect()
}

fn spill_contents(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], data: &Compound) {
    let mut stacks = Vec::new();
    if let Some(Tag::String(table)) = data.get(&"LootTable".into()) {
        let rolled = level.roll_loot(host, &table.to_string_lossy(), at, None, None);
        stacks.extend(rolled.ok().flatten().unwrap_or_default());
    }
    let items = match data.get(&"Items".into()) {
        Some(Tag::List(items)) => items.as_slice(),
        _ => &[],
    };
    for item in items.iter().chain(data.get(&"RecordItem".into())) {
        let Tag::Compound(item) = item else {
            continue;
        };
        match ItemStack::from_saved_nbt(&*host, item) {
            Some(stack) => stacks.push(stack),
            None => log::warn!("an item the game does not know is not dropped at {at:?}"),
        }
    }
    for stack in stacks {
        drop_stack(host, level, at, stack);
    }
}

fn drop_stack(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], stack: ItemStack) {
    let [x, y, z] = at;
    let dropped = level.spawn_item(host, x, y + DROP, z, stack, PICKUP_DELAY);
    if !matches!(dropped, Ok(Some(_))) {
        log::error!("a stack is not dropped at {at:?}: {dropped:?}");
    }
}

// ---- harm ------------------------------------------------------------------

/// A blow breaks it, but not one with the control: that is the magnet's.
pub fn attack_entity(host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) {
    if event.kind != KIND {
        return;
    }
    event.cancelled = true;
    let by_control = host
        .acting_player()
        .is_some_and(|player| control::holds(&*host, player));
    if !by_control && let Some(entity) = host.entity(event.entity as u32) {
        hit(host, entity);
    }
}

/// The game itself hurts no entity of a mod.
pub fn explosion_detonate(host: &mut dyn ServerHost, event: &ExplosionDetonateEvent<'_>) {
    let ones = event.entities.iter().copied();
    blown().extend(ones.filter(|&entity| is_one(&*host, entity)));
}

/// `/kill` only says that it killed an entity of a mod, by a sound of dying where that is: a
/// magnet killed with its block on it has the block's place, and makes it drop itself as well.
pub fn vanilla_game_event(host: &mut dyn ServerHost, event: &VanillaGameEventEvent<'_>) {
    if event.event != "minecraft:entity_die" || event.cause.is_some() {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let [low, high] = [-SIZE, SIZE].map(|by| event.pos.map(|c| c + by));
    for entity in level.entities_in(&*host, low, high).unwrap_or_default() {
        if is_one(&*host, entity) && entity.position(&*host) == Some(event.pos) {
            hit(host, entity);
        }
    }
}
