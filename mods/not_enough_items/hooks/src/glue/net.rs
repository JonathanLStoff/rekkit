//! The client's requests to the server, the server's checks before each action, the login grant and the magnet.
//! One payload type per request. The server checks the sender against the server file's permission list before
//! every action, clamps counts to the item's stack size and refuses unknown items and slots that do not exist.
//! A client's word is never trusted beyond that.
//!
//! Not ported as client-driven writes: the original's packet 5 (set any slot) and packet 15 (mob spawner) are
//! not payloads here. Save-state restore runs on the server and is gated by `save-state`; the mob spawner, which
//! would be gated by `creative`, has no action in this port.

use mod_api::*;
use nei::cheat::{self, Feature, Sender};
use nei::config::{self, ServerConfig};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, OnceLock};

/// Slots 0 to 40: the main inventory, hotbar, armour and offhand (vanilla's player inventory).
const INVENTORY_SLOTS: u32 = 41;
/// Operator level the server counts as OP (vanilla's level 2 is the cheat-command level).
const OP_LEVEL: u8 = 2;
/// The player's data key for this mod (the magnet flag and the save states).
const KEY: &str = "not_enough_items";

/// Give a stack: the whole stack as SNBT text (components included) and the count the client wants.
/// The server parses the text, refuses what does not parse and clamps the count to the stack size.
#[derive(PayloadCodec)]
pub struct Give {
    pub stack: String,
    pub count: i32,
}

/// A utility button's action (delete, creative, rain, magnet, heal). `confirm` must be true.
#[derive(PayloadCodec)]
pub struct Confirm {
    pub confirm: bool,
}

/// Time of day, as an hour from 0 to 23.
#[derive(PayloadCodec)]
pub struct SetTime {
    pub hour: i32,
}

/// Delete the stack on the cursor (`deleteHeldItem`), or one of it (`decreaseSlotStack(-999)`).
#[derive(PayloadCodec)]
pub struct DeleteHeld {
    pub one: bool,
}

/// Save the player's inventory into state `index` (0 to 6).
#[derive(PayloadCodec)]
pub struct SaveState {
    pub index: u8,
}

/// Restore state `index` (0 to 6) into the player's inventory.
#[derive(PayloadCodec)]
pub struct LoadState {
    pub index: u8,
}

/// Sent at login: the feature keys this player may use.
#[derive(PayloadCodec)]
pub struct Granted {
    pub features: Vec<String>,
}

/// A utility button's request, queued by a click and sent on the next client tick. Creative, rain and magnet
/// toggle on the server from its current state (`cycleCreativeMode`, `toggleRaining`, `toggleMagnetMode`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    Delete,
    DeleteHeld { one: bool },
    Creative,
    Rain,
    Magnet,
    Time(u8),
    Heal,
    Save(u8),
    Load(u8),
}

/// What the server keeps for a player under `KEY`: the magnet flag and the save states, both bounded
/// (one flag, at most `cheat::STATES` states of at most `INVENTORY_SLOTS` stacks).
#[derive(Clone, Default, Serialize, Deserialize)]
struct Own {
    #[serde(default)]
    magnet: bool,
    #[serde(default)]
    states: Vec<State>,
}

#[derive(Clone, Serialize, Deserialize)]
struct State {
    index: u8,
    /// (slot, the stack as SNBT text).
    slots: Vec<(u32, String)>,
}

struct Senders {
    give: ToServer<Give>,
    delete_all: ToServer<Confirm>,
    delete_held: ToServer<DeleteHeld>,
    creative: ToServer<Confirm>,
    time: ToServer<SetTime>,
    rain: ToServer<Confirm>,
    heal: ToServer<Confirm>,
    magnet: ToServer<Confirm>,
    save: ToServer<SaveState>,
    load: ToServer<LoadState>,
    granted: ToClient<Granted>,
}

