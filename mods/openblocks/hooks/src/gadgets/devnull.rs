use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::gadgets::devnull::{
    Clicked, cell, depth, fits, is_placed, joins_beside, joins_clicked, overflows, pickup_pitch,
};
use rekkit_hooks::game::Game;

use crate::simple::ropeladder::{ROPE, hang};

pub const DEVNULL: &str = "openblocks:devnull";
const CONTAINER: &str = "minecraft:container";
const STAND_IN: u128 = 0x6f70_656e_626c_4f63_8b73_6465_766e_756c;

static OVERFLOWED: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Mutex::default);

fn overflowed() -> MutexGuard<'static, HashSet<u128>> {
    OVERFLOWED.lock().unwrap_or_else(PoisonError::into_inner)
}

static ENDED: LazyLock<Mutex<HashMap<u128, i64>>> = LazyLock::new(Mutex::default);
const FOLLOWS: i64 = 2;

fn ended() -> MutexGuard<'static, HashMap<u128, i64>> {
    ENDED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn end(host: &dyn ServerHost, uuid: u128) -> Option<()> {
    let player = host.player(uuid)?;
    if player.may_build(host) == Some(false) {
        let now = player.level(host)?.game_time(host)?;
        ended().insert(uuid, now);
    }
    None
}

fn was_ended(host: &dyn ServerHost, uuid: u128) -> bool {
    let Some(then) = ended().remove(&uuid) else {
        return false;
    };
    let now = || host.player(uuid)?.level(host)?.game_time(host);
    now().is_some_and(|now| (then..=then + FOLLOWS).contains(&now))
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let devnull = r.item_key(DEVNULL);
    r.item_container(&devnull, |_: &dyn Host| Some(1));
    r.item_part(devnull, DevNull);
}

pub fn inside(host: &dyn Host, stack: &ItemStack) -> Option<Option<ItemStack>> {
    if stack.item().id(host) != DEVNULL {
        return None;
    }
    Some(contents(host, stack))
}

fn contents(host: &dyn Host, stack: &ItemStack) -> Option<ItemStack> {
    let Tag::List(slots) = stack.components()?.as_nbt().get(&CONTAINER.into())? else {
        return None;
    };
    let Tag::Compound(first) = slots.first()? else {
        return None;
    };
    match first.get(&"item".into())? {
        Tag::Compound(item) => ItemStack::from_nbt(host, item),
        _ => None,
    }
}

pub fn block_inside(host: &dyn Host, stack: &ItemStack) -> Option<(BlockKey, ItemStack)> {
    let held = inside(host, stack)??;
    let block = host.item_block(held.item())?;
    is_placed(block.id(host).as_ref()).then_some((block, held))
}

pub fn may_hold(host: &dyn Host, stack: &ItemStack) -> bool {
    fits(depth(stack.clone(), |stack| inside(host, stack)))
}

pub fn filled(host: &dyn Host, player: u128, stack: &ItemStack) {
    if overflows(depth(stack.clone(), |stack| inside(host, stack))) {
        overflowed().insert(player);
    }
}

struct DevNull;

#[mod_api::horizon_part]
impl ItemPart for DevNull {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host
            && !was_ended(host, event.player)
        {
            open(host, event.player, event.hand);
        }
        Some(InteractionResult::Consume)
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let at = Aim {
            player: click.player,
            pos: click.pos,
            face: click.hit.face,
            point: click.hit.point,
        };
        let Some((block, held)) = block_inside(&*host, event.stack) else {
            end(host, at.player);
            return None;
        };
        let mut game = Game::new(host)?;
        if placement(&mut game, &at, block, &held).is_some() {
            return None;
        }
        end(host, at.player);
        Some(InteractionResult::SuccessServer)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(host) => {
                let builds = host.player(event.player)?.may_build(&*host);
                return Some(match builds {
                    Some(false) => InteractionResult::Pass,
                    _ => InteractionResult::Success,
                });
            }
        };
        if let Some((block, held)) = block_inside(&*host, event.stack) {
            let at = Aim {
                player: event.player,
                pos: event.pos,
                face: event.face,
                point: event.hit.point,
            };
            if !may_edit(host, &at, &held) {
                return Some(InteractionResult::Pass);
            }
            place(host, &at, event.hand, block, held);
        }
        end(host, event.player);
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, _: &mut InventoryTickEvent<'_>) {
        if overflowed().is_empty() {
            return;
        }
        award(host);
    }
}

