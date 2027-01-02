use crate::network;
use crate::security;
use mod_api::*;
use mrfs::ID;
use mrfs::access::{Card, Right};
use rekkit_hooks::machine;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack};
use std::collections::BTreeMap;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::Mutex;

const STATION: &str = "security_station";
const STORAGE: &str = "security_storage";
const STATION_SLOTS: usize = 40;
const STORAGE_SLOTS: usize = 55;
const CARD: usize = 1;
const SOURCE: usize = 39;
const BLANK: usize = 38;
const LINK: usize = 0;
const BLANK_CARD: &str = "mrfs:blank_card";
const SECURITY_LINK: &str = "mrfs:security_link_card";
const ACCESS_CARD: &str = "mrfs:access_card";
const ACCESS_MINUTES: u32 = 1440;
const MAKE_ACCESS: usize = 9;
const TAKE_VALIDITY: usize = 101;
const TAKE_MINUTES: u32 = 5;
pub const VALIDITY_RECT: [f32; 4] = [4.0, 48.0, 36.0, 11.0];

static STATIONS: Mutex<BTreeMap<i32, ([i32; 3], LevelRef)>> = Mutex::new(BTreeMap::new());

pub fn register(r: &mut dyn Registrar) {
    let station = r.block_entity_type(STATION).blocks(&[STATION]).build();
    let block = r.block_key(&format!("{ID}:{STATION}"));
    let _ = r.block_entity_part(&station, Station);
    r.block_container(&block, container(STATION_SLOTS, STATION));

    let storage = r.block_entity_type(STORAGE).blocks(&[STORAGE]).build();
    let block = r.block_key(&format!("{ID}:{STORAGE}"));
    let _ = r.block_entity_part(&storage, Storage);
    r.block_container(&block, container(STORAGE_SLOTS, STORAGE));
}

fn container(slots: usize, name: &str) -> ModContainer {
    let all = || (0..slots).collect::<Vec<_>>();
    let menu = format!("{ID}:{name}");
    ModContainer {
        slots,
        menu: Some(menu.as_str().into()),
        inputs: all(),
        outputs: all(),
        faces: std::array::from_fn(|_| all()),
    }
}

fn fresh() -> i32 {
    loop {
        let raw = RandomState::new().build_hasher().finish();
        if let Ok(id) = i32::try_from(raw & 0x7fff_ffff)
            && id != 0
        {
            return id;
        }
    }
}

fn station_id(nbt: &Compound) -> i32 {
    machine::get::<i32>(nbt, network::ID).unwrap_or(0)
}

fn ensure_id(nbt: &mut Compound) -> i32 {
    let id = station_id(nbt);
    if id != 0 {
        return id;
    }
    let id = fresh();
    let _ = machine::put(nbt, network::ID, &id);
    id
}

pub fn find(game: &mut Game, id: i32) -> Option<[i32; 3]> {
    let (pos, level) = STATIONS.lock().ok()?.get(&id).copied()?;
    if level != game.level || !game.is_loaded(pos) {
        return None;
    }
    if station_id_at(game, pos) == id {
        return Some(pos);
    }
    if let Ok(mut stations) = STATIONS.lock()
        && stations.get(&id).is_some_and(|(at, _)| *at == pos)
    {
        stations.remove(&id);
    }
    None
}

fn station_id_at(game: &mut Game, pos: [i32; 3]) -> i32 {
    game.native_with_mod_block_entity(pos, |entity| station_id(&entity.nbt))
        .unwrap_or(0)
}

fn linked(items: &[Option<ItemStack>]) -> bool {
    items
        .get(LINK)
        .and_then(Option::as_ref)
        .and_then(security::card)
        .is_some_and(|card| matches!(card, Card::SecurityLink { .. }))
}

fn edit(items: &mut [Option<ItemStack>], right: Right) {
    let Some(Some(stack)) = items.get_mut(CARD) else {
        return;
    };
    let Some(mut card) = security::card(stack) else {
        return;
    };
    match &mut card {
        Card::PersonalId { rights, .. } | Card::Access { rights, .. } => {
            if rights.contains(right) {
                rights.revoke(right);
            } else {
                rights.grant(right);
            }
        }
        _ => return,
    }
    security::write(stack, &card);
}