static SENDERS: OnceLock<Senders> = OnceLock::new();
/// The features the server granted this client at login (feature keys).
static GRANTED: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Requests queued by clicks, sent by `flush` on the client tick.
static QUEUE: Mutex<Vec<Request>> = Mutex::new(Vec::new());
/// Stacks on a cursor to delete on the next tick: the player, and whether only one of the stack.
static HELD: Mutex<Vec<(u128, bool)>> = Mutex::new(Vec::new());
/// The online players with the magnet on: filled at login from their data, dropped when they leave.
static MAGNET: Mutex<Vec<PlayerRef>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let give = view.play_to_server_typed::<Give>(
        PayloadId("not_enough_items:give".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Item)?;
            let mut stack = host.item_from_snbt(&value.stack).ok_or("no such item")?;
            let max = host.max_stack_size(stack.item()).unwrap_or(64).max(1);
            stack
                .set_count(value.count.clamp(1, max as i32) as u32)
                .map_err(|e| format!("{e:?}"))?;
            player
                .give_stack(host, stack)
                .map(|_| ())
                .map_err(|e| format!("{e:?}"))
        },
    );
    let delete_all = view.play_to_server_typed::<Confirm>(
        PayloadId("not_enough_items:delete_all".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Delete)?;
            if value.confirm {
                clear_inventory(host, player);
            }
            Ok(())
        },
    );
    let delete_held = view.play_to_server_typed::<DeleteHeld>(
        PayloadId("not_enough_items:delete_held".into()),
        |value, cx| {
            let (player, _) = admit(cx, Feature::Delete)?;
            // The player's menu is out of reach while their own message is handled: the next tick does it.
            let uuid = player.uuid();
            let mut held = HELD.lock().map_err(|_| "delete list poisoned")?;
            held.push((uuid, value.one));
            Ok(())
        },
    );
    let creative = view.play_to_server_typed::<Confirm>(
        PayloadId("not_enough_items:game_mode".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Creative)?;
            if value.confirm {
                // `cycleCreativeMode`: creative toggles to survival and back.
                let creative = matches!(player.game_mode(&*host), Some(GameMode::Creative));
                let mode = if creative {
                    GameMode::Survival
                } else {
                    GameMode::Creative
                };
                player.set_game_mode(host, mode);
            }
            Ok(())
        },
    );
    let time = view.play_to_server_typed::<SetTime>(
        PayloadId("not_enough_items:time".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Time)?;
            let Some(level) = player.level(&*host) else {
                return Ok(());
            };
            // `setHourForward`: the next day at `hour`, as day + 24000 + hour * 1000.
            let now = level.clock_time(&*host).unwrap_or(0);
            let hour = value.hour.clamp(0, 23) as i64;
            level.set_clock_time(host, now.div_euclid(24000) * 24000 + 24000 + hour * 1000);
            Ok(())
        },
    );
    let rain = view.play_to_server_typed::<Confirm>(
        PayloadId("not_enough_items:rain".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Rain)?;
            if value.confirm
                && let Some(level) = player.level(&*host)
            {
                // `toggleRaining`: rain and thunder go to the opposite of what is now (raining: rain above 0.2).
                let raining = level.weather(&*host).is_some_and(|(rain, _)| rain > 0.2);
                let on = if raining { 0.0 } else { 1.0 };
                level.set_weather_levels(host, on, on);
            }
            Ok(())
        },
    );
    let heal = view.play_to_server_typed::<Confirm>(
        PayloadId("not_enough_items:heal".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Heal)?;
            if value.confirm {
                // `healPlayer`: health 20, food 20, saturation 1.0.
                if let Some(living) = host.living(player.entity()) {
                    living.heal(host, 20.0);
                }
                player.set_food_level(host, 20);
                player.set_saturation(host, 1.0);
            }
            Ok(())
        },
    );
    let magnet = view.play_to_server_typed::<Confirm>(
        PayloadId("not_enough_items:magnet".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::Magnet)?;
            if !value.confirm {
                return Ok(());
            }
            let mut own = load_own(host, player);
            own.magnet = !own.magnet;
            store_own(host, player, &own)?;
            let mut on = MAGNET.lock().map_err(|_| "magnet list poisoned")?;
            on.retain(|p| p.uuid() != player.uuid());
            if own.magnet {
                on.push(player);
            }
            Ok(())
        },
    );
    let save = view.play_to_server_typed::<SaveState>(
        PayloadId("not_enough_items:save_state".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::SaveState)?;
            let index = state_index(value.index)?;
            let slots = player
                .inventory_slots(&*host)
                .unwrap_or_default()
                .into_iter()
                .filter(|(slot, _)| *slot < INVENTORY_SLOTS)
                .filter_map(|(slot, stack)| host.item_to_snbt(&stack).map(|text| (slot, text)))
                .collect();
            let mut own = load_own(host, player);
            own.states.retain(|s| s.index != index);
            own.states.push(State { index, slots });
            store_own(host, player, &own)
        },
    );
    let load = view.play_to_server_typed::<LoadState>(
        PayloadId("not_enough_items:load_state".into()),
        |value, cx| {
            let (player, host) = admit(cx, Feature::SaveState)?;
            let index = state_index(value.index)?;
            let own = load_own(host, player);
            let Some(state) = own.states.into_iter().find(|s| s.index == index) else {
                return Ok(());
            };
            clear_inventory(host, player);
            for (slot, text) in state.slots {
                if slot < INVENTORY_SLOTS
                    && let Some(stack) = host.item_from_snbt(&text)
                {
                    let _ = player.set_inventory_slot(host, slot, Some(stack));
                }
            }
            Ok(())
        },
    );
    let granted = view.play_to_client_typed::<Granted>(
        PayloadId("not_enough_items:granted".into()),
        |value, _cx| {
            if let Ok(mut features) = GRANTED.lock() {
                *features = value.features;
            }
            Ok(())
        },
    );
    let _ = SENDERS.set(Senders {
        give,
        delete_all,
        delete_held,
        creative,
        time,
        rain,
        heal,
        magnet,
        save,
        load,
        granted,
    });
}

