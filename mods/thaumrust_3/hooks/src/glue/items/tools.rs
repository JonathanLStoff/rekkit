//! Glue for the tools: the Axe of the Stream takes the farthest log of a tree, by breaking and by right click;
//! the Pickaxe of the Core finds clusters in ores and aspects behind a face, and sets on fire what it hits;
//! the Shovel of the Earthmover digs and lays a 3x3;
//! the Hoe of Growth tills a 3x3 and grows plants and saplings;
//! the Sword of the Zephyr hits all around its target and, held up, slows a fall and drives everything off.

use crate::glue::blocks::held;
use crate::glue::blocks::magical_saplings::{grow_greatwood, grow_silverwood};
use crate::glue::client::{particle_block, particle_light, particles};
use crate::glue::derived_aspects::{Bonus, on_server};
use crate::glue::entities::golems::body as golems;
use crate::glue::entities::special_items;
use crate::glue::items::worn_draw;
use crate::glue::{net, net_effects};
use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tc::arcane_bore::{FORTUNE, level_of};
use tc::arcane_bore_dig::{cluster_chance, cluster_of};
use tc::aspects::aspect::Aspect;
use tc::aspects::list::AspectList;
use tc::items::connected_logs::{self as logs, LogKind};
use tc::items::core_pickaxe::{self as core, Strongest};
use tc::items::earthmover as earth;
use tc::items::growth_hoe as growth;
use tc::items::wand_vis;
use tc::items::zephyr_sword as zephyr;
use tc::magical_saplings::Sapling;
use tc::net::Message;

/// Whether the next right click is the cheaper one of its pair. One for all axes, as in the original.
static SECOND_CLICK: AtomicBool = AtomicBool::new(false);

/// The puff along the ground under a held Sword of the Zephyr.
static SMOKE: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let axe = r.item_key(logs::AXE);
    r.item_part(axe, Stream);
    let pickaxe = r.item_key(core::PICKAXE);
    r.item_part(pickaxe, Core);
    let shovel = r.item_key(earth::SHOVEL);
    r.item_part(shovel, Earthmover);
    let hoe = r.item_key(growth::HOE);
    r.item_part(hoe, Growth);
    let sword = r.item_key(zephyr::SWORD);
    r.item_part(sword, Zephyr);
    let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
}

struct Stream;

#[mod_api::horizon_part]
impl ItemPart for Stream {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.hand != Hand::Main {
            return None;
        }
        match host {
            HostSide::Client(host) => {
                let player = host.player(event.player)?;
                takes(&*host, player, event.pos)?;
            }
            HostSide::Server(host) => {
                let player = host.player(event.player)?;
                let level = takes(&*host, player, event.pos)?;
                take_farthest(host, level, player, event.stack, event.pos);
                let second = SECOND_CLICK.fetch_xor(true, Ordering::Relaxed);
                wear(host, player, logs::click_wear(second));
            }
        }
        Some(InteractionResult::Success)
    }
}

/// `break_block`: our tools that break in their own way. True to cancel.
pub fn breaks(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) -> bool {
    let Some(player) = host.acting_player() else {
        return false;
    };
    let held = host
        .living(player.entity())
        .and_then(|living| living.equipment(&*host, EquipmentSlot::MainHand));
    let Some(tool) = held else {
        return false;
    };
    match tool.item().id(&*host).as_str() {
        logs::AXE => fells(host, player, &tool, event.pos),
        core::PICKAXE => mines(host, player, &tool, event.pos).is_some(),
        earth::SHOVEL => {
            digs(host, player, &tool, event.pos);
            false
        }
        _ => false,
    }
}

/// The farthest log goes instead of the one struck.
fn fells(host: &mut dyn ServerHost, player: PlayerRef, axe: &ItemStack, pos: [i32; 3]) -> bool {
    let Some(level) = takes(&*host, player, pos) else {
        return false;
    };
    take_farthest(host, level, player, axe, pos);
    wear(host, player, logs::BREAK_WEAR);
    true
}

