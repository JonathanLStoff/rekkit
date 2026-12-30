//! Glue for the wands that change the world: the Wand of Equal Trade remembers a block and turns others into it, and the Wand
//! of Excavation digs from afar. And the Portable Hole.

use crate::glue::blocks::portable_hole as holes;
use crate::glue::items::attack_wands::{enchants, wear, wear_slot};
use crate::glue::{aura, net_effects};
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, bridge};
use std::collections::{HashMap, VecDeque};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tc::arcane_bore::FORTUNE;
use tc::arcane_bore_dig::{RUMBLE, RUMBLE_VOLUME};
use tc::items::charged_wand::{ChargedWand, PULL_TICKS};
use tc::items::excavation::{self as digging, Aim, Digs};
use tc::items::swap_queue::{self as swaps, PICKED, Swap, SwapQueues};
use tc::portable_hole::{self as hole_rules, Clicked, Hole};

const TRADE_LAYER: &str = "thaumrust_3:trade_wand";
const SHEET: &str = "thaumrust_3:gui/hud_particles";
/// The slots of the main inventory, the hotbar first.
const SLOTS: u32 = 36;
const OFF_HAND: i32 = -106;

/// Sound, volume, pitch: of a click that queues a swap (`WorldTicker`), and of the digging.
const TRADE_SOUND: (&str, f32, f32) = (swaps::SOUND, swaps::SOUND_VOLUME, 1.0);
const DIG_SOUND: (&str, f32, f32) = (RUMBLE, RUMBLE_VOLUME, 1.0);

static QUEUES: LazyLock<Mutex<SwapQueues>> = LazyLock::new(Mutex::default);
static ABSENT: LazyLock<Mutex<Absent>> = LazyLock::new(Mutex::default);
static DIGS: LazyLock<Mutex<Digs>> = LazyLock::new(Mutex::default);

pub fn register(r: &mut dyn Registrar) {
    let trade = r.item_key(ChargedWand::EqualTrade.id());
    r.item_part(trade, Trade);
    let excavation = r.item_key(ChargedWand::Excavation.id());
    r.item_part(excavation, Excavation);
    let hole = r.item_key(hole_rules::ITEM);
    r.item_part(hole, PortableHole);
}

/// The waiting swaps, on the server. Do not hold it while the world changes.
fn queues() -> MutexGuard<'static, SwapQueues> {
    QUEUES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The players whose swaps wait for them, on the server.
fn absent() -> MutexGuard<'static, Absent> {
    ABSENT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the players dig, on the server. Do not hold it over a call of the host.
fn digs() -> MutexGuard<'static, Digs> {
    DIGS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn stopped() {
    queues().clear();
    absent().0.clear();
    digs().clear();
}

struct Trade;

#[mod_api::horizon_part]
impl ItemPart for Trade {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        // The original has no off hand.
        if click.hand != Hand::Main {
            return None;
        }
        let player = host.player(click.player)?;
        let level = host.level(click.dimension.key().id())?;
        if player.is_secondary_use_active(&*host)? {
            remember(host, level, player, event.stack, click.pos)?;
        } else {
            let steps = swaps::steps(enchants(event.stack).potency);
            trade(host, level, player, event.stack, click.pos, steps)?;
        }
        Some(InteractionResult::SuccessServer)
    }

    /// Ends on the client the clicks the server takes above.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let sneaks = host.player(event.player)?.is_secondary_use_active(&*host)?;
        let level = host.level(host.dimension())?;
        plain_block(&*host, level, event.pos)?;
        (sneaks || picked(event.stack).is_some()).then_some(InteractionResult::Success)
    }
}

/// The state the wand remembers, as text.
fn picked(wand: &ItemStack) -> Option<String> {
    bridge::custom_data(wand).remove(PICKED)
}

