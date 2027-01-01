use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::{Game, Stack};

mod canister_drop;
mod screen;

pub use canister_drop::drops as hostile_drops;

const FILE_PREFIX: &str = "tconstruct_accessories_";
const NS: &str = "tconstruct:";
const MOD_ID: &str = "tconstruct";
const MENU: &str = "tconstruct:accessories";
const KEY: &str = "accessories";
pub const SLOTS: usize = 7;
pub const HEARTS: usize = 6;
const QUICK_MOVE: i32 = 1;
const ACCESSORIES: [(usize, &str); 4] = [
    (1, "travel_glove"),
    (2, "knapsack"),
    (3, "travel_belt"),
    (HEARTS, "heart_canister"),
];

static WORN: Mutex<BTreeMap<u128, Vec<Option<Stack>>>> = Mutex::new(BTreeMap::new());
static OPEN: Mutex<BTreeMap<u128, i32>> = Mutex::new(BTreeMap::new());
static TO_SERVER: std::sync::OnceLock<ToServer<Open>> = std::sync::OnceLock::new();
static PRESSED: AtomicBool = AtomicBool::new(false);

#[derive(PayloadCodec)]
pub struct Open {
    pub asked: bool,
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn path(uuid: u128) -> Option<ConfigPath> {
    ConfigPath::new(&format!("{FILE_PREFIX}{uuid:032x}.json")).ok()
}

fn fits(slot: usize, item: &str) -> bool {
    item.strip_prefix(NS)
        .is_some_and(|name| ACCESSORIES.iter().any(|&(at, id)| at == slot && id == name))
}

fn encode(slots: &[Option<Stack>]) -> ::serde_json::Value {
    ::serde_json::Value::Array(
        slots
            .iter()
            .map(|slot| match slot {
                Some(stack) => ::serde_json::json!({
                    "item": stack.item,
                    "count": stack.count,
                    "damage": stack.damage,
                    "extra": stack.extra,
                }),
                None => ::serde_json::Value::Null,
            })
            .collect(),
    )
}

fn decode(value: &::serde_json::Value) -> Vec<Option<Stack>> {
    let Some(items) = value.as_array() else {
        return vec![None; SLOTS];
    };
    (0..SLOTS)
        .map(|index| {
            let entry = items.get(index)?;
            let item = entry.get("item")?.as_str()?.to_owned();
            if !fits(index, &item) {
                return None;
            }
            Some(Stack {
                item,
                count: u32::try_from(entry.get("count")?.as_u64()?).ok()?,
                damage: u32::try_from(entry.get("damage")?.as_u64()?).ok()?,
                extra: entry
                    .get("extra")
                    .and_then(|extra| extra.as_str())
                    .map(str::to_owned),
            })
        })
        .collect()
}

pub fn logged_in(host: &mut dyn ServerHost, uuid: u128) {
    let Some(path) = path(uuid) else {
        return;
    };
    let slots = match host.world_data_files().read(&path) {
        Ok(bytes) => match ::serde_json::from_slice::<::serde_json::Value>(&bytes) {
            Ok(value) => decode(&value),
            Err(error) => {
                log::error!(
                    "tconstruct: accessories of {uuid:032x} are damaged, not loaded: {error}"
                );
                return;
            }
        },
        Err(ConfigFileError::NotFound) => vec![None; SLOTS],
        Err(error) => {
            log::error!("tconstruct: accessories of {uuid:032x} are not read: {error:?}");
            return;
        }
    };
    lock(&WORN).insert(uuid, slots);
}

pub fn slot(uuid: u128, slot: usize) -> Option<Stack> {
    lock(&WORN)
        .get(&uuid)
        .and_then(|slots| slots.get(slot).cloned().flatten())
}

pub fn set(host: &mut dyn ServerHost, player: u128, slot: usize, stack: Option<Stack>) -> bool {
    if slot >= SLOTS || stack.as_ref().is_some_and(|stack| !fits(slot, &stack.item)) {
        return false;
    }
    let Some(path) = path(player) else {
        return false;
    };
    let mut all = lock(&WORN)
        .get(&player)
        .cloned()
        .unwrap_or_else(|| vec![None; SLOTS]);
    all[slot] = stack;
    let Ok(bytes) = ::serde_json::to_vec(&encode(&all)) else {
        return false;
    };
    if host.world_data_files().write(&path, &bytes).is_err() {
        return false;
    }
    lock(&WORN).insert(player, all);
    true
}

pub fn use_item(host: &mut dyn ServerHost, event: &mut RightClickItemEvent<'_>) -> Flow {
    let click = event.click;
    if click.hand != Hand::Main {
        return Flow::Continue;
    }
    let player = click.player;
    let Some(held) = Game::new(host)
        .and_then(|game| game.with_player(player, Some(click.stack)).held().cloned())
    else {
        return Flow::Continue;
    };
    let Some(index) = ACCESSORIES
        .iter()
        .find(|(_, id)| held.item == format!("{NS}{id}"))
        .map(|(at, _)| *at)
    else {
        return Flow::Continue;
    };
    if slot(player, index).is_some() {
        return Flow::Continue;
    }
    let stack = Stack {
        item: held.item.clone(),
        count: 1,
        damage: 0,
        extra: held.extra.clone(),
    };
    if !set(host, player, index, Some(stack)) {
        return Flow::Continue;
    }
    if let Some(mut game) = Game::new(host).map(|game| game.with_player(player, Some(click.stack)))
    {
        game.consume_held();
    }
    Flow::Cancel
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, Accessories);
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.k")
            .label("Open accessories")
            .context(KeyConflictContext::InGame),
    );
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_server = version.play_to_server_typed::<Open>(
        PayloadId(format!("{MOD_ID}:accessories_open")),
        |_, context| {
            let player = context.player().map_err(|error| format!("{error:?}"))?;
            let host = context
                .server_host()
                .map_err(|error| format!("{error:?}"))?;
            open(host, player.uuid());
            Ok(())
        },
    );
    let _ = TO_SERVER.set(to_server);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if (host.consume_click(MOD_ID, KEY) || PRESSED.swap(false, Ordering::Relaxed))
        && let Some(to_server) = TO_SERVER.get()
    {
        let _ = to_server.send(host, &Open { asked: true });
    }
}