/// The player's level, if the axe does its own work there: on a log, and not while sneaking.
fn takes(host: &dyn Host, player: PlayerRef, pos: [i32; 3]) -> Option<LevelRef> {
    if player.is_secondary_use_active(host)? {
        return None;
    }
    let level = host.level(host.dimension())?;
    let block = level.block_state(host, pos)?.block();
    host.block_in_tag(block, logs::LOGS)?.then_some(level)
}

/// Breaks the log farthest from `pos` and sends its drops to the player.
fn take_farthest(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    axe: &ItemStack,
    pos: [i32; 3],
) {
    let Some(log) = farthest(&*host, level, pos) else {
        return;
    };
    let by = player.entity();
    net_effects::block_bubbles(host, by, log, logs::BUBBLES);
    net_effects::block_bubbles(host, by, pos, logs::BUBBLES);
    let drop = player.is_creative(&*host) != Some(true);
    // Shows and sounds the breaking too, and hands the drops over instead of spawning them.
    match level.destroy_block(host, log, drop, Some(axe), true) {
        Ok(drops) => {
            let middle = log.map(|c| f64::from(c) + 0.5);
            for stack in drops.into_iter().flatten() {
                let to = by;
                special_items::spawn_following_item(host, level, middle, &stack, to, logs::TRAIL);
            }
        }
        Err(error) => log::error!("the log at {log:?} was not taken: {error:?}"),
    }
    let (at, volume) = (pos.map(f64::from), logs::SOUND_VOLUME);
    level.play_sound(host, logs::SOUND, at, SoundSource::Blocks, volume, 1.0);
}

fn farthest(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    let struck = level.block_state(host, pos)?.block().id(host);
    let kind = LogKind::of(&struck);
    let mut known = HashMap::new();
    Some(logs::farthest(pos, |place| {
        level.block_state(host, place).is_some_and(|state| {
            let block = state.block();
            *known.entry(block).or_insert_with(|| {
                host.block_in_tag(block, logs::LOGS) == Some(true)
                    && LogKind::of(&block.id(host)) == kind
            })
        })
    }))
}

/// Wears the tool in the main hand;the engine spares it in creative.
fn wear(host: &mut dyn ServerHost, player: PlayerRef, amount: i32) {
    if let Some(living) = host.living(player.entity()) {
        living.hurt_and_break(host, EquipmentSlot::MainHand, amount);
    }
}

struct Core;

#[mod_api::horizon_part]
impl ItemPart for Core {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.hand != Hand::Main {
            return None;
        }
        match host {
            HostSide::Client(host) => {
                let (kind, count) = (core::SPARKLE_KIND, core::SPARKLES);
                particle_light::block_sparkle(host, event.pos, Some(kind), count);
            }
            HostSide::Server(host) => {
                let player = host.player(event.player)?;
                look(host, player, event.pos, event.face);
                wear(host, player, core::LOOK_WEAR);
            }
        }
        Some(InteractionResult::Success)
    }

    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        set_on_fire(host, event.player, event.entity);
        Flow::Continue
    }
}

/// Two seconds of fire; a player burns only where the one who hits may harm them.
fn set_on_fire(host: &mut dyn ServerHost, player: u128, entity: i32) -> Option<()> {
    let target = host.entity(entity.cast_unsigned())?;
    let hit = host.living(target).and_then(|living| living.player(&*host));
    if let Some(hit) = hit
        && host.player(player)?.can_harm(&*host, hit) != Some(true)
    {
        return None;
    }
    let ticks = core::burning(target.fire_ticks(&*host).unwrap_or(0));
    target.set_remaining_fire_ticks(host, ticks);
    Some(())
}

