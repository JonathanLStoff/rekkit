use std::sync::Mutex;

use mod_api::*;
use rekkit_hooks::Game;

use super::handheld::{charge_item, custom_data, joules};
use super::machine;
use super::missile;

const TRACKER: &str = "rustbm:tracker";

const CAPACITY: f64 = 100_000.0;
const TICK: f64 = 0.05;

const WRITE_EVERY: u32 = 10;
const CUSTOM_DATA: &str = "minecraft:custom_data";
const LODESTONE: &str = "minecraft:lodestone_tracker";
const TRACKING: &str = "trackingEntity";
const NEEDLE: &str = "needle";
const NAME: &str = "trackingName";
const GREY: u32 = 0xFFAA_AAAA;

const NONE: i32 = -1;
const OUT: &str = "Tracker out of electricity!";

static OWED: Mutex<Vec<(u128, u32)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(TRACKER);
    r.item_part(key, Tracker);
    charge_item(r, TRACKER, CAPACITY);
}

struct Tracker;

#[mod_api::horizon_part]
impl ItemPart for Tracker {
    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        track(host, event)
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        lock(host, event)
    }

    fn should_cause_reequip_animation(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationEvent<'_>,
    ) {
        let same = event
            .old
            .as_ref()
            .is_some_and(|old| old.item() == event.stack.item());
        if same && !event.slot_changed {
            event.reequip = false;
        }
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(Tag::String(name)) = custom_data(event.stack).get(&NAME.into()) {
            event
                .lines
                .push((Text::literal(format!("Tracking: {}", name.to_string_lossy())), GREY));
        }
    }
}

fn track(host: &mut dyn ServerHost, event: &OnLeftClickEntityEvent<'_>) -> Flow {
    let Some(mut game) = Game::new(host).map(|g| g.with_player(event.player, Some(event.stack)))
    else {
        return Flow::Continue;
    };
    if joules(event.stack) <= TICK {
        game.native_chat(OUT);
        return Flow::Continue;
    }
    let Ok(id) = u32::try_from(event.entity) else {
        return Flow::Continue;
    };
    let name = game
        .host
        .entity(id)
        .and_then(|e| e.name(&*game.host))
        .unwrap_or_else(|| event.kind.to_string());
    let mut data = custom_data(event.stack);
    data.insert(TRACKING.into(), Tag::Int(event.entity));
    data.insert(NAME.into(), Tag::String(name.as_str().into()));
    data.remove(&NEEDLE.into());
    let mut stack = event.stack.clone();
    store(&mut game, &mut stack, data, None);
    game.native_chat(&format!("Now tracking: {name}"));
    Flow::Cancel
}

fn lock(host: &mut dyn ServerHost, event: &OnItemUseFirstEvent<'_>) -> Option<InteractionResult> {
    let id = match custom_data(event.stack).get(&TRACKING.into()) {
        Some(Tag::Int(id)) => u32::try_from(*id).ok()?,
        _ => return None,
    };
    let mut game = Game::new(host)?.with_player(event.click.player, Some(event.stack));
    let name = game.host.entity(id)?.name(&*game.host)?;
    if !missile::lock(&mut game, event.click.pos, id) {
        return None;
    }
    game.native_chat(&format!("Missile target locked to: {name}"));
    Some(InteractionResult::Success)
}

pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let stack = event.stack?;
    let body = u32::try_from(event.entity).ok()?;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    if game.item_id(stack.item()) != TRACKER {
        return None;
    }
    let id = match custom_data(stack).get(&TRACKING.into()) {
        Some(Tag::Int(id)) => u32::try_from(*id).ok()?,
        _ => return None,
    };
    let name = game.host.entity(id)?.name(&*game.host)?;
    if !missile::lock_body(&mut game, body, id) {
        return None;
    }
    game.native_chat(&format!("Missile target locked to: {name}"));
    Some(InteractionResult::Success)
}