/// Checks the sender against the permission list for `feature`; returns the player and the server.
pub(super) fn admit(
    cx: &mut dyn IPayloadContext,
    feature: Feature,
) -> Result<(PlayerRef, &mut dyn ServerHost), String> {
    let player = cx.player().map_err(|e| format!("{e:?}"))?;
    let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
    let entries = server_config(host).entries(feature.key());
    let name = player.name(&*host).unwrap_or_default();
    let op = is_op(host, player);
    if cheat::allows(
        &entries,
        &Sender {
            name: &name,
            op,
            console: false,
        },
    ) {
        Ok((player, host))
    } else {
        Err(format!("{} is not allowed {}", name, feature.key()))
    }
}

/// OP is operator level 2 or the integrated server's owner (`isSingleplayerOwner`).
fn is_op(host: &dyn ServerHost, player: PlayerRef) -> bool {
    player
        .permission_level(host)
        .is_some_and(|level| level >= OP_LEVEL)
        || player.is_singleplayer_owner(host)
}

fn clear_inventory(host: &mut dyn ServerHost, player: PlayerRef) {
    for (slot, _) in player.inventory_slots(&*host).unwrap_or_default() {
        let _ = player.set_inventory_slot(host, slot, None);
    }
}

/// The player's saved flags and states; empty when none are saved or they do not read.
fn load_own(host: &dyn ServerHost, player: PlayerRef) -> Own {
    let Some(data) = player.persistent_data(host) else {
        return Own::default();
    };
    match data.get(&KEY.into()) {
        Some(Tag::Compound(own)) => machine::load::<Own>(own).unwrap_or_default(),
        _ => Own::default(),
    }
}

/// Saves the flags and states with the player, beside what other mods keep there.
fn store_own(host: &mut dyn ServerHost, player: PlayerRef, own: &Own) -> Result<(), String> {
    let mut data = player.persistent_data(&*host).ok_or("no player data")?;
    let mut stored = Compound::default();
    machine::store(&mut stored, own);
    data.insert(KEY.into(), Tag::Compound(stored));
    player
        .set_persistent_data(host, data)
        .map_err(|_| "the player's data was not saved".to_string())
}

fn state_index(index: u8) -> Result<u8, String> {
    if index < cheat::STATES {
        Ok(index)
    } else {
        Err("no such state".into())
    }
}

fn server_config(host: &dyn ServerHost) -> ServerConfig {
    match ConfigPath::new(config::SERVER_FILE) {
        Ok(path) => host
            .config_files()
            .read(&path)
            .map(|bytes| ServerConfig::parse(&String::from_utf8_lossy(&bytes)))
            .unwrap_or_default(),
        Err(_) => ServerConfig::default(),
    }
}

/// The server tells a joining player what it may do (packet 10 in the original, answered at login), and puts
/// the player's magnet back on if it was on when they left.
pub fn on_login(host: &mut dyn ServerHost, uuid: u128) {
    let Some(senders) = SENDERS.get() else {
        return;
    };
    let Some(player) = host.player(uuid) else {
        return;
    };
    let own = load_own(host, player);
    if own.magnet
        && let Ok(mut on) = MAGNET.lock()
    {
        on.retain(|p| p.uuid() != uuid);
        on.push(player);
    }
    let name = player.name(&*host).unwrap_or_default();
    let granted = cheat::granted(
        &server_config(host),
        &Sender {
            name: &name,
            op: is_op(host, player),
            console: false,
        },
    );
    let value = Granted {
        features: granted.iter().map(|f| f.key().to_string()).collect(),
    };
    let _ = senders.granted.send(host, player, &value);
}