/// The block there, unless it has a block entity.
fn plain_block(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockState> {
    let state = level.block_state(host, pos)?;
    let has_entity = host.block_states().has_block_entity(state)?;
    (!has_entity && host.block_entity(level, pos).is_none()).then_some(state)
}

/// A state as the rules read it.
fn describe(host: &dyn Host, state: BlockState) -> Option<String> {
    let nbt = host.block_state_nbt(state)?;
    let mut properties = Vec::new();
    if let Some(Tag::Compound(listed)) = nbt.get(&"Properties".into()) {
        for (key, value) in listed {
            if let Tag::String(value) = value {
                properties.push((key.to_string().ok()?, value.to_string().ok()?));
            }
        }
    }
    Some(swaps::describe(&state.block().id(host), properties))
}

fn remember(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    wand: &ItemStack,
    pos: [i32; 3],
) -> Option<()> {
    let state = plain_block(&*host, level, pos)?;
    let state = describe(&*host, state)?;
    let slot = u32::try_from(player.selected_slot(&*host)?).ok()?;
    let mut wand = wand.clone();
    let data = HashMap::from([(PICKED.to_string(), state)]);
    bridge::set_custom_data(&mut wand, &data, None);
    if let Err(error) = player.set_inventory_slot(host, slot, Some(wand)) {
        log::error!("a trade wand did not remember its block: {error:?}");
    }
    Some(())
}

/// Queues the block at `pos` and what it spreads to. `None`: the click is not the wand's.
fn trade(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    wand: &ItemStack,
    pos: [i32; 3],
    steps: u32,
) -> Option<()> {
    let to = picked(wand)?;
    let state = plain_block(&*host, level, pos)?;
    let breakable = host.block_states().destroy_speed(state)? >= 0.0;
    let swap = Swap {
        pos,
        from: swaps::kind(&describe(&*host, state)?),
        to,
        steps,
        player: player.uuid(),
        slot: u32::try_from(player.selected_slot(&*host)?).ok()?,
    };
    absent().0.remove(&swap.player);
    if breakable
        && may_change(&*host, player, pos)
        && queues().add(host.dimension(), swap)
        && let Some(at) = player.entity().position(&*host)
    {
        let (sound, volume, pitch) = TRADE_SOUND;
        level.play_sound(host, sound, at, SoundSource::Players, volume, pitch);
    }
    Some(())
}

/// Spawn protection, the world border and adventure mode.
fn may_change(host: &dyn Host, player: PlayerRef, pos: [i32; 3]) -> bool {
    player.may_interact(host, pos) == Some(true) && player.may_build(host) == Some(true)
}

fn held_trade_wand(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    let living = host.living(player.entity())?;
    let held = living.equipment(host, EquipmentSlot::MainHand)?;
    (held.item().id(host) == ChargedWand::EqualTrade.id()).then_some(held)
}

/// `break_block`: the trade wand swaps the struck block and never breaks one. True to cancel.
pub fn breaks(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) -> bool {
    let Some(player) = host.acting_player() else {
        return false;
    };
    let Some(wand) = held_trade_wand(&*host, player) else {
        return false;
    };
    if let Some(level) = host.level(host.dimension()) {
        trade(host, level, player, &wand, event.pos, 0);
    }
    true
}

/// `player_break_speed`, on both sides: the wand gets through anything at once.
pub fn break_speed(host: &HostSide<'_>, event: &mut PlayerBreakSpeedEvent) {
    if holds_wand(host, event.player) {
        event.new_speed = swaps::DIG_SPEED;
    }
}

/// `player_harvest_check`, on both sides.
pub fn harvests(host: &HostSide<'_>, event: &mut PlayerHarvestCheckEvent) {
    if holds_wand(host, event.player) {
        event.can_harvest = true;
    }
}

fn holds_wand(host: &HostSide<'_>, player: u32) -> bool {
    let host: &dyn Host = match host {
        HostSide::Client(host) => &**host,
        HostSide::Server(host) => &**host,
    };
    let player = host
        .entity(player)
        .and_then(|entity| host.living(entity))
        .and_then(|living| living.player(host));
    player.is_some_and(|player| held_trade_wand(host, player).is_some())
}

/// The players that the part of the level with their swaps does not have, and since when.
#[derive(Default)]
struct Absent(HashMap<u128, Instant>);

impl Absent {
    /// How long a swap waits for a player who went to another part of the level, or left.
    const WAIT: Duration = Duration::from_secs(10);

    /// Whether a swap of `player` still waits, who is `present` in this part or not.
    fn waits(&mut self, player: u128, present: bool, now: Instant) -> bool {
        if present {
            self.0.remove(&player);
            return false;
        }
        let since = *self.0.entry(player).or_insert(now);
        now.saturating_duration_since(since) <= Self::WAIT
    }
}

/// Takes a dimension's swaps that are `here`; the others stay for the parts of the level that hold them.
fn take_here(
    queues: &mut SwapQueues,
    dimension: &str,
    mut here: impl FnMut(&Swap) -> bool,
) -> VecDeque<Swap> {
    let all = queues.take(dimension).unwrap_or_default();
    let (held, away) = all.into_iter().partition(|swap| here(swap));
    queues.put_back(dimension, away);
    held
}

/// The level tick: one swap in the part of this dimension that the host holds. The others wait for theirs, and
/// for their player: the original finds the player anywhere.
pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    let mut queue = take_here(&mut queues(), dimension, |swap| {
        let present = host.player(swap.player).is_some();
        level.is_loaded(&*host, swap.pos) && !absent().waits(swap.player, present, Instant::now())
    });
    if queue.is_empty() {
        return;
    }
    swaps::tick(&mut queue, &mut Ground { host, level });
    queues().put_back(dimension, queue);
}