/// Mines a metal ore, by chance for one cluster instead of its drops, for no wear. `None`: it breaks as any block.
fn mines(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    tool: &ItemStack,
    pos: [i32; 3],
) -> Option<()> {
    if player.is_secondary_use_active(&*host)? || player.is_creative(&*host)? {
        return None;
    }
    let level = host.level(host.dimension())?;
    let ore = level.block_state(&*host, pos)?.block();
    // By the block and its tags: ores drop raw metal now, and that of another mod may have no tag.
    let cluster = cluster_of(&ore.id(&*host), |tag| {
        host.block_in_tag(ore, tag) == Some(true)
    })?;
    let cluster = host.item_key(&Identifier::parse(cluster).ok()?)?;
    let drops = match level.destroy_block(host, pos, true, Some(tool), true) {
        Ok(drops) => drops?,
        Err(error) => {
            log::error!("the ore at {pos:?} was not mined: {error:?}");
            return None;
        }
    };
    let chance = cluster_chance(level_of(&tool.enchantments(), FORTUNE));
    let lucky = !drops.is_empty() && roll(host, level) <= chance;
    let found = ItemStack::new(cluster, 1).filter(|_| lucky);
    for stack in core::mined(drops, found) {
        if let Err(error) = level.pop_resource(host, pos, stack) {
            log::error!("a drop of the ore at {pos:?} is lost: {error:?}");
        }
    }
    if lucky {
        let pitch = core::ping_pitch(roll(host, level));
        sound(host, level, core::PING, pos, core::PING_VOLUME, pitch);
    }
    Some(())
}

/// Tells the player the strongest aspect among what the blocks behind that side would drop.
fn look(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], face: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let pitch = core::look_pitch(roll(host, level));
    sound(host, level, wand_vis::SOUND, pos, core::LOOK_VOLUME, pitch);
    let mut strongest = Strongest::default();
    for place in core::column(pos, face) {
        // As an unenchanted hand would get them, as in the original.
        let drops = level.block_drops(host, place, None, None);
        for stack in drops.ok().flatten().unwrap_or_default() {
            strongest.see(&on_server(&*host, &stack, Bonus::Without));
        }
    }
    if let Some((aspect, amount)) = strongest.found() {
        let message = Message::CoreAspect {
            at: pos,
            face: face.map(|step| step as i8),
            aspect,
            amount,
        };
        net::to_player(host, player, &message);
    }
}

/// On the client: what `look` found.
pub fn shown(pos: [i32; 3], face: [i8; 3], aspect: Aspect, amount: i32) {
    let mut aspects = AspectList::new();
    aspects.add(aspect, amount);
    worn_draw::found(pos, face.map(i32::from), aspects);
}

/// Who struck a block with the shovel without sneaking, and when: that block costs no wear. One for each player,
/// as the parts of a split level tick at the same time.
static SPARED: Mutex<Vec<(u32, i64)>> = Mutex::new(Vec::new());

fn spared() -> MutexGuard<'static, Vec<(u32, i64)>> {
    SPARED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes when a block of this player was spared last.
fn take_spared(spared: &mut Vec<(u32, i64)>, player: u32) -> Option<i64> {
    let at = spared.iter().position(|(who, _)| *who == player)?;
    Some(spared.swap_remove(at).1)
}

fn spare(spared: &mut Vec<(u32, i64)>, player: u32, now: i64) {
    take_spared(spared, player);
    spared.push((player, now));
}

struct Earthmover;

