use crate::{node, stack, wand};
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::aspect::{AspectList, shown_name};
use tc::focus::{FocusKind, FocusStack, upgrade};
use tc::wand::Wand;

pub mod bolt;
pub mod dig;
pub mod other;

const WAND: &str = "thaumrust_4:wand";
const NODE: &str = "thaumrust_4:aura_node";
const OFF_HAND: usize = 40;
const GREY: u32 = 0xFF_AAAAAA;
const USE_TICKS: i32 = 72_000;
const REACH: i32 = 60;
const STEP: f64 = 0.1;

#[derive(Clone, Copy)]
enum Hold {
    Node([i32; 3]),
    Stream,
    Dig,
}

static READY: Mutex<Option<HashMap<u128, u64>>> = Mutex::new(None);
static HOLD: Mutex<Option<HashMap<u128, Hold>>> = Mutex::new(None);

fn ready() -> MutexGuard<'static, Option<HashMap<u128, u64>>> {
    READY.lock().unwrap_or_else(PoisonError::into_inner)
}

fn holds() -> MutexGuard<'static, Option<HashMap<u128, Hold>>> {
    HOLD.lock().unwrap_or_else(PoisonError::into_inner)
}

fn hold(host: &mut dyn ServerHost, player: u128, hand: Hand, state: Hold) {
    if let Some(found) = host.player(player) {
        LivingRef::new(found.entity()).start_using_item(host, hand);
    }
    holds()
        .get_or_insert_with(HashMap::new)
        .insert(player, state);
}

pub fn stop(player: u128) {
    if let Some(map) = holds().as_mut() {
        map.remove(&player);
    }
    dig::stop(player);
}

fn id_of(kind: FocusKind) -> String {
    format!("thaumrust_4:{}", kind.id())
}

fn kind_of(item: &str) -> Option<FocusKind> {
    FocusKind::ALL.into_iter().find(|k| item == id_of(*k))
}

pub struct Use;

#[mod_api::horizon_part]
impl ItemPart for Use {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn on_stop_using(&self, host: HostSide, _: &mut OnStopUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        if let Some(player) = host.acting_player() {
            stop(player.uuid());
        }
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        use_wand(host, event)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(WAND);
    r.item_part(item, Use);
    bolt::register(r);
    other::register(r);
}

fn aim(game: &Game<'_>) -> Option<[i32; 3]> {
    let [eye, view] = game.sight()?;
    (1..=REACH)
        .map(|i| {
            let t = f64::from(i) * STEP;
            std::array::from_fn::<i32, 3, _>(|k| (eye[k] + view[k] * t).floor() as i32)
        })
        .find(|p| game.native_block(*p) != "minecraft:air")
        .filter(|p| game.native_block(*p) == NODE)
}

pub fn hold_tick(host: &mut dyn ServerHost, player: u128) {
    let Some(state) = holds().as_ref().and_then(|m| m.get(&player).copied()) else {
        return;
    };
    let (now, aimed) = {
        let Some(game) = Game::new(host).map(|g| g.with_player(player, None)) else {
            return;
        };
        (game.game_time() as u64, aim(&game))
    };
    match state {
        Hold::Node(pos) => {
            if aimed != Some(pos) {
                stop(player);
            } else if now % 5 == 0 {
                node::draw(host, player, pos);
            }
        }
        Hold::Stream => stream(host, player, now),
        Hold::Dig => {
            if !dig::tick(host, player) {
                stop(player);
            }
        }
    }
}

fn stream(host: &mut dyn ServerHost, player: u128, now: u64) {
    let Some(focus) = wand::held(host, player).and_then(|w| w.focus) else {
        stop(player);
        return;
    };
    {
        let mut times = ready();
        let times = times.get_or_insert_with(HashMap::new);
        if times.get(&player).is_some_and(|t| *t > now) {
            return;
        }
        times.insert(player, now + u64::from(focus.cooldown()));
    }
    if !wand::pay(host, player, &focus.total_cost()) {
        stop(player);
        return;
    }
    let Some(mut game) = Game::new(host).map(|g| g.with_player(player, None)) else {
        return;
    };
    bolt::cast(&mut game, &focus);
}

fn use_wand(host: &mut dyn ServerHost, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, None);
    if game.answered() {
        return None;
    }
    let mut wand: Wand = stack::read(event.stack, "wand")?;
    if matches!(event.hand, Hand::Main) && swap(&mut game, event.player, &mut wand) {
        return Some(InteractionResult::Success);
    }
    if let Some(pos) = aim(&game) {
        hold(&mut *game.host, event.player, event.hand, Hold::Node(pos));
        return Some(InteractionResult::Success);
    }
    let focus = wand.focus.clone()?;
    if matches!(focus.kind, FocusKind::Trade) {
        let done = if game.is_sneaking() {
            dig::sneak_pick(&mut game)
        } else {
            dig::trade(&mut game, event.player, &focus)
        };
        return Some(if done {
            InteractionResult::Success
        } else {
            InteractionResult::Fail
        });
    }
    if matches!(focus.kind, FocusKind::Excavation) {
        hold(&mut *game.host, event.player, event.hand, Hold::Dig);
        return Some(InteractionResult::Success);
    }
    if matches!(focus.kind, FocusKind::Fire) {
        hold(&mut *game.host, event.player, event.hand, Hold::Stream);
        return Some(InteractionResult::Success);
    }
    let now = game.game_time() as u64;
    let mut times = ready();
    let times = times.get_or_insert_with(HashMap::new);
    if times.get(&event.player).is_some_and(|t| *t > now) {
        return Some(InteractionResult::Fail);
    }
    let cost = focus.total_cost();
    if !affordable(&mut *game.host, event.player, &cost) {
        return Some(InteractionResult::Fail);
    }
    if !(bolt::cast(&mut game, &focus) || other::cast(&mut game, event.player, &focus)) {
        return Some(InteractionResult::Fail);
    }
    wand::pay(&mut *game.host, event.player, &cost);
    times.insert(event.player, now + u64::from(focus.cooldown()));
    if let Some(living) = game
        .host
        .player(event.player)
        .and_then(|player| game.host.living(player.entity()))
    {
        living.swing(game.host, event.hand, true);
    }
    Some(InteractionResult::Success)
}

