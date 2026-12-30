//! Warded blocks in the world: their saved owner and guests, keys, breaking, coming back, and the casting wand.
//!
//! The door, plate, stone and glass modules add their own parts for the rest. They ask [`ward`], [`person`] and
//! [`enforced`]. All warded blocks have the one block entity made here; a door's halves both carry the record, and
//! the lower one's counts.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::glue::blocks::held::Queue;
use crate::glue::tooltip::PURPLE;
use crate::glue::{config, net};
use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use tc::items::wand_vis::CastingWand;
use tc::warding::{
    ACCESS_PITCH, Access, BLOCKS, Guest, HAS_ACCESS, KeyUse, Kind, LINK_PITCH, Link, NOT_LINKED,
    PLATE, Person, SOUND, Ward, comes_back, dig, location, share,
};

const IRON_KEY: &str = "thaumrust_3:iron_arcane_key";
const GOLD_KEY: &str = "thaumrust_3:gold_arcane_key";

/// Our entries in the block entity's data. A plate also keeps its `setting` there.
const OWNER: &str = "owner";
const OWNER_ID: &str = "owner_id";
const ACCESS: &str = "access";
const NAME: &str = "name";
const ID: &str = "id";
/// Set just before a removal after which the block stays away (`safeToRemove`).
const RELEASED: &str = "released";

/// Blocks that need no special tool, dug faster by a pickaxe and by an axe, with their hardness: how fast a player
/// digs them says how fast ours go, whose own hardness forbids digging.
const LIKE_ROCK: (&str, f32) = ("minecraft:packed_ice", 0.5);
const LIKE_WOOD: (&str, f32) = ("minecraft:oak_planks", 2.0);
/// Rock that is dug slowly without a pickaxe, any of which will do: the glass.
const NEEDS_PICKAXE: (&str, f32) = ("minecraft:stone", 1.5);

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("warded").blocks(&BLOCKS).build();
    if let Err(error) = r.block_entity_part(&entity, WardedEntity) {
        log::error!("warded blocks: {error:?}");
    }
    for name in BLOCKS {
        let block = r.block_key(&format!("thaumrust_3:{name}"));
        r.block_part(block, Warded);
    }
    for (key, access) in [(IRON_KEY, Access::Use), (GOLD_KEY, Access::Share)] {
        let item = r.item_key(key);
        r.item_part(item, Key(access));
    }
    for wand in CastingWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, TakeBack);
    }
}

/// [`enforced`] as of the last tick, for the hook on drops, which cannot reach the config.
static ENFORCED: AtomicBool = AtomicBool::new(true);

/// Whether warded blocks resist everyone but their owner, on a server.
pub fn enforced(host: &dyn ServerHost) -> bool {
    config::current(host.config_files()).allow_warded_stone
}

/// The player as wards know them.
pub fn person(host: &dyn Host, player: PlayerRef) -> Person {
    Person {
        name: player.entity().name(host).unwrap_or_default(),
        id: Some(player.uuid()),
    }
}

/// Where the record of the warded block at `pos` is: a door's is in its lower half. None if there is no such block.
fn place(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<(Kind, [i32; 3])> {
    let kind = Kind::of(&level.block(host, pos)?.id(host))?;
    let upper =
        kind == Kind::Door && level.block_property(host, pos, "half").as_deref() == Some("upper");
    let [x, y, z] = pos;
    Some((kind, if upper { [x, y - 1, z] } else { pos }))
}

/// The other half of the door at `pos`, if it stands.
fn other_half(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    let (Kind::Door, lower) = place(host, level, pos)? else {
        return None;
    };
    let [x, y, z] = lower;
    let other = if lower == pos { [x, y + 1, z] } else { lower };
    let same = level.block(host, other)? == level.block(host, pos)?;
    same.then_some(other)
}

/// Who may do what with the warded block at `pos`, by either half of a door.
pub fn ward(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Ward> {
    let (_, pos) = place(host, level, pos)?;
    let data = host.block_entity(level, pos)?.data(host)?;
    Some(load(&data))
}

/// Writes the record of the block at `pos`, on both halves of a door.
fn set_ward(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], ward: &Ward) {
    let other = other_half(host, level, pos);
    for pos in [Some(pos), other].into_iter().flatten() {
        edit(host, level, pos, |data| store(data, ward));
    }
}

fn edit(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    change: impl FnOnce(&mut Compound),
) {
    let mut game = Game::at(host, level);
    let changed = game.native_with_mod_block_entity(pos, |entity| {
        change(&mut entity.nbt);
        entity.nbt.clone()
    });
    let Some(data) = changed else {
        log::warn!("the warded block at {pos:?} has no data to change");
        return;
    };
    record(host, level, pos, data);
}

fn record(host: &dyn Host, level: LevelRef, pos: [i32; 3], data: Compound) {
    if let Some(dimension) = level.dimension().id(host) {
        wards().record(&dimension, pos, data);
    }
}

fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into()) {
        Some(Tag::String(text)) => text.to_string().ok(),
        _ => None,
    }
}

