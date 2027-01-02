use crate::front_text;
use crate::multitool;
use crate::network::{self, Kind};
use crate::security;
use crate::station;
use mod_api::*;
use mrfs::access::Right;
use mrfs::power::{Capacitor, Link, LinkKind, Settings, ShareMode, SwitchMode, percent};
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game};
use std::sync::Mutex;

pub const ID: &str = "mrfs:capacitor";
const TEXTURE: &str = "mrfs:gui/capacitor";
const SIZE: [f32; 2] = [176.0, 207.0];
const SLOTS: usize = 5;
const CAP_SLOT: usize = 0;
const RANGE_SLOT: usize = 1;
const LINK_SLOT: usize = 2;
const SECURITY_SLOT: usize = 4;
const CAP_UPGRADE: &str = "mrfs:capacitor_capacity_upgrade";
const RANGE_UPGRADE: &str = "mrfs:capacitor_range_upgrade";
const BLANK: &str = "mrfs:blank_card";
const POWER_LINK: &str = "mrfs:power_link_card";
const MODE: &str = "mrfs:mode";
const PERIOD: &str = "mrfs:period";
const LINKED: &str = "mrfs:linked";
const BLOCK_ACTIVE: &str = "mrfs:block_active";
const MODE_BUTTON: i32 = 1;
const SWITCH_BUTTON: i32 = 2;
const MODE_AT: [f32; 2] = [112.0, 80.0];
const SWITCH_AT: [f32; 2] = [8.0, 84.0];
const SWITCH_SIZE: [f32; 2] = [96.0, 14.0];
const BUTTONS: [(i32, [f32; 2], [f32; 2]); 2] = [
    (MODE_BUTTON, MODE_AT, [16.0, 16.0]),
    (SWITCH_BUTTON, SWITCH_AT, SWITCH_SIZE),
];
const SWITCH_MODE: &str = "mrfs:switch_mode";
pub const SWITCH_VALUE: &str = "mrfs:switch_value";

pub fn is_manual(nbt: &Compound) -> bool {
    network::int(nbt, SWITCH_MODE) == 2
}
const LINK_TARGET: &str = "mrfs:link_target";
const GAUGE_AT: [f32; 2] = [7.0, 111.0];
const LINKED_EVERY: i64 = 10;
const CHARGE_PER_TICK: i64 = 50_000;
const POWER_CARD_RATE: i64 = 1_000_000;

static PENDING: Mutex<i32> = Mutex::new(0);

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(ID).blocks(&[ID]).build();
    let block = r.block_key(ID);
    let _ = r.block_entity_part(&entity, Part);
    let slots = || vec![CAP_SLOT, RANGE_SLOT, LINK_SLOT, SECURITY_SLOT];
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(ID.into()),
            inputs: slots(),
            outputs: slots(),
            faces: std::array::from_fn(|_| slots()),
        },
    );
}

fn count(game: &Game, entity: &Entity, slot: usize, name: &str) -> u32 {
    entity
        .items
        .get(slot)
        .and_then(Option::as_ref)
        .map(|stack| game.stack(stack))
        .filter(|stack| stack.item == name)
        .map_or(0, |stack| stack.count)
}

fn link_card(game: &Game, entity: &Entity) -> Option<i32> {
    let stack = entity.items.get(LINK_SLOT)?.as_ref()?;
    network::card_target(&game.stack(stack))
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    let id = network::id_of(&mut entity);
    step(&mut game, event.pos, id, &mut entity);
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}