struct Ground<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
}

impl swaps::Ground for Ground<'_> {
    fn kind(&mut self, pos: [i32; 3]) -> Option<String> {
        let host = &*self.host;
        if !self.level.is_loaded(host, pos) {
            return None;
        }
        let state = self.level.block_state(host, pos)?;
        Some(swaps::kind(&describe(host, state)?))
    }

    fn exposed(&mut self, pos: [i32; 3]) -> bool {
        let host = &*self.host;
        let sides = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ];
        sides.into_iter().any(|side| {
            let beside = std::array::from_fn(|axis| pos[axis] + side[axis]);
            let state = self.level.block_state(host, beside);
            let covers = state.and_then(|state| host.block_states().is_redstone_conductor(state));
            covers != Some(true)
        })
    }

    fn swap(&mut self, swap: &Swap) -> bool {
        swap_one(self.host, self.level, swap).is_some()
    }
}

fn place(player: PlayerRef, slot: u32) -> ItemPlace {
    ItemPlace::PlayerSlot {
        player: player.uuid(),
        slot: slot.cast_signed(),
    }
}

/// Does one swap; `None` with nothing changed when something it needs is missing.
fn swap_one(host: &mut dyn ServerHost, level: LevelRef, swap: &Swap) -> Option<()> {
    let player = host.player(swap.player)?;
    let wand = place(player, swap.slot).stack(host)?;
    if wand.item().id(&*host) != ChargedWand::EqualTrade.id()
        || !may_change(&*host, player, swap.pos)
    {
        return None;
    }
    let paid = payment(host, player, &swap.to)?;
    let old = level.block_state(&*host, swap.pos)?;
    let new = host.block_state_id(&swap.to)?;
    let new = level
        .update_from_neighbour_shapes_typed(host, swap.pos, new)
        .ok()?;
    // Air: the remembered block cannot stand there.
    if host.block_states().is_air(new)? {
        return None;
    }
    let tool = fortunate(&wand, enchants(&wand).treasure);
    let by = player.entity();
    let drops = match level.block_drops(host, swap.pos, Some(&tool), Some(by)) {
        Ok(drops) => drops.unwrap_or_default(),
        Err(error) => {
            log::error!("no drops for the swap at {:?}: {error:?}", swap.pos);
            return None;
        }
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if level.set_block(host, swap.pos, new, flags) != Ok(true) {
        return None;
    }
    take_one(host, player, paid);
    for stack in drops {
        hand_over(host, level, player, swap.pos, stack);
    }
    wear_slot(host, player, swap.slot, swaps::WEAR);
    net_effects::block_sparkle(host, by, swap.pos, swaps::SPARKLES, net_effects::SPARKLES);
    if let Err(error) = level.block_break_effect(host, swap.pos, old) {
        log::error!("no break effect at {:?}: {error:?}", swap.pos);
    }
    Some(())
}

/// The first slot with the remembered block's own item, whatever way the block is turned.
fn payment(host: &mut dyn ServerHost, player: PlayerRef, to: &str) -> Option<u32> {
    if !swaps::one_item_pays(to) {
        return None;
    }
    (0..SLOTS).find(|slot| {
        let stack = place(player, *slot).stack(host);
        stack.is_some_and(|stack| stack.item().id(&*host) == swaps::id(to))
    })
}

fn take_one(host: &mut dyn ServerHost, player: PlayerRef, slot: u32) {
    let Some(stack) = place(player, slot).stack(host) else {
        return;
    };
    if let Err(error) = player.set_inventory_slot(host, slot, stack.shrink(1)) {
        log::error!("a swap was not paid from slot {slot}: {error:?}");
    }
}

/// The wand with its Wand Fortune as the game's Fortune, for the drops.
fn fortunate(wand: &ItemStack, level: u32) -> ItemStack {
    let mut tool = wand.clone();
    if level > 0 {
        let mut levels = Compound::default();
        levels.insert(FORTUNE.into(), Tag::Int(level.cast_signed()));
        let patch = [("minecraft:enchantments".into(), Tag::Compound(levels))].into();
        if let Err(error) = tool.apply_components(&patch) {
            log::error!("a wand took no fortune: {error:?}");
        }
    }
    tool
}

/// Into the player's inventory as far as there is room; the rest falls where the block was.
fn hand_over(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    pos: [i32; 3],
    stack: ItemStack,
) {
    let count = stack.count();
    let fits = room(&*host, player, &stack).min(count);
    let part = |count: u32| {
        let mut part = stack.clone();
        (count > 0 && part.set_count(count).is_ok()).then_some(part)
    };
    if let Some(given) = part(fits)
        && let Err(error) = player.give_stack(host, given)
    {
        log::error!("a swapped block's drop was lost: {error:?}");
    }
    if let Some(left) = part(count - fits)
        && let Err(error) = level.pop_resource(host, pos, left)
    {
        log::error!("a swapped block's drop at {pos:?} was lost: {error:?}");
    }
}

/// How many more of these the main inventory holds.
fn room(host: &dyn Host, player: PlayerRef, stack: &ItemStack) -> u32 {
    let Some(slots) = player.inventory_slots(host) else {
        return 0;
    };
    let max = host.max_stack_size(stack.item()).unwrap_or(1);
    let components = |s: &ItemStack| s.components().map(|c| c.as_nbt().clone());
    let wanted = components(stack);
    let mut free = SLOTS;
    let mut room = 0;
    for (_, held) in slots.iter().filter(|(slot, _)| *slot < SLOTS) {
        free -= 1;
        if held.item() == stack.item() && components(held) == wanted {
            room += max.saturating_sub(held.count());
        }
    }
    room + free * max
}

pub fn layers(event: &mut RegisterGuiLayersEvent<'_>) {
    event.layers.push(GuiLayer {
        id: TRADE_LAYER.into(),
        placement: GuiLayerPlacement::AboveAll,
    });
}

/// The remembered block over the wand's hotbar slot.
pub fn draw_layer(host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
    if event.layer == TRADE_LAYER && host.current_screen().is_none() {
        draw_picked(host, event.draw);
    }
}

fn draw_picked(host: &dyn ClientHost, draw: &mut dyn DrawContext) -> Option<()> {
    let player = host.local_player()?;
    let state = picked(&held_trade_wand(host, player)?)?;
    let block = host.block_state_id(&state)?.block();
    let slot = u8::try_from(player.selected_slot(host)?).ok()?;
    let creative = player.is_creative(host) == Some(true);
    let [x, y] = swaps::hud_place(draw.size(), slot, creative);
    let time = host.level(host.dimension())?.game_time(host).unwrap_or(0);
    let cell = swaps::hud_sparkle(time);
    draw.sprite(SHEET, cell, [x - 8.0, y - 8.0, 32.0, 32.0], None);
    let icon = ItemStack::new(host.block_item(block)?, 1)?;
    draw.item_stack(&icon, [x, y], 16.0);
    Some(())
}

/// Digs while it is held. The beam and the cracks are drawn elsewhere.
struct Excavation;

#[mod_api::horizon_part]
impl ItemPart for Excavation {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = PULL_TICKS;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = UseAnimation::Bow;
    }

    fn on_use_tick(&self, host: HostSide<'_>, event: &mut OnUseTickEvent<'_>) {
        if let HostSide::Server(host) = host
            && event.entity.is_none()
            && let Some(player) = host.acting_player()
        {
            dig(host, player, event.stack, event.remaining >= PULL_TICKS);
        }
    }

    /// Every end of a pull: let go, run out, or another slot chosen.
    fn on_stop_using(&self, host: HostSide<'_>, event: &mut OnStopUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().filter(|_| event.entity.is_none()) else {
            return;
        };
        if event.time_left <= 0 {
            digs().run_out(player.uuid());
            return;
        }
        let owed = digs().let_go(player.uuid());
        if let Some((slot, mined)) = owed {
            charge_dug(host, player, slot, mined);
        }
    }
}

