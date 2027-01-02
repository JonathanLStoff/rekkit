use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::{Game, Stack};

pub mod effects;
pub mod runic;
mod screen;

const FILE_PREFIX: &str = "thaumcraft_4_baubles_";
const NS: &str = "thaumrust_4:";
const MOD_ID: &str = "thaumrust_4";
const MENU: &str = "thaumrust_4:baubles";
const KEY: &str = "baubles";
const SLOTS: usize = 4;
const AMULET: usize = 0;
const BELT: usize = 3;
const AMULETS: &[&str] = &[
    "mundane_amulet",
    "amulet_of_vis_storage",
    "amulet_of_runic_shielding",
    "amulet_of_emergency_shielding",
];
const RINGS: &[&str] = &[
    "mundane_ring",
    "ring_of_protection",
    "ring_of_runic_shielding",
    "charged_ring_of_shielding",
    "revitalizing_ring_of_shielding",
    "apprentices_ring",
];
const BELTS: &[&str] = &[
    "mundane_belt",
    "girdle_of_runic_shielding",
    "kinetic_girdle_of_shielding",
    "hover_girdle",
];

static WORN: Mutex<BTreeMap<u128, Vec<Option<Stack>>>> = Mutex::new(BTreeMap::new());
static OPEN: Mutex<BTreeMap<u128, i32>> = Mutex::new(BTreeMap::new());
static TO_SERVER: std::sync::OnceLock<ToServer<Open>> = std::sync::OnceLock::new();
static PRESSED: AtomicBool = AtomicBool::new(false);
const INVENTORY: &str = "minecraft:inventory";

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
    let Some(name) = item.strip_prefix(NS) else {
        return false;
    };
    let list = match slot {
        AMULET => AMULETS,
        BELT => BELTS,
        _ => RINGS,
    };
    list.contains(&name)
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
                log::error!("thaumrust_4: baubles of {uuid:032x} are damaged, not loaded: {error}");
                return;
            }
        },
        Err(ConfigFileError::NotFound) => vec![None; SLOTS],
        Err(error) => {
            log::error!("thaumrust_4: baubles of {uuid:032x} are not read: {error:?}");
            return;
        }
    };
    lock(&WORN).insert(uuid, slots);
}

pub fn worn(_host: &dyn ServerHost, player: u128) -> Vec<Stack> {
    lock(&WORN)
        .get(&player)
        .map(|slots| slots.iter().flatten().cloned().collect())
        .unwrap_or_default()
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

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, Baubles);
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.b")
            .label("Open baubles")
            .context(KeyConflictContext::InGame),
    );
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_server = version.play_to_server_typed::<Open>(
        PayloadId(format!("{MOD_ID}:baubles_open")),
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
    let to_client = version.play_to_client_typed::<runic::Charge>(
        PayloadId(format!("{MOD_ID}:runic_charge")),
        |charge, _| {
            runic::receive(charge.charge, charge.max);
            Ok(())
        },
    );
    runic::bind(to_client);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if (host.consume_click(MOD_ID, KEY) || PRESSED.swap(false, Ordering::Relaxed))
        && let Some(to_server) = TO_SERVER.get()
    {
        let _ = to_server.send(host, &Open { asked: true });
    }
}

fn button_at(rect: [f32; 4]) -> [f32; 4] {
    [rect[0] + 8.0, rect[1] + 62.0, 16.0, 16.0]
}

fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

pub fn button_draw(event: &mut ScreenRenderPostEvent<'_>) {
    if !matches!(event.screen.id.to_string().as_str(), INVENTORY) {
        return;
    }
    let rect = button_at(event.screen.rect);
    let fill = if inside(rect, event.screen.mouse) {
        0xFF80_8080
    } else {
        0xFF40_4040
    };
    event.draw.fill(rect, fill);
    let x = rect[0] + (rect[2] - event.draw.text_width("B")) / 2.0;
    event.draw.text("B", [x, rect[1] + 4.0], 0xFFFF_FFFF, false);
}

pub fn button_click(event: &ScreenMouseButtonPressedPreEvent<'_>) -> bool {
    if !matches!(event.screen.id.to_string().as_str(), INVENTORY)
        || !inside(button_at(event.screen.rect), event.screen.mouse)
    {
        return false;
    }
    PRESSED.store(true, Ordering::Relaxed);
    true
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
    let title = Text::literal("Baubles");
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
            log::error!("thaumrust_4: a bauble could not go in its menu slot, the menu is closed");
            host.close_menu(player);
            return None;
        }
    }
    lock(&OPEN).insert(player, window);
    Some(())
}

pub fn clicked(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    if lock(&OPEN).get(&uuid) != Some(&window) {
        return;
    }
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    for slot in 0..SLOTS {
        let now = ItemPlace::MenuSlot { menu, slot }
            .stack(&mut *host)
            .and_then(|stack| Game::new(host).map(|game| game.stack(&stack)));
        set(host, uuid, slot, now);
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
    for slot in 0..SLOTS {
        let Some(stack) = lock(&WORN)
            .get(&uuid)
            .and_then(|slots| slots.get(slot).cloned().flatten())
        else {
            continue;
        };
        let Some(item) = Game::at(host, level).engine(&stack) else {
            continue;
        };
        event
            .drops
            .push(ItemDrop::new(item, at, [0.0, 0.2, 0.0], 10));
        set(host, uuid, slot, None);
    }
}

pub fn closed(uuid: u128, window: i32) {
    let mut open = lock(&OPEN);
    if open.get(&uuid) == Some(&window) {
        open.remove(&uuid);
    }
}

#[mod_api::horizon_part]
impl MenuPart for Baubles {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screen::screen())
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        screen::draw(event);
    }

    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let ok = fits(event.slot, &event.stack.item().id(host).to_string());
        event.may_place &= ok;
        event.max_stack = event.max_stack.min(1);
    }
}

struct Baubles;