fn step(game: &mut Game, pos: [i32; 3], id: i32, entity: &mut Entity) {
    let s = Settings::default();
    let upgrades = count(game, entity, CAP_SLOT, CAP_UPGRADE);
    let range = Capacitor::transmit_range(count(game, entity, RANGE_SLOT, RANGE_UPGRADE), &s);
    let capacity = Capacitor::capacity(upgrades, &s);
    let target = link_card(game, entity).filter(|t| *t != id);
    network::here(game, pos, id, Kind::Capacitor);
    let mut cap = Capacitor {
        stored: network::int(&entity.nbt, network::STORED),
        mode: ShareMode::from_index(u8::try_from(network::int(&entity.nbt, MODE)).unwrap_or(0)),
        switch: if is_manual(&entity.nbt) {
            SwitchMode::Manual
        } else {
            SwitchMode::Redstone
        },
        switch_value: network::int(&entity.nbt, SWITCH_VALUE) == 1,
        period: u32::try_from(network::int(&entity.nbt, PERIOD)).unwrap_or(0),
    };
    let linked = target.and_then(|t| {
        let (stored, max) = network::power(game, pos, t)?;
        let max = network::to_i64(max);
        let link = Link {
            kind: LinkKind::Storage,
            stored: network::to_i64(stored),
            max,
            rate: Link::default_rate(max, &s),
        };
        Some((t, link))
    });
    let kept = cap.mode;
    let redstone = game.native_neighbor_signal(pos) > 0;
    let step = cap.tick(upgrades, linked.map(|(_, link)| link), redstone, &s);
    if machine::get::<bool>(&entity.nbt, BLOCK_ACTIVE) != Some(step.active) {
        game.native_set_block_property(pos, "active", if step.active { "true" } else { "false" });
        machine::put(&mut entity.nbt, BLOCK_ACTIVE, &step.active);
    }
    if linked.is_none() && matches!(kept, ShareMode::Charge | ShareMode::Drain) {
        cap.mode = kept;
    }
    if let Some((t, _)) = linked {
        let moved = match step.link_delta {
            delta if delta > 0 => {
                network::to_i64(network::give(game, pos, t, network::to_u64(delta)))
            }
            delta if delta < 0 => {
                -network::to_i64(network::take(game, pos, t, network::to_u64(-delta)))
            }
            _ => 0,
        };
        cap.stored += step.link_delta - moved;
    }
    let card = entity
        .items
        .get(LINK_SLOT)
        .and_then(Option::as_ref)
        .map(|s| game.stack(s).item);
    let is_power_card = card.as_deref().is_some_and(network::is_power_card);
    let infinite = card.as_deref() == Some(network::INFINITE_CARD);
    let rate = if is_power_card {
        POWER_CARD_RATE
    } else {
        CHARGE_PER_TICK
    };
    let force = entity.items.get_mut(LINK_SLOT).and_then(Option::as_mut);
    match (cap.mode, force) {
        (ShareMode::Charge, Some(stack)) => {
            let offered = cap.stored.min(rate);
            cap.stored -= multitool::charge_in(game, stack, offered);
        }
        (ShareMode::Drain, Some(stack)) => {
            let wanted = (capacity - cap.stored).clamp(0, rate);
            cap.stored += if infinite {
                wanted
            } else {
                multitool::drain_out(game, stack, wanted)
            };
        }
        _ => {}
    }
    cap.stored = cap.stored.clamp(0, capacity);
    if game.game_time() % LINKED_EVERY == 0 {
        let count = network::linked(game, id, pos, range);
        machine::put(&mut entity.nbt, LINKED, &count);
    }
    machine::put(&mut entity.nbt, network::STORED, &cap.stored);
    machine::put(&mut entity.nbt, network::CAPACITY, &capacity);
    machine::put(&mut entity.nbt, network::RANGE, &range);
    machine::put(&mut entity.nbt, MODE, &i64::from(cap.mode.index()));
    machine::put(&mut entity.nbt, PERIOD, &i64::from(cap.period));
    machine::put(
        &mut entity.nbt,
        LINK_TARGET,
        &i64::from(target.unwrap_or(0)),
    );
    let shown = [
        cap.stored,
        capacity,
        range,
        network::int(&entity.nbt, LINKED),
        i64::from(cap.mode.index()),
        if is_manual(&entity.nbt) { 2 } else { 1 },
    ];
    entity.data = shown
        .iter()
        .map(|value| i32::try_from(*value).unwrap_or(i32::MAX))
        .collect();
}

fn write_link(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    if click.hand != Hand::Main {
        return Some(InteractionResult::Consume);
    }
    let mut game = Game::new(host)?.with_player(click.player, click.stack);
    let held = game.held()?.clone();
    if held.item != BLANK {
        return None;
    }
    let id = game
        .native_with_mod_block_entity(click.pos, |other| {
            machine::get::<i32>(&other.nbt, network::ID).filter(|id| *id != 0)
        })
        .flatten()?;
    let mut card = held.clone();
    card.item = POWER_LINK.to_owned();
    card.count = 1;
    card.damage = 0;
    if !network::write_card(&mut card, id) {
        return Some(InteractionResult::Consume);
    }
    if held.count > 1 {
        if !game.give_whole(&card) {
            return Some(InteractionResult::Consume);
        }
        let _ = game.consume_held();
    } else {
        game.set_held(&card);
    }
    Some(InteractionResult::Success)
}