/// One held tick.
fn dig(host: &mut dyn ServerHost, player: PlayerRef, wand: &ItemStack, first: bool) -> Option<()> {
    let (me, id) = (player.entity(), player.uuid());
    let slot = excavation_slot(&*host, player)?;
    let owed = digs().hold(id, slot, first);
    if owed > 0 {
        charge_dug(host, player, slot, owed);
    }
    let level = me.level(&*host)?;
    let hit = look_hit(&*host, level, player);
    let now = level.game_time(&*host)?;
    let rumbles = digs().rumbles(id, hit.is_some(), now);
    if let Some(hit) = hit.filter(|_| rumbles) {
        let (sound, volume, pitch) = DIG_SOUND;
        let source = SoundSource::Players;
        level.play_sound(host, sound, hit.location, source, volume, pitch);
    }
    let enchants = enchants(wand);
    let aim = hit.and_then(|hit| aim_at(host, level, player, hit.block, enchants.potency));
    let goes = digs().dig(id, aim);
    let pos = aim.filter(|_| goes)?.pos;
    let tool = fortunate(wand, enchants.treasure);
    // Drops whatever the tool, and shows and sounds the breaking.
    match level.destroy_block(host, pos, true, Some(&tool), false) {
        Ok(broken) => broken?,
        Err(error) => {
            log::error!("the block at {pos:?} was not dug: {error:?}");
            return None;
        }
    };
    let mined = digs().mined(id);
    if ChargedWand::Excavation.pull_ends(mined, wand.damage()) {
        host.living(me)?.release_using_item(host);
    }
    Some(())
}