fn award(host: &mut dyn ServerHost) -> Option<()> {
    let player = host.acting_player()?;
    let uuid = player.entity().uuid(host)?;
    if overflowed().remove(&uuid) {
        let id = Identifier::parse("openblocks:stack_overflow").ok()?;
        player.award_advancement(host, &id, None);
    }
    None
}

fn sneaks(host: &dyn ServerHost, uuid: u128) -> bool {
    host.player(uuid)
        .and_then(|player| player.entity().is_shift_key_down(host))
        == Some(true)
}

fn may_edit(host: &dyn ServerHost, aim: &Aim, stack: &ItemStack) -> bool {
    let beside = std::array::from_fn(|i| aim.pos[i] + aim.face[i]);
    let may = || {
        let (_, face) = faces(aim.face)?;
        host.player(aim.player)?
            .may_use_item_at(host, beside, face, stack)
    };
    may() == Some(true)
}

fn open(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
    let player = host.player(uuid)?;
    if settings().devnull.sneak_click_to_gui && !sneaks(host, uuid) {
        return None;
    }
    let mut menus = host.menu_keys().into_iter();
    let menu = menus.find(|&key| key.id(host) == DEVNULL)?;
    let title = Text::translate("item.openblocks.devnull", Vec::new());
    let first = MenuReplace::CloseFirst;
    let window = player.open_mod_menu(host, menu, title, Vec::new(), None, first);
    let window = window.ok().flatten()?;
    let slot = MenuSlotPlace::HeldItem { hand, slot: 0 };
    if let Err(error) = player.back_mod_menu_slots(host, window, vec![slot]) {
        log::error!("{DEVNULL} did not open: {error:?}");
        host.close_menu(uuid);
    }
    None
}

#[derive(Clone, Copy)]
struct Aim {
    player: u128,
    pos: [i32; 3],
    face: [i32; 3],
    point: [f64; 3],
}

fn placement(
    game: &mut Game,
    aim: &Aim,
    block: BlockKey,
    held: &ItemStack,
) -> Option<([i32; 3], BlockState)> {
    let level = game.level;
    let player = game.host.player(aim.player)?;
    let states = game.host.block_states();
    let old = level.block_state(&*game.host, aim.pos)?;
    let layers = game.native_block_property(aim.pos, "layers");
    if layers.as_deref() == Some("8") {
        return None;
    }
    if let Some(joined) = joined(game, aim, block) {
        let (pos, state) = joined;
        return has_room(game, pos, state).then_some(joined);
    }
    let clicked = match layers.as_deref() {
        Some("1") => Clicked::Snow,
        _ if states.replaceable(old) == Some(true) => Clicked::Replaceable,
        _ => Clicked::Other,
    };
    let (pos, face) = cell(aim.pos, aim.face, clicked);
    let there = level.block_state(&*game.host, pos)?;
    if clicked == Clicked::Other && states.replaceable(there) != Some(true) {
        return None;
    }
    let (side, _) = faces(face)?;
    let [x, y, z] = pos;
    let mut context = PlacementContext::new(BlockPos { x, y, z }, side, Some(held.item()));
    let [x, y, z] = aim.pos;
    context.hit_pos = BlockPos { x, y, z };
    context.hit = aim.point;
    context.replace_clicked = pos == aim.pos;
    let [yaw, pitch] = player.entity().rotation(&*game.host)?;
    let sneaking = player.entity().is_shift_key_down(&*game.host) == Some(true);
    context.set_source(PlacementSource::Player {
        yaw,
        pitch,
        sneaking,
    });
    let state = level
        .state_for_placement(game.host, block, &context)
        .ok()??;
    has_room(game, pos, state).then_some((pos, state))
}

fn has_room(game: &Game, pos: [i32; 3], state: BlockState) -> bool {
    let host = &*game.host;
    game.level.can_survive(host, pos, state) == Ok(true)
        && game.level.is_unobstructed(host, pos, state) == Ok(true)
}