fn front_rows(nbt: &Compound) -> Vec<String> {
    let stored = network::int(nbt, network::STORED);
    let capacity = network::int(nbt, network::CAPACITY).max(1);
    vec![
        "MFFS Capacitor".to_owned(),
        format!("capacity: {} %", percent(stored, capacity)),
        format!("range: {}", network::int(nbt, network::RANGE)),
        format!("linked device: {}", network::int(nbt, LINK_TARGET)),
    ]
}

fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: vec![
            Some([154.0, 47.0]),
            Some([154.0, 67.0]),
            Some([87.0, 76.0]),
            None,
            Some([154.0, 88.0]),
        ],
        inventory_x: 8.0,
        inventory_y: 125.0,
        own_labels: true,
        ..Screen::default()
    }
}

fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let values: Vec<i64> = event.data.iter().map(|value| i64::from(*value)).collect();
    let at = |index: usize| values.get(index).copied().unwrap_or(0);
    let stored = at(0);
    let capacity = at(1).max(1);
    let range = at(2);
    let linked = at(3);
    let mode = at(4);
    let switch = at(5);
    let pct = percent(stored, capacity);
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.title("Force Energy Capacitor", SIZE[0], 6.0);
    page.text(&format!("FE: {stored} / {capacity}"), [8.0, 26.0], LABEL);
    page.text(&format!("capacity: {pct} %"), [8.0, 40.0], LABEL);
    page.text(&format!("range: {range}"), [8.0, 54.0], LABEL);
    page.text(&format!("linked machines: {linked}"), [8.0, 68.0], LABEL);
    if stored > 0 {
        let width = (79 * pct / 100 + 1) as f32;
        page.sprite(TEXTURE, [0.0, 208.0, width, 5.0], GAUGE_AT, None);
    }
    let icon = if mode == 0 { 176.0 } else { 192.0 };
    page.sprite(TEXTURE, [icon, 208.0, 16.0, 16.0], MODE_AT, None);
    let label = if switch == 2 {
        "switch: manual"
    } else {
        "switch: redstone"
    };
    page.text(label, [SWITCH_AT[0] + 2.0, SWITCH_AT[1] + 3.0], LABEL);
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    let hit = BUTTONS.iter().find(|(_, from, size)| {
        (from[0]..from[0] + size[0]).contains(&at[0])
            && (from[1]..from[1] + size[1]).contains(&at[1])
    });
    let Some((id, _, _)) = hit.filter(|_| button == 0) else {
        return false;
    };
    host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
    if let Ok(mut pending) = PENDING.lock() {
        *pending = *id;
    }
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let pressed = PENDING
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or(0);
    if pressed == 0 {
        return;
    }
    if let Some(menu) = host.screen_menu() {
        menu.click_button(host, pressed);
    }
}

struct Part;

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        station::attach_link(host, event.click, SECURITY_SLOT)
            .or_else(|| write_link(host, event.click))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let open = security::opens(&mut game, event.click.pos, event.click.player, Right::Eb);
        security::refuse(&mut game, open)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Part {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        front_text::draw(event.draw, &state, &front_rows(&event.entity.nbt));
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if !matches!(event.context.id, MODE_BUTTON | SWITCH_BUTTON)
            || !crate::machines::may_use(host, event)
        {
            return;
        }
        let entity = &mut *event.entity;
        if event.context.id == SWITCH_BUTTON {
            let manual = is_manual(&entity.nbt);
            machine::put(
                &mut entity.nbt,
                SWITCH_MODE,
                &if manual { 1_i64 } else { 2_i64 },
            );
            return;
        }
        let mode =
            ShareMode::from_index(u8::try_from(network::int(&entity.nbt, MODE)).unwrap_or(0))
                .next();
        machine::put(&mut entity.nbt, MODE, &i64::from(mode.index()));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        draw(event);
    }
}