/// The slot of the wand in use: the main hand's comes first.
fn excavation_slot(host: &dyn Host, player: PlayerRef) -> Option<i32> {
    let living = host.living(player.entity())?;
    let held = living.equipment(host, EquipmentSlot::MainHand);
    if held.is_some_and(|held| held.item().id(host) == ChargedWand::Excavation.id()) {
        i32::try_from(player.selected_slot(host)?).ok()
    } else {
        Some(OFF_HAND)
    }
}

/// The first solid block on the look line (`Utils#getTargetBlock`): 10 blocks for every wand.
pub(super) fn block_hit(
    host: &dyn Host,
    level: LevelRef,
    eyes: [f64; 3],
    look: [f64; 3],
) -> Option<ClipHit> {
    let end = std::array::from_fn(|axis| eyes[axis] + look[axis] * digging::RANGE);
    let hit = level.clip(host, eyes, end, ClipBlock::Collider, ClipFluid::None)?;
    (!hit.miss && !hit.world_border).then_some(hit)
}

pub(super) fn look_hit(host: &dyn Host, level: LevelRef, player: PlayerRef) -> Option<ClipHit> {
    let me = player.entity();
    block_hit(host, level, me.eye_position(host)?, me.view_vector(host)?)
}

/// What the Wand of Excavation has to do at `pos`, for the digging and for the cracks.
pub(super) fn aim_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    pos: [i32; 3],
    potency: u32,
) -> Option<Aim> {
    let state = level.block_state(&*host, pos)?;
    let hardness = host.block_states().destroy_speed(state)?;
    let needed = if may_change(&*host, player, pos) {
        let share = player.destroy_progress(host, level, pos, state)?;
        digging::needed(hardness, share)
    } else {
        None
    };
    let block = state.block();
    let in_tag = |tag: &str| host.block_in_tag(block, tag) == Some(true);
    let speed = digging::speed(&block.id(&*host), in_tag, potency);
    Some(Aim { pos, needed, speed })
}