fn uuid(data: &Compound, key: &str) -> Option<u128> {
    u128::from_str_radix(&text(data, key)?, 16).ok()
}

fn uuid_tag(id: u128) -> Tag {
    Tag::String(format!("{id:032x}").as_str().into())
}

fn load(data: &Compound) -> Ward {
    let owner = text(data, OWNER).filter(|name| !name.is_empty());
    let owner_id = uuid(data, OWNER_ID);
    let owner = (owner.is_some() || owner_id.is_some()).then(|| Person {
        name: owner.unwrap_or_default(),
        id: owner_id,
    });
    let entries = match data.get(&ACCESS.into()) {
        Some(Tag::List(entries)) => entries.as_slice(),
        _ => &[],
    };
    let guests = entries.iter().filter_map(|entry| match entry {
        Tag::Compound(entry) => Guest::from_entry(&text(entry, NAME)?, uuid(entry, ID)),
        _ => None,
    });
    Ward {
        owner,
        guests: guests.collect(),
    }
}

/// Leaves what else is in the data, such as a plate's setting.
fn store(data: &mut Compound, ward: &Ward) {
    for key in [OWNER, OWNER_ID, ACCESS] {
        data.remove(&key.into());
    }
    if let Some(owner) = &ward.owner {
        data.insert(OWNER.into(), Tag::String(owner.name.as_str().into()));
        if let Some(id) = owner.id {
            data.insert(OWNER_ID.into(), uuid_tag(id));
        }
    }
    let guests = ward.guests.iter().map(|guest| {
        let mut entry = Compound::default();
        entry.insert(NAME.into(), Tag::String(guest.entry().as_str().into()));
        if let Some(id) = guest.person.id {
            entry.insert(ID.into(), uuid_tag(id));
        }
        Tag::Compound(entry)
    });
    data.insert(ACCESS.into(), Tag::List(guests.collect()));
}

/// Lets the block at `pos`, with the other half of a door, go for good.
fn release(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let other = other_half(host, level, pos);
    for pos in [Some(pos), other].into_iter().flatten() {
        edit(host, level, pos, |data| {
            data.insert(RELEASED.into(), Tag::Byte(1));
        });
    }
}

/// A warded block to be put back.
#[derive(Debug, PartialEq)]
struct Gone<S> {
    state: S,
    data: Compound,
}

/// What is known of the warded blocks beside the world.
struct Wards<S> {
    /// The data of those that are loaded, by dimension. The engine may drop a block entity before it tells of the
    /// change, and then gives no data with it.
    records: BTreeMap<(String, [i32; 3]), Compound>,
    /// What went since the level's last tick. The hook that hears of it runs inside the change, so the tick puts it
    /// back, as the original does.
    gone: Queue<Gone<S>>,
}

impl<S> Wards<S> {
    const fn new() -> Self {
        Self {
            records: BTreeMap::new(),
            gone: Queue::new(),
        }
    }

    fn record(&mut self, dimension: &str, pos: [i32; 3], data: Compound) {
        self.records.insert((dimension.to_string(), pos), data);
    }