fn affordable(host: &mut dyn ServerHost, player: u128, cost: &AspectList) -> bool {
    let Some(mut wand) = wand::held(host, player) else {
        return false;
    };
    let discount = wand::discount(host, player);
    wand.pay(cost, discount)
}

fn swap(game: &mut Game<'_>, player: u128, wand: &mut Wand) -> bool {
    let off = game.slot(OFF_HAND);
    let incoming = off.as_ref().and_then(|s| kind_of(&s.item));
    if incoming.is_none() && !(off.is_none() && game.is_sneaking() && wand.focus.is_some()) {
        return false;
    }
    let mut next = None;
    if let (Some(kind), Some(off)) = (incoming, off.as_ref()) {
        let item = game.engine(off);
        next = Some(
            item.as_ref()
                .and_then(|s| stack::read::<FocusStack>(s, "focus"))
                .unwrap_or_else(|| FocusStack::new(kind)),
        );
    }
    let slot = wand.focus.take().and_then(|focus| put_focus(game, &focus));
    game.set_slot(OFF_HAND, slot.as_ref());
    wand.focus = next;
    wand::store(game.host, player, wand);
    true
}

fn put_focus(game: &mut Game<'_>, focus: &FocusStack) -> Option<rekkit_hooks::Stack> {
    let key = game.key(&id_of(focus.kind))?;
    let mut item = ItemStack::new(key, 1)?;
    stack::write(&mut item, "focus", focus);
    Some(game.stack(&item))
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    let Some(kind) = FocusKind::ALL
        .into_iter()
        .find(|k| rekkit_hooks::game::known_key(&id_of(*k)) == Some(event.stack.item()))
    else {
        return;
    };
    let focus =
        stack::read::<FocusStack>(event.stack, "focus").unwrap_or_else(|| FocusStack::new(kind));
    for (tag, amount) in focus.total_cost().iter() {
        event.lines.push((
            Text::literal(format!("{}: {amount} per use", shown_name(tag))),
            GREY,
        ));
    }
    for (id, rank) in &focus.upgrades {
        let name = upgrade(id).map_or(id.as_str(), |u| u.name);
        event
            .lines
            .push((Text::literal(format!("{name} {rank}")), GREY));
    }
}