pub fn player_tick(host: &mut dyn ServerHost, player: u128) {
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(me) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(me) else {
        return;
    };
    let Some(held) = living.equipment(&*game.host, EquipmentSlot::MainHand) else {
        return;
    };
    let mut stack = held.clone();
    let mut game = game.with_player(player, Some(&stack));
    if game.item_id(stack.item()) != TRACKER {
        set_pending(player, 0);
        return;
    }
    let have = joules(&stack);
    let owed = pending(player);
    let left = have - f64::from(owed) * TICK;
    let mut data = custom_data(&stack);
    let target = match data.get(&TRACKING.into()) {
        Some(Tag::Int(id)) => Some(*id),
        _ => None,
    };
    let Some(target) = target else {
        data.insert(TRACKING.into(), Tag::Int(me.id() as i32));
        if let Some(name) = me.name(&*game.host) {
            data.insert(NAME.into(), Tag::String(name.as_str().into()));
        }
        store(&mut game, &mut stack, data, None);
        return;
    };
    let entity = u32::try_from(target)
        .ok()
        .and_then(|id| game.host.entity(id));
    let Some(entity) = entity else {
<<<<<<< HEAD
        if owed > 0 || data.contains_key(&NEEDLE.into()) || data.contains_key(&NAME.into()) {
=======
        if owed > 0 || data.contains_key(&NEEDLE.into()) {
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
            settle(&mut game, &mut stack, data, left, player);
        }
        return;
    };
    if left < TICK {
        data.insert(TRACKING.into(), Tag::Int(NONE));
        settle(&mut game, &mut stack, data, left, player);
        return;
    }
    let owed = owed + 1;
    let block = entity
        .position(&*game.host)
        .map(|p| p.map(|c| c.floor() as i32));
    let needle = match data.get(&NEEDLE.into()) {
        Some(Tag::IntArray(v)) if v.len() == 3 => Some([v[0], v[1], v[2]]),
        _ => None,
    };
    let moved = block.filter(|at| Some(*at) != needle && target != me.id() as i32);
    if moved.is_none() && owed < WRITE_EVERY {
        set_pending(player, owed);
        return;
    }
    machine::set_joules(&mut data, (left - TICK).max(0.0));
    let mut lodestone = None;
    if let Some(at) = moved {
        data.insert(NEEDLE.into(), Tag::IntArray(at.to_vec()));
        lodestone = Some(needle_of(at, game.level.dimension_id()));
    }
    set_pending(player, 0);
    store(&mut game, &mut stack, data, lodestone);
}

fn settle(game: &mut Game, stack: &mut ItemStack, mut data: Compound, left: f64, player: u128) {
    machine::set_joules(&mut data, left.max(0.0));
    data.remove(&NEEDLE.into());
<<<<<<< HEAD
    data.remove(&NAME.into());
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    set_pending(player, 0);
    store(game, stack, data, Some(Compound::default()));
}

fn store(game: &mut Game, stack: &mut ItemStack, data: Compound, lodestone: Option<Compound>) {
    let mut patch = Compound::default();
    if !data.contains_key(&NEEDLE.into()) {
        patch.insert(format!("!{LODESTONE}").as_str().into(), Tag::Compound(Compound::default()));
    }
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    if let Some(lodestone) = lodestone {
        patch.insert(LODESTONE.into(), Tag::Compound(lodestone));
    }
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("the tracker was not kept: {error:?}");
        return;
    }
    let held = game.stack(stack);
    game.set_held(&held);
}

fn needle_of(at: [i32; 3], dimension: &str) -> Compound {
    let mut target = Compound::default();
    target.insert("pos".into(), Tag::IntArray(at.to_vec()));
    target.insert("dimension".into(), Tag::String(dimension.into()));
    let mut lodestone = Compound::default();
    lodestone.insert("target".into(), Tag::Compound(target));
    lodestone.insert("tracked".into(), Tag::Byte(0));
    lodestone
}

fn pending(player: u128) -> u32 {
    OWED.lock()
        .ok()
        .and_then(|all| all.iter().find(|(p, _)| *p == player).map(|(_, n)| *n))
        .unwrap_or(0)
}

fn set_pending(player: u128, ticks: u32) {
    if let Ok(mut all) = OWED.lock() {
        all.retain(|(p, _)| *p != player);
        if ticks > 0 {
            all.push((player, ticks));
        }
    }
}