    fn forget(&mut self, dimension: &str, pos: [i32; 3]) -> Option<Compound> {
        self.records.remove(&(dimension.to_string(), pos))
    }

    /// A warded block was taken away, with the data the engine still had of it.
    fn removed(&mut self, dimension: &str, pos: [i32; 3], state: S, data: Option<Compound>) {
        let record = self.forget(dimension, pos);
        let data = data.or(record).unwrap_or_default();
        let released = data.contains_key(&RELEASED.into());
        // The first that went is the one to come back, not what was put in its place and went as well.
        if comes_back(true, released) && !self.gone.contains(dimension, pos) {
            self.gone.push(dimension, pos, Gone { state, data });
        }
    }
}

static WARDS: Mutex<Wards<BlockState>> = Mutex::new(Wards::new());

/// Never held while the world changes: that calls the hooks that write here.
fn wards() -> MutexGuard<'static, Wards<BlockState>> {
    WARDS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `block_changed_by`: whatever took a warded block away. This hook alone also hears of `/fill` and `/setblock`.
pub fn changed(level: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) {
    let ours = level.state_block(event.old).and_then(Kind::of).is_some();
    if !ours || event.old.block() == event.new.block() {
        return;
    }
    let BlockPos { x, y, z } = event.pos;
    let data = event.old_block_entity.clone();
    wards().removed(event.dimension.key().id(), [x, y, z], event.old, data);
}

/// `level_tick_post` on a server: puts back what went in this level.
pub fn tick(host: &mut dyn ServerHost) {
    let enforced = enforced(host);
    ENFORCED.store(enforced, Ordering::Relaxed);
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let mut due = wards()
        .gone
        .take(host.dimension(), |pos| level.is_loaded(host, pos));
    if !enforced {
        due.clear();
    }
    // All of them before any neighbour hears of it: half a door would fall at once.
    let quiet = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
    for (pos, block) in &due {
        // Another warded block put in its place must not come back in turn, or the two would never stop.
        if place(host, level, *pos).is_some() {
            edit(host, level, *pos, |data| {
                data.insert(RELEASED.into(), Tag::Byte(1));
            });
        }
        if let Err(error) = level.set_block(host, *pos, block.state, quiet) {
            log::error!("{pos:?} was not put back: {error:?}");
            continue;
        }
        edit(host, level, *pos, |data| *data = block.data.clone());
    }
    for (pos, block) in due {
        let to = NeighbourUpdate::Neighbours;
        if let Err(error) = level.update_neighbors(host, pos, block.state, to) {
            log::error!("the neighbours of {pos:?} were not told: {error:?}");
        }
    }
}

pub fn stopped() {
    *wards() = Wards::new();
    ENFORCED.store(true, Ordering::Relaxed);
}

/// `block_drops`: a warded block drops nothing while wards are enforced.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    let ours = level.state_block(event.state).and_then(Kind::of).is_some();
    if ours && ENFORCED.load(Ordering::Relaxed) {
        event.drops.clear();
    }
}

struct Warded;

#[mod_api::horizon_part]
impl BlockPart for Warded {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(id) = event.placer.and_then(|placer| placer.uuid(host)) else {
            return;
        };
        let Some(player) = host.player(id) else {
            return;
        };
        let ward = Ward {
            owner: Some(person(host, player)),
            guests: Vec::new(),
        };
        set_ward(host, event.level, event.pos, &ward);
    }

    fn destroy_progress(
        &self,
        host: HostSide<'_>,
        event: &mut DestroyProgressEvent,
    ) -> Option<f32> {
        match host {
            HostSide::Server(host) => server_progress(host, event),
            HostSide::Client(host) => client_progress(host, event),
        }
    }

    /// A creative player's break is for good; anyone else's does nothing, however fast their tool.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        if !enforced(host) {
            return None;
        }
        let player = host.player(event.player)?;
        if player.is_creative(host) != Some(true) {
            return Some(false);
        }
        let level = host.level(host.dimension())?;
        release(host, level, event.pos);
        None
    }
}