fn link_card(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    if click.hand != Hand::Main {
        return Some(InteractionResult::Consume);
    }
    let mut game = Game::new(host)?.with_player(click.player, click.stack);
    let held = game.held()?.clone();
    if held.item != BLANK_CARD {
        return None;
    }
    let id = u64::try_from(station_id_at(&mut game, click.pos))
        .ok()
        .filter(|id| *id != 0)?;
    let mut stack = held.clone();
    stack.item = SECURITY_LINK.to_owned();
    stack.count = 1;
    stack.damage = 0;
    let mut engine = game.engine(&stack)?;
    security::write(&mut engine, &Card::SecurityLink { station_id: id });
    let card = game.stack(&engine);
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

pub fn attach_link(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    slot: usize,
) -> Option<InteractionResult> {
    if click.hand != Hand::Main {
        return Some(InteractionResult::Consume);
    }
    let mut game = Game::new(host)?.with_player(click.player, click.stack);
    let held = game.held()?.clone();
    if held.item != SECURITY_LINK {
        return None;
    }
    let engine = game.engine(&held)?;
    let Some(Card::SecurityLink { station_id }) = security::card(&engine) else {
        return Some(InteractionResult::Consume);
    };
    let station = i32::try_from(station_id).ok()?;
    if !security::may(&mut game, station, click.player, Right::Eb) {
        return Some(InteractionResult::Consume);
    }
    if game.item_slot(click.pos, slot as u32).is_some() {
        return Some(InteractionResult::Consume);
    }
    if !game.set_item_slot(click.pos, slot as u32, Some(engine)) {
        return Some(InteractionResult::Consume);
    }
    if held.count > 1 {
        let mut rest = held.clone();
        rest.count -= 1;
        game.set_held(&rest);
    } else {
        let _ = game.consume_held();
    }
    Some(InteractionResult::Success)
}

fn copy(game: &Game, items: &mut [Option<ItemStack>]) {
    let Some(Some(source)) = items.get(SOURCE).cloned() else {
        return;
    };
    let blank =
        matches!(items.get(BLANK), Some(Some(stack)) if game.stack(stack).item == BLANK_CARD);
    let copyable = security::card(&source).is_some_and(|card| card != Card::Blank);
    if blank
        && copyable
        && let Some(slot) = items.get_mut(BLANK)
    {
        *slot = Some(source);
    }
}

fn make_access(game: &Game, items: &mut [Option<ItemStack>], station: i32) {
    let Ok(link_id) = u64::try_from(station) else {
        return;
    };
    let Some(Some(blank)) = items.get(BLANK).cloned() else {
        return;
    };
    if game.stack(&blank).item != BLANK_CARD || !matches!(items.get(SOURCE), Some(None)) {
        return;
    }
    let Some(Some(source)) = items.get(CARD).cloned() else {
        return;
    };
    let Some(Card::PersonalId { rights, .. }) = security::card(&source) else {
        return;
    };
    let Some(mut access) = game.engine(&Stack {
        item: ACCESS_CARD.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return;
    };
    security::write(
        &mut access,
        &Card::Access {
            link_id,
            validity: ACCESS_MINUTES,
            rights,
        },
    );
    let mut rest = game.stack(&blank);
    rest.count -= 1;
    let left = if rest.count > 0 {
        let Some(left) = game.engine(&rest) else {
            return;
        };
        Some(left)
    } else {
        None
    };
    items[BLANK] = left;
    items[SOURCE] = Some(access);
}

fn take_validity(items: &mut [Option<ItemStack>]) {
    let Some(Some(source)) = items.get(SOURCE).cloned() else {
        return;
    };
    let Some(Card::Access {
        link_id,
        validity,
        rights,
    }) = security::card(&source)
    else {
        return;
    };
    let Some(left) = validity.checked_sub(TAKE_MINUTES) else {
        return;
    };
    let mut card = source;
    security::write(
        &mut card,
        &Card::Access {
            link_id,
            validity: left,
            rights,
        },
    );
    items[SOURCE] = Some(card);
}

fn station_slots() -> Vec<Option<[f32; 2]>> {
    (0..STATION_SLOTS)
        .map(|at| match at {
            0 => Some([177.0, 33.0]),
            1 => Some([15.0, 30.0]),
            2..=33 => {
                let grid = at - 2;
                Some([
                    176.0 + 18.0 * (grid % 4) as f32,
                    62.0 + 18.0 * (grid / 4) as f32,
                ])
            }
            38 => Some([146.0, 102.0]),
            39 => Some([88.0, 102.0]),
            _ => None,
        })
        .collect()
}

fn storage_slots() -> Vec<Option<[f32; 2]>> {
    (0..STORAGE_SLOTS)
        .map(|at| match at {
            0 => Some([12.0, 24.0]),
            _ => {
                let grid = at - 1;
                Some([
                    12.0 + 18.0 * (grid % 9) as f32,
                    43.0 + 18.0 * (grid / 9) as f32,
                ])
            }
        })
        .collect()
}

struct Station;

#[mod_api::horizon_part]
impl BlockPart for Station {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        link_card(host, event.click)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(uuid) = event.placer.and_then(|placer| placer.uuid(host)) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        let _ = game.native_with_mod_block_entity(event.pos, |entity| {
            machine::put(&mut entity.nbt, security::OWNER, &uuid.to_string())
        });
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let pos = event.click.pos;
        let id = station_id_at(&mut game, pos);
        let open = security::may_at(&mut game, pos, id, event.click.player, Right::Csr);
        security::refuse(&mut game, open)
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let mut game = Game::new(host)?.with_player(event.player, None);
        if game.is_creative() {
            return None;
        }
        let id = station_id_at(&mut game, event.pos);
        (!security::may_at(&mut game, event.pos, id, event.player, Right::Csr)).then_some(false)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Station {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let id = ensure_id(&mut event.entity.nbt);
        if machine::get::<String>(&event.entity.nbt, security::OWNER).is_none()
            && let Some(holder) = security::personal_owner(&event.entity.items)
        {
            machine::put(&mut event.entity.nbt, security::OWNER, &holder.to_string());
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        if let Ok(mut stations) = STATIONS.lock() {
            stations.insert(id, (event.pos, game.level));
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Ok(button) = usize::try_from(event.context.id) else {
            return;
        };
        let player = event.context.player;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let entity = &mut *event.entity;
        let id = station_id(&entity.nbt);
        if !security::may_at(&mut game, event.context.pos, id, player, Right::Csr) {
            return;
        }
        let items = &mut entity.items;
        if button == 8 {
            copy(&game, items);
        } else if button == MAKE_ACCESS {
            make_access(&game, items, id);
        } else if button == TAKE_VALIDITY {
            take_validity(items);
        } else if let Some(right) = Right::ALL.get(button).copied() {
            edit(items, right);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 256.0,
            height: 216.0,
            slots: station_slots(),
            inventory_x: 8.0,
            inventory_y: 134.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(
            event.draw,
            event.origin,
            "mrfs:gui/security_station",
            [256.0, 216.0],
        );
        page.button(VALIDITY_RECT, "-5 min");
    }
}

struct Storage;

#[mod_api::horizon_part]
impl BlockPart for Storage {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        attach_link(host, event.click, LINK)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let open = security::opens(&mut game, event.click.pos, event.click.player, Right::Oss);
        security::refuse(&mut game, open)
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let mut game = Game::new(host)?.with_player(event.player, None);
        (!security::opens(&mut game, event.pos, event.player, Right::Oss)).then_some(false)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Storage {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(!linked(&event.entity.items))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 185.0,
            height: 238.0,
            slots: storage_slots(),
            inventory_x: 12.0,
            inventory_y: 155.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(
            event.draw,
            event.origin,
            "mrfs:gui/security_storage",
            [185.0, 238.0],
        );
    }
}