#[mod_api::horizon_part]
impl ItemPart for Earthmover {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.hand != Hand::Main {
            return None;
        }
        let laid = match host {
            // Only the server knows whether anything is laid; it swings the arm then.
            HostSide::Client(_) => false,
            HostSide::Server(host) => lay(host, event).unwrap_or(false),
        };
        Some(if laid {
            InteractionResult::SuccessServer
        } else {
            InteractionResult::Consume
        })
    }

    fn damage_item(&self, host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) -> Flow {
        let Some(by) = event.entity else {
            return Flow::Continue;
        };
        let now = host
            .level(host.dimension())
            .and_then(|level| level.game_time(&*host));
        let spared = take_spared(&mut spared(), by.id());
        if spared.is_some() && spared == now {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// Digs what a shovel is good for around the block struck, which itself breaks as any block.
fn digs(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    shovel: &ItemStack,
    pos: [i32; 3],
) -> Option<()> {
    let sneaking = player.is_secondary_use_active(&*host)?;
    if !earth::digs_around(sneaking, player.is_creative(&*host)?) {
        return None;
    }
    let level = host.level(host.dimension())?;
    if is_dug(&*host, level, pos) {
        let tool = without_silk_touch(shovel);
        for place in earth::beside(pos) {
            if is_dug(&*host, level, place) && player.may_interact(&*host, place) == Some(true) {
                wear(host, player, earth::WEAR);
                dig(host, level, player, &tool, place);
            }
        }
    }
    // After the others, whose wear would use it up.
    let now = level.game_time(&*host)?;
    spare(&mut spared(), player.entity().id(), now);
    Some(())
}

fn is_dug(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block_state(host, pos)
        .is_some_and(|state| host.block_in_tag(state.block(), earth::DIGS) == Some(true))
}

/// Takes one block and sends its drops to the player.
fn dig(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    tool: &ItemStack,
    pos: [i32; 3],
) {
    match level.destroy_block(host, pos, true, Some(tool), true) {
        Ok(drops) => {
            let middle = pos.map(|c| f64::from(c) + 0.5);
            for stack in drops.into_iter().flatten() {
                let to = player.entity();
                special_items::spawn_following_item(host, level, middle, &stack, to, earth::TRAIL);
            }
        }
        Err(error) => log::error!("the block at {pos:?} was not dug: {error:?}"),
    }
}

/// The shovel as it digs the others: only its fortune counts, as in the original.
fn without_silk_touch(shovel: &ItemStack) -> ItemStack {
    let fortune = level_of(&shovel.enchantments(), FORTUNE);
    let mut levels = Compound::default();
    if fortune > 0 {
        levels.insert(FORTUNE.into(), Tag::Int(fortune.cast_signed()));
    }
    let mut tool = shovel.clone();
    let patch = [("minecraft:enchantments".into(), Tag::Compound(levels))].into();
    if let Err(error) = tool.apply_components(&patch) {
        log::error!("the shovel kept its enchantments: {error:?}");
    }
    tool
}

/// Lays blocks of the kind clicked from the inventory; whether there was any.
fn lay(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<bool> {
    let player = host.player(event.player)?;
    let level = player.entity().level(&*host)?;
    if player.may_build(&*host) != Some(true) {
        return None;
    }
    let clicked = level.block_state(&*host, event.pos)?;
    let id = clicked.block().id(&*host);
    let plain = host.block_state_id(&id)?;
    if !earth::is_plain(
        &host.block_state_string(clicked)?,
        &host.block_state_string(plain)?,
        host.block_states().replaceable(clicked) == Some(true),
    ) {
        return None;
    }
    let mut kinds = Vec::new();
    for choice in earth::choices(&id) {
        let state = host.block_state_id(choice)?;
        if let Some(item) = host.block_item(state.block()) {
            kinds.push((state, item));
        }
    }
    let sound = host.block_states().sound(clicked);
    let mut laid = false;
    for place in earth::against(event.pos, event.face) {
        if !is_free(&*host, level, place) || player.may_interact(&*host, place) != Some(true) {
            continue;
        }
        let found = kinds
            .iter()
            .find_map(|&(state, item)| Some((state, find(host, player, item)?)));
        let Some((state, (slot, stack))) = found else {
            break;
        };
        if !put(host, level, place, state) {
            continue;
        }
        if let Err(error) = player.set_inventory_slot(host, slot, stack.shrink(1)) {
            log::error!("a block laid was not taken from slot {slot}: {error:?}");
        }
        if let Some(sound) = &sound {
            let (at, pitch) = (place.map(f64::from), earth::pitch(roll(host, level)));
            let source = SoundSource::Blocks;
            level.play_sound(host, &sound.place, at, source, earth::VOLUME, pitch);
        }
        wear(host, player, earth::WEAR);
        net_effects::block_sparkle(
            host,
            player.entity(),
            place,
            earth::SPARKLE,
            earth::SPARKLES,
        );
        laid = true;
    }
    Some(laid)
}

fn is_free(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block_state(host, pos).is_some_and(|state| {
        host.block_states().replaceable(state) == Some(true)
            && host
                .block_state_string(state)
                .is_some_and(|state| earth::gives_way(&state))
    })
}

/// Puts the block there, joined to its neighbours. False where it cannot stay.
fn put(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: BlockState) -> bool {
    let joined = level
        .update_from_neighbour_shapes_typed(host, pos, state)
        .unwrap_or(state);
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    joined.block() == state.block() && level.set_block(host, pos, joined, flags) == Ok(true)
}

/// The first main slot with that item, and what is in it. One with contents of its own is left alone.
fn find(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey) -> Option<(u32, ItemStack)> {
    let player = player.uuid();
    (0..36).find_map(|slot: u32| {
        let place = ItemPlace::PlayerSlot {
            player,
            slot: slot.cast_signed(),
        };
        let stack = place.stack(host)?;
        let filled = stack
            .components()
            .is_some_and(|own| own.as_nbt().contains_key(&"minecraft:container".into()));
        (stack.item() == item && !filled).then_some((slot, stack))
    })
}

struct Growth;

#[mod_api::horizon_part]
impl ItemPart for Growth {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.hand != Hand::Main {
            return None;
        }
        // Sneaking it is a plain hoe, which the game itself does.
        let did = match host {
            HostSide::Client(host) => {
                let player = host.player(event.player)?;
                if player.is_secondary_use_active(&*host)? {
                    return None;
                }
                // Only the server knows whether anything is done; it swings the arm then.
                false
            }
            HostSide::Server(host) => {
                let player = host.player(event.player)?;
                if player.is_secondary_use_active(&*host)? {
                    return None;
                }
                tends(host, player, event).unwrap_or(false)
            }
        };
        Some(if did {
            InteractionResult::SuccessServer
        } else {
            InteractionResult::Consume
        })
    }
}

/// Tills the 3x3, or where nothing can be tilled grows what was clicked; whether it did either.
fn tends(host: &mut dyn ServerHost, player: PlayerRef, event: &UseOnEvent<'_>) -> Option<bool> {
    let level = player.entity().level(&*host)?;
    if player.may_build(&*host) != Some(true) {
        return None;
    }
    let mut did = false;
    for place in growth::tilled(event.pos) {
        if player.may_interact(&*host, place) == Some(true)
            && till(host, level, player, event, place).is_some()
        {
            net_effects::block_sparkle(
                host,
                player.entity(),
                place,
                growth::SPARKLE,
                growth::SPARKLES,
            );
            did = true;
        }
    }
    if did {
        return Some(true);
    }
    let (cost, sparkles) = grow(host, level, event.stack, event.pos)?;
    wear(host, player, cost);
    net_effects::block_sparkle(host, player.entity(), event.pos, growth::SPARKLE, sparkles);
    let pitch = growth::pitch(roll(host, level));
    let volume = growth::VOLUME;
    sound(host, level, wand_vis::SOUND, event.pos, volume, pitch);
    Some(true)
}

/// Tills one block as any hoe does, for the same wear. `None`: it cannot be tilled.
fn till(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    event: &UseOnEvent<'_>,
    pos: [i32; 3],
) -> Option<()> {
    let point = std::array::from_fn(|i| f64::from(pos[i]) + 0.5 + f64::from(event.face[i]) * 0.5);
    let hit = BlockHit::new(point, event.face, false);
    let tilled = level.block_transform(&*host, player, Hand::Main, event.stack, pos, hit)?;
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if level.set_block(host, pos, tilled.state, flags) != Ok(true) {
        return None;
    }
    // The roots in rooted dirt.
    if let Some(table) = &tilled.loot {
        let drops = level.roll_loot(host, table, point, Some(event.stack), Some(player.entity()));
        for stack in drops.ok().flatten().unwrap_or_default() {
            if let Err(error) = level.pop_resource(host, pos, stack) {
                log::error!("a drop of the soil at {pos:?} is lost: {error:?}");
            }
        }
    }
    sound(host, level, &tilled.sound, pos, 1.0, 1.0);
    wear(host, player, tilled.durability.cast_signed());
    Some(())
}

/// Grows the plant or the sapling there. The wear it costs and its sparkles, or `None` where nothing grows.
fn grow(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hoe: &ItemStack,
    pos: [i32; 3],
) -> Option<(i32, i8)> {
    let plant = level.block(&*host, pos)?;
    let block = plant.id(&*host);
    let whole = growth::grows_whole(&block, |tag| host.block_in_tag(plant, tag) == Some(true));
    let fed = growth::feed(whole, || {
        let grew = level.bone_meal(host, pos);
        grew.then(|| level.block(&*host, pos) == Some(plant))
    });
    if fed {
        return Some((growth::BONE_MEAL_WEAR, growth::BONE_MEAL_SPARKLES));
    }
    let sapling = growth::grows(&block, hoe.damage())?;
    // Paid for also where the tree does not fit, as in the original.
    match sapling {
        Sapling::Greatwood => grow_greatwood(host, level, pos),
        Sapling::Silverwood => grow_silverwood(host, level, pos),
    };
    Some((growth::sapling_wear(sapling), growth::SPARKLES))
}

fn sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    id: &str,
    pos: [i32; 3],
    volume: f32,
    pitch: f32,
) {
    let at = pos.map(|c| f64::from(c) + 0.5);
    level.play_sound(host, id, at, SoundSource::Blocks, volume, pitch);
}

/// A random number in 0..1 from the level.
fn roll(host: &mut dyn ServerHost, level: LevelRef) -> f32 {
    let roll = level.with_random(host, |random| random.next_float());
    roll.unwrap_or(0.5)
}

/// The players whose sweep strikes now: its own blows sweep no further.
static SWEEPING: Mutex<Vec<u128>> = Mutex::new(Vec::new());
/// Sweeps the engine would not run inside the blow (a guest's turn), for the level's tick.
static WAITING: Mutex<Vec<Sweep>> = Mutex::new(Vec::new());
/// How often a waiting sweep is tried, in the ticks of the part of the level that holds the player.
const SWEEP_TRIES: u32 = 20;
/// How long it waits for that part.
const SWEEP_WAIT: Duration = Duration::from_secs(5);

/// The other blows of one with the Sword of the Zephyr.
struct Sweep {
    player: u128,
    victims: Vec<EntityRef>,
    /// The charge of the blow itself; none of the others is weaker.
    charge: Option<i32>,
    tries: u32,
    since: Instant,
}

impl Sweep {
    /// Strikes with the engine's own attack and keeps those it must be asked for again.
    fn strike(&mut self, host: &mut dyn ServerHost) {
        let player = host.player(self.player);
        let Some(player) = player.filter(|player| holds_zephyr(&*host, *player)) else {
            self.victims.clear();
            return;
        };
        let charge = player.attack_strength_ticker(&*host);
        sweeping().push(self.player);
        self.victims.retain(|victim| {
            if let Some(charge) = self.charge {
                player.set_attack_strength_ticker(host, charge);
            }
            matches!(
                player.attack(host, *victim),
                Err(AttackRefused::Busy | AttackRefused::OtherLevel)
            )
        });
        sweeping().retain(|player| *player != self.player);
        if let Some(charge) = charge {
            player.set_attack_strength_ticker(host, charge);
        }
    }
}

fn waiting() -> MutexGuard<'static, Vec<Sweep>> {
    WAITING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn sweeping() -> MutexGuard<'static, Vec<u128>> {
    SWEEPING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes the sweeps of the players that this part of the level holds. The others stay for theirs, for a while.
fn take_sweeps(waiting: &mut Vec<Sweep>, held: impl Fn(u128) -> bool) -> Vec<Sweep> {
    let here = waiting.extract_if(.., |sweep| held(sweep.player)).collect();
    waiting.retain(|sweep| sweep.since.elapsed() < SWEEP_WAIT);
    here
}

/// `level_tick_post`: the sweeps that could not run at once.
pub fn tick(host: &mut dyn ServerHost) {
    let sweeps = take_sweeps(&mut waiting(), |player| held::holds_player(&*host, player));
    for mut sweep in sweeps {
        sweep.strike(host);
        sweep.tries -= 1;
        if sweep.tries > 0 && !sweep.victims.is_empty() {
            waiting().push(sweep);
        }
    }
}

/// `server_stopped`.
pub fn stopped() {
    waiting().clear();
    sweeping().clear();
    spared().clear();
}

fn holds_zephyr(host: &dyn Host, player: PlayerRef) -> bool {
    let living = host.living(player.entity());
    let held = living.and_then(|living| living.equipment(host, EquipmentSlot::MainHand));
    held.is_some_and(|held| held.item().id(host) == zephyr::SWORD)
}

/// `sweep_attack`: the Sword of the Zephyr sweeps in its own way, never in the game's. True to cancel.
pub fn sweeps(host: HostSide<'_>, event: &mut SweepAttackEvent<'_>) -> bool {
    let ours = match host {
        HostSide::Client(host) => host
            .local_player()
            .is_some_and(|player| holds_zephyr(&*host, player)),
        HostSide::Server(host) => host
            .acting_player()
            .is_some_and(|player| holds_zephyr(&*host, player)),
    };
    if ours {
        event.sweeping = false;
    }
    ours
}

/// Everything alive close to the target, but the player's own golems and pets.
fn swept(host: &mut dyn ServerHost, player: PlayerRef, target: EntityRef) -> Vec<EntityRef> {
    let (Some(level), Some(body)) = (target.level(&*host), target.bounding_box(&*host)) else {
        return Vec::new();
    };
    let me = player.entity().id();
    let name = player.entity().name(&*host);
    let [low, high] = zephyr::grown(body, zephyr::SWEEP_REACH);
    let mut near = level.entities_in(&*host, low, high).unwrap_or_default();
    near.retain(|entity| {
        if entity.id() == me || entity.id() == target.id() {
            return false;
        }
        let Some(living) = host.living(*entity) else {
            return false;
        };
        if entity.is_alive(&*host) == Some(false) || living.owner(&*host) == Some(player.uuid()) {
            return false;
        }
        if let Some(other) = living.player(&*host) {
            return other.is_spectator(&*host) != Some(true)
                && player.can_harm(&*host, other) == Some(true);
        }
        let golem = golems::state(host, *entity);
        golem.is_none_or(|golem| name.as_ref() != Some(&golem.owner))
    });
    near
}

struct Zephyr;

#[mod_api::horizon_part]
impl ItemPart for Zephyr {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = zephyr::HOLD_TICKS;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = UseAnimation::Block;
    }

    /// The server's half of the wind; the holder's own client does the rest in `client_tick`.
    fn on_use_tick(&self, host: HostSide<'_>, event: &mut OnUseTickEvent<'_>) {
        if let HostSide::Server(host) = host
            && event.entity.is_none()
            && let Some(player) = host.acting_player()
        {
            blow(host, player, event.remaining);
        }
    }

    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        if !sweeping().contains(&event.player)
            && let Some(player) = host.player(event.player)
            && let Some(target) = host.entity(event.entity.cast_unsigned())
        {
            sweep(host, player, target);
        }
        Flow::Continue
    }
}