fn server_progress(host: &mut dyn ServerHost, event: &DestroyProgressEvent) -> Option<f32> {
    let kind = Kind::of(&event.state.block().id(host))?;
    if enforced(host) {
        return Some(dig(kind, true, 0.0, 0.0));
    }
    let (like, hardness) = match kind {
        Kind::Plate => LIKE_WOOD,
        Kind::Stone | Kind::Door => LIKE_ROCK,
        Kind::Glass => NEEDS_PICKAXE,
    };
    let like = host.block_state_id(like)?;
    let level = host.level(host.dimension())?;
    let player = host.entity(event.player)?.uuid(host)?;
    let player = host.player(player)?;
    let progress = player.destroy_progress(host, level, event.pos, like)?;
    Some(dig(kind, false, progress, hardness))
}

/// The client cannot ask how fast its player digs another block: it goes by the tool alone, and the server's
/// answer decides.
fn client_progress(host: &dyn ClientHost, event: &DestroyProgressEvent) -> Option<f32> {
    let kind = Kind::of(&event.state.block().id(host))?;
    if net::client_config(host).allow_warded_stone {
        return Some(dig(kind, true, 0.0, 0.0));
    }
    let level = host.level(host.dimension())?;
    let player = host.living(host.entity(event.player)?)?;
    let tool = player.equipment(host, EquipmentSlot::MainHand);
    let speed = level.block_break_speed(host, event.pos, tool.as_ref())?;
    let rock = host.block_state_id(NEEDS_PICKAXE.0)?;
    let states = host.block_states();
    let pickaxe =
        tool.is_some_and(|tool| states.is_correct_tool_for_drops(rock, &tool) == Some(true));
    Some(dig(kind, false, share(kind, speed, pickaxe), 1.0))
}

struct WardedEntity;

#[mod_api::horizon_part]
impl BlockPart for WardedEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for WardedEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_on_load(&self, host: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        if let Some(data) = event.entity.data(host) {
            record(host, event.level, event.pos, data);
        }
    }

    fn on_chunk_unloaded(&self, host: HostSide<'_>, event: &mut OnChunkUnloadedEvent<'_>) {
        if let HostSide::Server(host) = host {
            wards().forget(host.dimension(), event.pos);
        }
    }
}

/// `right_click_block`: a key takes every click on a block, whatever the block is. The client must know, or it
/// would show a trapdoor open; the server answers in [`Key`].
pub fn clicked(host: &HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> bool {
    let HostSide::Client(host) = host else {
        return false;
    };
    let host: &dyn Host = &**host;
    let key = event.click.stack.is_some_and(|held| {
        let id = held.item().id(host);
        id == IRON_KEY || id == GOLD_KEY
    });
    if key {
        *event.cancellation_result = InteractionResult::Success;
    }
    key
}

struct Key(Access);

#[mod_api::horizon_part]
impl ItemPart for Key {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        use_key(host, self.0, event.stack, event.click);
        Some(InteractionResult::SuccessServer)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(link) = Link::from_item(&bridge::custom_data(event.stack)) {
            for line in link.tooltip() {
                event.lines.push((purple(line), PURPLE));
            }
        }
    }
}

fn purple(line: impl Into<String>) -> Text {
    let mut style = TextStyle::default();
    style.color = Some("dark_purple".into());
    style.italic = Some(true);
    Text::literal(line.into()).with_style(style)
}