/// Deletes the stack on the player's cursor, or one of it.
fn delete_held(host: &mut dyn ServerHost, uuid: u128, one: bool) {
    let Some(menu) = host
        .player(uuid)
        .and_then(|player| player.container_menu(&*host))
    else {
        return;
    };
    if !one {
        menu.discard_carried(host);
        return;
    }
    let cursor = menu.cursor();
    if let Some(resource) = cursor.resource(host) {
        let _ = host.transaction(|host, tx| {
            cursor.extract(host, tx, &resource, 1);
            Ok::<_, ()>(())
        });
    }
}

/// The magnet runs on the server tick for the players who have it on (ServerHandler.updateMagneticPlayer).
pub fn server_tick(host: &mut dyn ServerHost) {
    let held = HELD
        .lock()
        .map(|mut h| std::mem::take(&mut *h))
        .unwrap_or_default();
    for (uuid, one) in held {
        delete_held(host, uuid, one);
    }
    let players: Vec<PlayerRef> = match MAGNET.lock() {
        Ok(mut on) => {
            on.retain(|p| p.level(&*host).is_some());
            on.clone()
        }
        Err(_) => return,
    };
    for player in players {
        let (Some(level), Some(at)) = (player.level(&*host), player.entity().position(&*host))
        else {
            continue;
        };
        let min = [at[0] - 16.0, at[1] - 8.0, at[2] - 16.0];
        let max = [at[0] + 16.0, at[1] + 8.0, at[2] + 16.0];
        for entity in level.entities_in(&*host, min, max).unwrap_or_default() {
            let Some(item) = host.item_entity(entity) else {
                continue;
            };
            if item.pickup_delay(&*host).unwrap_or(1) > 0 {
                continue;
            }
            let (Some(pos), Some(vel)) = (entity.position(&*host), entity.velocity(&*host)) else {
                continue;
            };
            if let Some(next) = cheat::magnet_velocity(at, pos, vel) {
                entity.set_velocity(host, next);
            }
        }
    }
}

/// Whether the server granted `feature` at login. False until the server answers.
pub fn allowed(feature: Feature) -> bool {
    GRANTED
        .lock()
        .is_ok_and(|features| features.iter().any(|f| f == feature.key()))
}

/// Queues a utility button's request for the next client tick (`flush`).
pub fn queue(request: Request) {
    if let Ok(mut queue) = QUEUE.lock() {
        queue.push(request);
    }
}

/// Sends the queued requests; called from `client_tick_pre`.
pub fn flush(host: &mut dyn ClientHost) {
    let pending: Vec<Request> = QUEUE
        .lock()
        .map(|mut q| std::mem::take(&mut *q))
        .unwrap_or_default();
    for request in pending {
        send(host, request);
    }
}

/// The client's give: the whole stack as SNBT and the count, sent to the server (packet 1, `NEICPH.sendSpawnItem`).
pub fn give(host: &mut dyn ClientHost, stack: &ItemStack, count: u32) {
    let Some(text) = host.item_to_snbt(stack) else {
        return;
    };
    if let Some(senders) = SENDERS.get() {
        let _ = senders.give.send(
            host,
            &Give {
                stack: text,
                count: count as i32,
            },
        );
    }
}

fn send(host: &mut dyn ClientHost, request: Request) {
    let Some(senders) = SENDERS.get() else {
        return;
    };
    let confirm = Confirm { confirm: true };
    let _ = match request {
        Request::Delete => senders.delete_all.send(host, &confirm),
        Request::DeleteHeld { one } => senders.delete_held.send(host, &DeleteHeld { one }),
        Request::Creative => senders.creative.send(host, &confirm),
        Request::Rain => senders.rain.send(host, &confirm),
        Request::Magnet => senders.magnet.send(host, &confirm),
        Request::Time(hour) => senders.time.send(host, &SetTime { hour: hour as i32 }),
        Request::Heal => senders.heal.send(host, &confirm),
        Request::Save(index) => senders.save.send(host, &SaveState { index }),
        Request::Load(index) => senders.load.send(host, &LoadState { index }),
    };
}