fn sweep(host: &mut dyn ServerHost, player: PlayerRef, target: EntityRef) {
    let victims = swept(host, player, target);
    if victims.is_empty() {
        return;
    }
    let mut sweep = Sweep {
        player: player.uuid(),
        victims,
        charge: player.attack_strength_ticker(&*host),
        tries: SWEEP_TRIES,
        since: Instant::now(),
    };
    sweep.strike(host);
    if !sweep.victims.is_empty() {
        waiting().push(sweep);
    }
    if let (Some(level), Some(at)) = (target.level(&*host), target.position(&*host)) {
        let pitch = zephyr::pitch(roll(host, level));
        let (id, volume) = (zephyr::SWING, zephyr::SWING_VOLUME);
        level.play_sound(host, id, at, SoundSource::Players, volume, pitch);
    }
}

/// A tick of the held sword: a shorter fall, everything near driven off, the sound and the wear.
fn blow(host: &mut dyn ServerHost, player: PlayerRef, remaining: i32) {
    let me = player.entity();
    let fall = me.fall_distance(&*host);
    if let Some(distance) = fall.filter(|distance| *distance > 0.0) {
        me.set_fall_distance(host, zephyr::fallen(distance));
    }
    let (Some(level), Some(at), Some(body)) = (
        me.level(&*host),
        me.position(&*host),
        me.bounding_box(&*host),
    ) else {
        return;
    };
    let [low, high] = zephyr::grown(body, zephyr::WIND_REACH);
    for entity in level.entities_in(&*host, low, high).unwrap_or_default() {
        if entity.id() != me.id() {
            drive_off(host, at, entity);
        }
    }
    if !zephyr::gusts(remaining) {
        return;
    }
    let pitch = zephyr::pitch(roll(host, level));
    let (id, volume) = (zephyr::WIND, zephyr::WIND_VOLUME);
    level.play_sound(host, id, at, SoundSource::Players, volume, pitch);
    if let Some(living) = host.living(me) {
        let slot = match living.used_item_hand(&*host) {
            Some(Hand::Off) => EquipmentSlot::OffHand,
            _ => EquipmentSlot::MainHand,
        };
        living.hurt_and_break(host, slot, 1);
    }
}