/// Wears the wand in `slot` for the blocks it dug. Without a wand there, the next pull is charged.
fn charge_dug(host: &mut dyn ServerHost, player: PlayerRef, slot: i32, mined: i32) {
    let id = player.uuid();
    let held = ItemPlace::PlayerSlot { player: id, slot }.stack(host);
    let wand = ChargedWand::Excavation;
    let Some(held) = held.filter(|held| held.item().id(&*host) == wand.id()) else {
        digs().owe(id, mined);
        return;
    };
    let amount = wand.pull_wear(mined, held.damage());
    let selected = player.selected_slot(&*host);
    if slot == OFF_HAND {
        wear(host, player, EquipmentSlot::OffHand, amount);
    } else if selected.is_some_and(|selected| i32::try_from(selected) == Ok(slot)) {
        wear(host, player, EquipmentSlot::MainHand, amount);
    } else {
        wear_slot(host, player, slot.cast_unsigned(), amount);
    }
}

struct PortableHole;

#[mod_api::horizon_part]
impl ItemPart for PortableHole {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        // The original has no off hand.
        if click.hand != Hand::Main {
            return None;
        }
        let side = Side::ALL
            .into_iter()
            .find(|side| side.offset() == click.hit.face)?;
        let player = host.player(click.player)?;
        let slot = i32::try_from(player.selected_slot(&*host)?).ok()?;
        let mut world = HoleClick {
            game: Game::new(host)?,
            player,
            place: ItemPlace::PlayerSlot {
                player: click.player,
                slot,
            },
        };
        // The clicked block is gone then, so its own use must not follow: `Fail` ends the click, and as in the
        // original no arm swings.
        hole_rules::click(&mut world, click.pos, side).then_some(InteractionResult::Fail)
    }

    /// Recharges from the aura, for a creative player too.
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !(0..SLOTS.cast_signed()).contains(&event.slot) && event.slot != OFF_HAND {
            return;
        }
        let Some(wear) = hole_rules::recharged(event.stack.damage()) else {
            return;
        };
        let Some(player) = host.acting_player() else {
            return;
        };
        let Some(at) = player.entity().position(&*host) else {
            return;
        };
        if aura::draw_vis(host, at, hole_rules::REGEN_VIS, true) {
            let place = ItemPlace::PlayerSlot {
                player: player.uuid(),
                slot: event.slot,
            };
            set_hole_wear(host, &place, wear);
        }
    }

    /// `setNoRepair`: two worn ones do not make a better one, in the crafting grid or the grindstone.
    fn is_combine_repairable(&self, _: &dyn LoopContext, event: &mut IsCombineRepairableEvent<'_>) {
        event.repairable = false;
    }

    fn can_grindstone_repair(&self, _: &dyn LoopContext, event: &mut CanGrindstoneRepairEvent<'_>) {
        event.can_repair = false;
    }

    /// One that only recharged stays up in the hand.
    fn should_cause_reequip_animation(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationEvent<'_>,
    ) {
        let same = event
            .old
            .is_some_and(|old| old.item() == event.stack.item());
        if same && !event.slot_changed {
            event.reequip = false;
        }
    }
}

/// A click with the Portable Hole in `place`.
struct HoleClick<'a> {
    game: Game<'a>,
    player: PlayerRef,
    place: ItemPlace,
}