fn joined(game: &Game, aim: &Aim, block: BlockKey) -> Option<([i32; 3], BlockState)> {
    let host = &*game.host;
    let states = host.block_states();
    let half = |pos| {
        let state = game.level.block_state(host, pos)?;
        let half = state.property(&states, "type").ok()??;
        (state.block() == block).then_some((state, half))
    };
    let clicked = half(aim.pos).filter(|(_, half)| joins_clicked(aim.face, half));
    let (pos, state) = if let Some((state, _)) = clicked {
        (aim.pos, state)
    } else {
        let beside = std::array::from_fn(|i| aim.pos[i] + aim.face[i]);
        let (state, _) = half(beside).filter(|(_, half)| joins_beside(half))?;
        (beside, state)
    };
    let double = state.with(&states, "type", "double").ok()?;
    let dry = double.with(&states, "waterlogged", "false");
    Some((pos, dry.unwrap_or(double)))
}

fn faces(face: [i32; 3]) -> Option<(Direction, BlockFace)> {
    Some(match face {
        [0, -1, 0] => (Direction::Down, BlockFace::Down),
        [0, 1, 0] => (Direction::Up, BlockFace::Up),
        [0, 0, -1] => (Direction::North, BlockFace::North),
        [0, 0, 1] => (Direction::South, BlockFace::South),
        [-1, 0, 0] => (Direction::West, BlockFace::West),
        [1, 0, 0] => (Direction::East, BlockFace::East),
        _ => return None,
    })
}

fn place(
    host: &mut dyn ServerHost,
    aim: &Aim,
    hand: Hand,
    block: BlockKey,
    held: ItemStack,
) -> Option<()> {
    let mut game = Game::new(host)?;
    let (pos, state) = placement(&mut game, aim, block, &held)?;
    let plain = held
        .components()
        .is_none_or(|patch| patch.as_nbt().is_empty());
    if !plain {
        let dimension = game.level.dimension().id(&*game.host)?;
        waiting().push(Waiting {
            dimension,
            aim: *aim,
            hand,
            held,
        });
        return None;
    }
    let level = game.level;
    let (_, face) = faces(aim.face)?;
    let player = game.host.player(aim.player)?;
    let placed = player.may_interact(&*game.host, pos) == Some(true)
        && player.place_canceled(game.host, pos, face, state) == Some(false)
        && player
            .place_block(game.host, level, pos, state, true)
            .is_ok();
    if !placed {
        return None;
    }
    let below = if block.id(&*game.host) == ROPE {
        hang(&mut game, pos, state, held.count(), Some(player))
    } else {
        0
    };
    take_out(&mut game, aim.player, hand, 1 + below);
    if let Some(sound) = game.host.block_states().sound(state) {
        let middle = pos.map(|at| f64::from(at) + 0.5);
        let (volume, pitch) = ((sound.volume + 1.0) / 2.0, sound.pitch * 0.8);
        game.play_sound(&sound.place, middle, volume, pitch);
    }
    None
}

struct Waiting {
    dimension: String,
    aim: Aim,
    hand: Hand,
    held: ItemStack,
}

static WAITING: Mutex<Vec<Waiting>> = Mutex::new(Vec::new());

fn waiting() -> MutexGuard<'static, Vec<Waiting>> {
    WAITING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if waiting().is_empty() {
        return;
    }
    let mut game = Game::at(host, level);
    let Some(dimension) = level.dimension().id(&*game.host) else {
        return;
    };
    let now: Vec<_> = waiting()
        .extract_if(.., |click| click.dimension == dimension)
        .collect();
    for click in now {
        place_carrying(&mut game, &click);
    }
}

pub fn stopped() {
    waiting().clear();
    overflowed().clear();
    ended().clear();
}

fn place_carrying(game: &mut Game, click: &Waiting) -> Option<()> {
    let aim = &click.aim;
    let level = game.level;
    let player = game.host.player(aim.player)?;
    let living = game.host.living(player.entity())?;
    let hand = living.hand_item(&*game.host, click.hand)?;
    let (block, held) = block_inside(&*game.host, &hand)?;
    if player.level(&*game.host)? != level
        || held != click.held
        || !may_edit(&*game.host, aim, &held)
    {
        return None;
    }
    let (pos, state) = placement(game, aim, block, &held)?;
    if player.may_interact(&*game.host, pos) != Some(true) {
        return None;
    }
    let (_, face) = faces(aim.face)?;
    if player.place_canceled(game.host, pos, face, state) != Some(false) {
        return None;
    }
    let one = held.clone().split(1).taken?;
    let used = use_as_player(game, player, aim, one);
    if level.block(&*game.host, pos) != Some(block) {
        log::warn!(
            "{DEVNULL}: {} was not placed: {used:?}",
            block.id(&*game.host)
        );
        return None;
    }
    take_out(game, aim.player, click.hand, 1);
    if level.block_state(&*game.host, pos) != Some(state) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(game.host, pos, state, flags);
    }
    None
}