fn drive_off(host: &mut dyn ServerHost, holder: [f64; 3], entity: EntityRef) -> Option<()> {
    let push = zephyr::push(holder, entity.position(&*host)?);
    let living = host.living(entity);
    if let Some(player) = living.and_then(|living| living.player(&*host)) {
        // Their own client moves them, and is told of the push.
        if player.is_spectator(&*host) != Some(true) {
            entity.push(host, push);
        }
        return Some(());
    }
    // Not `push`, which would knock a painting off its wall.
    let speed = entity.velocity(&*host)?;
    entity.set_velocity(host, std::array::from_fn(|i| speed[i] + push[i]));
    Some(())
}

/// `client_tick_post`: slows the fall of this client's player and winds smoke around them. The server cannot do
/// the first, and no client is told what the other players hold up.
pub fn client_tick(host: &mut dyn ClientHost) {
    drift(host);
}

fn drift(host: &mut dyn ClientHost) -> Option<()> {
    let me = host.local_player()?.entity();
    let living = host.living(me)?;
    let slot = match living.used_item_hand(&*host)? {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    if living.equipment(&*host, slot)?.item().id(&*host) != zephyr::SWORD {
        return None;
    }
    let [x, up, z] = me.velocity(&*host)?;
    let next = zephyr::slowed(up);
    if next != up {
        host.set_local_player_velocity([x, next, z]);
    }
    let [x, feet, z] = me.position(&*host)?;
    let [low, high] = me.bounding_box(&*host)?;
    let on_ground = me.on_ground(&*host) == Some(true);
    let center = [x, f64::midpoint(low[1], high[1]), z];
    let floor = zephyr::smoke_floor(feet, on_ground);
    let start = particles::below(360);
    particle_block::smoke_spiral(host, center, zephyr::SMOKE_RADIUS, start, floor);
    if on_ground && let Some(smoke) = SMOKE.get() {
        let [roll] = particles::draws();
        let speed = zephyr::ground_smoke(roll);
        host.add_particle(&ParticleOptions::simple(*smoke), [x, feet + 0.1, z], speed);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sweep(player: u128, since: Instant) -> Sweep {
        Sweep {
            player,
            victims: Vec::new(),
            charge: None,
            tries: SWEEP_TRIES,
            since,
        }
    }

    #[test]
    fn each_part_of_a_level_takes_the_sweeps_of_its_own_players() {
        let now = Instant::now();
        let mut waiting = vec![sweep(1, now), sweep(2, now)];
        let mut tick = |held: u128| -> Vec<u128> {
            let taken = take_sweeps(&mut waiting, |player| player == held);
            taken.iter().map(|sweep| sweep.player).collect()
        };
        assert_eq!(tick(2), [2]);
        assert!(tick(2).is_empty());
        assert_eq!(tick(1), [1]);
    }

    #[test]
    fn a_sweep_whose_player_no_part_holds_is_dropped_after_a_while() {
        let Some(old) = Instant::now().checked_sub(SWEEP_WAIT) else {
            return;
        };
        let mut waiting = vec![sweep(1, old), sweep(2, Instant::now())];
        assert!(take_sweeps(&mut waiting, |_| false).is_empty());
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].player, 2);
    }

    #[test]
    fn players_in_two_parts_are_each_spared_once() {
        let mut spared = Vec::new();
        spare(&mut spared, 1, 100);
        spare(&mut spared, 2, 100);
        spare(&mut spared, 1, 101);
        assert_eq!(take_spared(&mut spared, 1), Some(101));
        assert_eq!(take_spared(&mut spared, 1), None);
        assert_eq!(take_spared(&mut spared, 2), Some(100));
    }
}