fn put(host: &mut dyn ServerHost, place: &ItemPlace, stack: &ItemStack) -> bool {
    let old = place.stack(&mut *host);
    let done: Result<(), ()> = host.transaction(|host, tx| {
        if let Some(old) = &old
            && place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
        {
            return Err(());
        }
        let put = place.insert(host, tx, &ItemResource::of(stack), stack.count());
        if put == stack.count() {
            Ok(())
        } else {
            Err(())
        }
    });
    done.is_ok()
}

fn open(host: &mut dyn ServerHost, player: u128) -> Option<()> {
    let found = host.player(player)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == MENU)?;
    let title = Text::literal("Accessories");
    let window = found
        .open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::CloseFirst)
        .ok()
        .flatten()?;
    let menu = host.menu(player, window)?;
    let stored = lock(&WORN)
        .get(&player)
        .cloned()
        .unwrap_or_else(|| vec![None; SLOTS]);
    for (slot, stack) in stored.iter().enumerate() {
        let Some(stack) = stack else {
            continue;
        };
        let item = Game::new(host).and_then(|game| game.engine(stack));
        let placed = item.is_some_and(|item| put(host, &ItemPlace::MenuSlot { menu, slot }, &item));
        if !placed {
            log::error!(
                "tconstruct: an accessory could not go in its menu slot, the menu is closed"
            );
            host.close_menu(player);
            return None;
        }
    }
    lock(&OPEN).insert(player, window);
    Some(())
}

fn quick_move(host: &mut dyn ServerHost, player: u128, menu: MenuRef, slot: usize) {
    let from = ItemPlace::MenuSlot { menu, slot };
    let Some(stack) = from.stack(&mut *host) else {
        return;
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let targets: Vec<ItemPlace> = if slot < SLOTS {
        (0..36)
            .map(|slot| ItemPlace::PlayerSlot { player, slot })
            .collect()
    } else {
        (0..SLOTS)
            .map(|slot| ItemPlace::MenuSlot { menu, slot })
            .collect()
    };
    let _: Result<(), ()> = host.transaction(|host, tx| {
        if from.extract(host, tx, &resource, count) != count {
            return Err(());
        }
        let mut left = count;
        for target in &targets {
            if left == 0 {
                break;
            }
            left -= target.insert(host, tx, &resource, left).min(left);
        }
        if left == 0 { Ok(()) } else { Err(()) }
    });
}

pub fn clicked(host: &mut dyn ServerHost, uuid: u128, window: i32, slot: i32, mode: i32) {
    if lock(&OPEN).get(&uuid) != Some(&window) {
        return;
    }
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    if mode == QUICK_MOVE
        && let Ok(clicked) = usize::try_from(slot)
        && clicked < SLOTS + 36
    {
        quick_move(host, uuid, menu, clicked);
    }
    for slot in 0..SLOTS {
        let now = ItemPlace::MenuSlot { menu, slot }
            .stack(&mut *host)
            .and_then(|stack| Game::new(host).map(|game| game.stack(&stack)));
        set(host, uuid, slot, now);
    }
}

pub fn closed(uuid: u128, window: i32) {
    let mut open = lock(&OPEN);
    if open.get(&uuid) == Some(&window) {
        open.remove(&uuid);
    }
}

pub fn died(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != "minecraft:player"
        || matches!(
            host.game_rule("keep_inventory"),
            Ok(GameRuleValue::Bool(true))
        )
    {
        return;
    }
    let Some(uuid) = event.player else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(at), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    for index in 0..SLOTS {
        let Some(stack) = slot(uuid, index) else {
            continue;
        };
        let Some(item) = Game::at(host, level).engine(&stack) else {
            continue;
        };
        event
            .drops
            .push(ItemDrop::new(item, at, [0.0, 0.2, 0.0], 10));
        set(host, uuid, index, None);
    }
}

#[mod_api::horizon_part]
impl MenuPart for Accessories {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screen::screen())
    }

    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let ok = fits(event.slot, &event.stack.item().id(host).to_string());
        event.may_place &= ok;
        if event.slot != HEARTS {
            event.max_stack = event.max_stack.min(1);
        }
    }
}

struct Accessories;