impl Clicked for HoleClick<'_> {
    fn ground(&mut self, pos: [i32; 3]) -> Option<hole_rules::Ground> {
        holes::ground(&self.game, pos)
    }

    fn wear(&mut self) -> Option<u32> {
        let stack = self.place.stack(self.game.host)?;
        (stack.item().id(&*self.game.host) == hole_rules::ITEM).then(|| stack.damage())
    }

    /// Creative players need the charge but keep it (`ItemStack.damageItem`).
    fn set_wear(&mut self, wear: u32) -> bool {
        self.player.is_creative(&*self.game.host) == Some(true)
            || set_hole_wear(self.game.host, &self.place, wear)
    }

    fn tell_too_little(&mut self) {
        let text = Text::literal(hole_rules::TOO_LITTLE);
        if let Err(error) = self.player.tell(self.game.host, text) {
            log::error!("the portable hole's refusal was not told: {error:?}");
        }
    }

    fn open(&mut self, pos: [i32; 3], hole: &Hole) -> bool {
        holes::create_hole(&mut self.game, pos, hole)
    }

    fn sound(&mut self, pos: [i32; 3]) {
        let at = pos.map(|part| f64::from(part) + 0.5);
        let source = SoundSource::Players;
        let level = self.game.level;
        level.play_sound(self.game.host, hole_rules::SOUND, at, source, 1.0, 1.0);
    }
}

/// Empty is not broken: this never uses the item up.
fn set_hole_wear(host: &mut dyn ServerHost, place: &ItemPlace, wear: u32) -> bool {
    let done = host.transaction(|host, tx| {
        let edited = place.edit(host, tx, |stack| stack.set_damage(wear));
        if edited { Ok(()) } else { Err(()) }
    });
    if done.is_err() {
        log::error!("the portable hole's wear was not written");
    }
    done.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `WorldTicker.java:178`, `ItemWandExcavation.java:102-104` (every 1200 ms).
    #[test]
    fn the_wands_sound_as_in_the_original() {
        assert_eq!(TRADE_SOUND, ("thaumrust_3:wand", 0.25, 1.0));
        assert_eq!(DIG_SOUND, ("thaumrust_3:rumble", 0.3, 1.0));
        assert_eq!(digging::SOUND_TICKS * 50, 1200);
        let sounds = include_str!("../../../../content/assets/thaumrust_3/sounds.json");
        let sounds: serde_json::Value = serde_json::from_str(sounds).unwrap();
        for (sound, ..) in [TRADE_SOUND, DIG_SOUND] {
            let (_, name) = sound.split_once(':').unwrap();
            assert!(sounds.get(name).is_some(), "{sound}");
        }
    }

    #[test]
    fn each_part_of_a_level_takes_its_own_swaps() {
        let swap = |x| Swap {
            pos: [x, 64, 0],
            from: "minecraft:stone[]".into(),
            to: "minecraft:oak_planks".into(),
            steps: 1,
            player: 7,
            slot: 0,
        };
        let mut queues = SwapQueues::default();
        for x in [-20, 1, -30, 2] {
            assert!(queues.add("split", swap(x)));
        }
        assert!(take_here(&mut queues, "other", |_| true).is_empty());
        let mut east = take_here(&mut queues, "split", |swap| swap.pos[0] >= 0);
        assert_eq!(east, [swap(1), swap(2)]);
        // The other part ticks while the first still works on its own.
        let west = take_here(&mut queues, "split", |swap| swap.pos[0] < 0);
        assert_eq!(west, [swap(-20), swap(-30)]);
        queues.put_back("split", west);
        east.pop_front();
        queues.put_back("split", east);
        let left = take_here(&mut queues, "split", |_| true);
        assert_eq!(left, [swap(2), swap(-20), swap(-30)]);
    }

    #[test]
    fn a_swap_waits_for_a_player_in_another_part_but_not_for_ever() {
        let start = Instant::now();
        let mut absent = Absent::default();
        assert!(!absent.waits(7, true, start));
        assert!(absent.waits(7, false, start));
        assert!(absent.waits(7, false, start + Absent::WAIT));
        // Back in this part: the swap is done, and the next absence counts anew.
        let late = start + Absent::WAIT * 2;
        assert!(!absent.waits(7, true, late));
        assert!(absent.waits(7, false, late));
        assert!(!absent.waits(7, false, late + Absent::WAIT * 2));
        assert!(absent.waits(8, false, late + Absent::WAIT * 2));
    }
}