/// A key used on a block (`ItemKey#onItemUseFirst`). None where it has nothing to do.
fn use_key(
    host: &mut dyn ServerHost,
    key: Access,
    stack: &ItemStack,
    click: &BlockClick<'_>,
) -> Option<()> {
    let level = host.level(click.dimension.key().id())?;
    let (kind, pos) = place(host, level, click.pos)?;
    let lock = kind.lock()?;
    let player = host.player(click.player)?;
    let user = person(host, player);
    let mut ward = ward(host, level, pos)?;
    let link = Link::from_item(&bridge::custom_data(stack));
    let linked = link.as_ref().map(|link| link.location.as_str());
    let (message, pitch) = match ward.use_key(&user, key, linked, &location(pos)) {
        KeyUse::Nothing => return None,
        KeyUse::NotLinked => (NOT_LINKED.to_string(), None),
        KeyUse::HasAccess => (HAS_ACCESS.to_string(), None),
        KeyUse::Link => {
            // A copy, so that a name given to it stays.
            let mut new = stack.clone();
            new.set_count(1).ok()?;
            bridge::set_custom_data(&mut new, &Link::new(pos, lock).to_item(), None);
            new.set_glint_override(host, Some(true));
            if let Err(error) = player.give_stack(host, new) {
                log::error!("a linked key was not given: {error:?}");
                return None;
            }
            (lock.linked().to_string(), Some(LINK_PITCH))
        }
        KeyUse::LetIn => {
            set_ward(host, level, pos, &ward);
            (lock.let_in(key), Some(ACCESS_PITCH))
        }
    };
    if let Err(error) = player.tell(host, purple(message)) {
        log::error!("a key's message was not told: {error:?}");
    }
    // Only a key that did something sounds and is used up.
    if let Some(pitch) = pitch {
        let at = click.pos.map(f64::from);
        level.play_sound(host, SOUND, at, SoundSource::Blocks, 1.0, pitch);
        if player.is_creative(host) != Some(true) {
            use_one(host, player, click.hand);
        }
    }
    Some(())
}

fn use_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let left = living.equipment(host, slot).and_then(|held| held.shrink(1));
    if let Err(error) = living.set_equipment(host, slot, left) {
        log::error!("a key was not used up: {error:?}");
    }
}

/// The casting wand on a warded block (`ItemWandCasting#onItemUseFirst:150-189`), but not on a pressed plate.
struct TakeBack;