fn use_as_player(
    game: &mut Game,
    player: PlayerRef,
    aim: &Aim,
    one: ItemStack,
) -> Option<Result<ActionOutcome, ActionRefused>> {
    let entity = player.entity();
    let eye = entity.eye_position(&*game.host)?;
    let [yaw, pitch] = entity.rotation(&*game.host)?;
    let action = PlayerAction::UseOn {
        hand: Hand::Main,
        pos: aim.pos,
        hit: BlockHit::new(aim.point, aim.face, false),
    };
    let setup = PlayerActionSetup::new(Some(one), eye, yaw, pitch, true);
    let stand_in = game
        .host
        .fake_player(game.level, STAND_IN, "[OpenBlocks]")?;
    let done = stand_in.perform_action_scoped(game.host, action, setup);
    stand_in.remove_fake(game.host);
    Some(done.map(|done| done.outcome))
}

fn take_out(game: &mut Game, player: u128, hand: Hand, used: u32) {
    let null = ItemPlace::PlayerHand { player, hand };
    let taken = game.host.transaction(|host, tx| {
        let done = null.edit(host, tx, |null| take_some(null, used));
        if done { Ok(()) } else { Err(()) }
    });
    if taken.is_err() {
        log::error!("{DEVNULL}: a placed block was not taken out");
    }
}

fn take_some(null: &mut ItemStack, used: u32) {
    let mut slots = match null
        .components()
        .map(|patch| patch.as_nbt().get(&CONTAINER.into()))
    {
        Some(Some(Tag::List(slots))) => slots.clone(),
        _ => return,
    };
    let Some(Tag::Compound(first)) = slots.first_mut() else {
        return;
    };
    let Some(Tag::Compound(item)) = first.get_mut(&"item".into()) else {
        return;
    };
    let count = match item.get(&"count".into()) {
        Some(&Tag::Int(count)) => count,
        _ => 1,
    };
    let left = count.saturating_sub_unsigned(used);
    if left > 0 {
        item.insert("count".into(), Tag::Int(left));
    } else {
        slots.clear();
    }
    let mut patch = Compound::default();
    patch.insert(CONTAINER.into(), Tag::List(slots));
    if let Err(error) = null.apply_components(&patch) {
        log::error!("{DEVNULL}: its contents could not be written: {error:?}");
    }
}

pub fn item_picked_up(host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) -> Option<()> {
    let player = host.player(event.player)?;
    if event.item.pickup_delay(&*host) != Some(0)
        || event
            .item
            .target(&*host)
            .is_some_and(|only| only != event.player)
    {
        return None;
    }
    let carried = player.inventory_slots(&*host)?;
    let mut nulls = carried
        .iter()
        .filter_map(|(slot, stack)| Some((*slot, inside(&*host, stack)??)))
        .peekable();
    nulls.peek()?;
    let lying = event.item.stack(&*host)?;
    let resource = ItemResource::of(&lying);
    let matching: Vec<_> = nulls
        .filter(|(_, held)| ItemResource::of(held) == resource)
        .filter_map(|(slot, _)| match slot {
            0..36 => i32::try_from(slot).ok(),
            40 => Some(-106),
            _ => None,
        })
        .collect();
    if matching.is_empty() {
        return None;
    }
    let mut left = lying.count();
    for slot in matching {
        if left == 0 {
            break;
        }
        let inside = ItemPlace::Nested {
            parent: Box::new(ItemPlace::PlayerSlot {
                player: event.player,
                slot,
            }),
            slot: 0,
        };
        let taken = host.transaction(|host, tx| -> Result<u32, ()> {
            Ok(inside.insert(host, tx, &resource, left))
        });
        left -= taken.unwrap_or(0).min(left);
    }
    event.item.entity().discard(host);
    *event.can_pickup = TriState::False;
    let at = player.entity().position(&*host)?;
    let level = host.level(host.dimension())?;
    let pop = "minecraft:entity.item.pickup";
    let drawn = level.with_random(host, |random| [random.next_float(), random.next_float()]);
    let pitch = pickup_pitch(drawn?);
    level.play_sound(host, pop, at, SoundSource::Players, 0.2, pitch);
    None
}