#[mod_api::horizon_part]
impl ItemPart for TakeBack {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(click.dimension.key().id())?;
        let block = level.block(host, click.pos)?;
        let id = block.id(host);
        let powered = level.block_property(host, click.pos, "powered");
        if id == PLATE && powered.as_deref() == Some("true") {
            return None;
        }
        let ward = ward(host, level, click.pos)?;
        let user = person(host, host.player(click.player)?);
        if !ward.wand_takes(&user, enforced(host)) {
            return None;
        }
        let item = ItemStack::new(host.item_key(&Identifier::parse(&id).ok()?)?, 1)?;
        release(host, level, click.pos);
        if let Some(other) = other_half(host, level, click.pos) {
            // Quietly, so that the half that is left does not fall and drop a second door.
            let air = host.block_state_id("minecraft:air")?;
            let quiet = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
            if let Err(error) = level.set_block(host, other, air, quiet) {
                log::error!("half a door was not taken: {error:?}");
                return None;
            }
        }
        // With the sound and the bits of a broken block, but without its drops: they depend on the option.
        if let Err(error) = level.destroy_block(host, click.pos, false, None, false) {
            log::error!("a warded block was not taken: {error:?}");
            return None;
        }
        if let Err(error) = level.pop_resource(host, click.pos, item) {
            log::error!("a warded block taken by a wand is lost: {error:?}");
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: &str = "test:wards";
    const LOWER: [i32; 3] = [1, 64, 1];
    const UPPER: [i32; 3] = [1, 65, 1];

    fn owned_by(name: &str) -> Compound {
        let ward = Ward {
            owner: Some(Person {
                name: name.into(),
                id: Some(7),
            }),
            guests: Vec::new(),
        };
        let mut data = Compound::default();
        store(&mut data, &ward);
        data
    }

    fn released(mut data: Compound) -> Compound {
        data.insert(RELEASED.into(), Tag::Byte(1));
        data
    }

    /// What comes back, with the name of its owner.
    fn back(wards: &mut Wards<&'static str>) -> Vec<([i32; 3], &'static str, Option<String>)> {
        let gone = wards.gone.take(LEVEL, |_| true);
        gone.into_iter()
            .map(|(pos, block)| (pos, block.state, text(&block.data, OWNER)))
            .collect()
    }

    /// `/setblock`, `/fill`, an explosion, an enderman and a mod give the data; the agent's `setblock` does not.
    #[test]
    fn a_ward_comes_back_with_its_owner_with_and_without_the_engines_data() {
        for state in ["door", "stone", "glass", "plate[setting=1]"] {
            for data in [Some(owned_by("Ann")), None] {
                let mut wards = Wards::new();
                wards.record(LEVEL, LOWER, owned_by("Ann"));
                wards.removed(LEVEL, LOWER, state, data);
                assert_eq!(back(&mut wards), [(LOWER, state, Some("Ann".into()))]);
                assert!(wards.records.is_empty());
            }
        }
    }

    /// One half goes without its data, and the other falls with it; or a fill takes both.
    #[test]
    fn both_halves_of_a_door_come_back_with_their_owner() {
        for (lower, upper) in [
            (None, Some(owned_by("Ann"))),
            (Some(owned_by("Ann")), None),
            (None, None),
        ] {
            let mut wards = Wards::new();
            wards.record(LEVEL, LOWER, owned_by("Ann"));
            wards.record(LEVEL, UPPER, owned_by("Ann"));
            wards.removed(LEVEL, LOWER, "lower", lower);
            wards.removed(LEVEL, UPPER, "upper", upper);
            let ann = || Some("Ann".to_string());
            let both = [(LOWER, "lower", ann()), (UPPER, "upper", ann())];
            assert_eq!(back(&mut wards), both);
        }
    }

    #[test]
    fn a_released_ward_stays_away_with_and_without_the_engines_data() {
        for data in [Some(released(owned_by("Ann"))), None] {
            let mut wards = Wards::new();
            wards.record(LEVEL, LOWER, released(owned_by("Ann")));
            wards.removed(LEVEL, LOWER, "stone", data);
            assert!(back(&mut wards).is_empty());
            // Its record is gone with it: what is placed there next is not released.
            wards.removed(LEVEL, LOWER, "glass", None);
            assert_eq!(back(&mut wards), [(LOWER, "glass", None)]);
        }
    }

    #[test]
    fn the_first_of_two_that_went_from_a_place_comes_back() {
        let mut wards = Wards::new();
        wards.record(LEVEL, LOWER, owned_by("Ann"));
        wards.removed(LEVEL, LOWER, "stone", None);
        wards.removed(LEVEL, LOWER, "glass", Some(Compound::default()));
        wards.removed("test:other", LOWER, "glass", None);
        let ann = Some("Ann".to_string());
        assert_eq!(back(&mut wards), [(LOWER, "stone", ann)]);
    }

    #[test]
    fn an_unloaded_chunk_keeps_no_records() {
        let mut wards = Wards::<()>::new();
        wards.record(LEVEL, LOWER, owned_by("Ann"));
        assert!(wards.forget("test:other", LOWER).is_none());
        assert!(wards.forget(LEVEL, LOWER).is_some());
        assert!(wards.records.is_empty());
    }

    #[test]
    fn a_ward_is_saved_beside_a_plates_setting() {
        let person = |name: &str, id| Person {
            name: name.into(),
            id,
        };
        let guest = |name, id, access| Guest {
            person: person(name, id),
            access,
        };
        let ward = Ward {
            owner: Some(person("Ann", Some(u128::MAX - 5))),
            guests: vec![
                guest("Bob", Some(7), Access::Use),
                guest("Cid", None, Access::Share),
            ],
        };
        let mut data: Compound = [("setting".into(), Tag::Byte(2))].into();
        assert_eq!(load(&data), Ward::default());
        store(&mut data, &ward);
        assert_eq!(load(&data), ward);
        assert_eq!(text(&data, OWNER).as_deref(), Some("Ann"));
        assert_eq!(data.get(&"setting".into()), Some(&Tag::Byte(2)));
        store(&mut data, &Ward::default());
        assert_eq!(load(&data), Ward::default());
        assert_eq!(data.get(&"setting".into()), Some(&Tag::Byte(2)));
    }
}
