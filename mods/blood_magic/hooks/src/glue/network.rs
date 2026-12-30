#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use blood_magic::network::{Binding, SoulNetwork, bind_if_unbound};
use blood_magic::world::Owner;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;
use rekkit_hooks::game::seen;
use rekkit_hooks::machine;

const NAMESPACE: &str = "blood_magic:";

const ORB_SUFFIX: &str = "blood_orb";
const OVERWORLD: &str = "minecraft:overworld";
const OWNER: &str = "owner";
const OWNER_NAME: &str = "owner_name";

const STORES: &str = "Stores raw Life Essence";
pub(super) const CURRENT_OWNER: &str = "Current Owner: ";

pub(super) const GREY: u32 = 0xFFAA_AAAA;

const MAGIC: &str = "minecraft:magic";
const KILL_DAMAGE: f32 = 1000.0;

const DEATH_HEALTH: f32 = 5.0e-4;

static TABLE: AttachmentType<SoulNetwork> = AttachmentType {
    namespace: "blood_magic",
    name: "soul_network",
    default: SoulNetwork::default,
    codec: Some(AttachmentCodec {
        encode: |table| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, table);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

static LIVE: Mutex<Option<SoulNetwork>> = Mutex::new(None);

static DIRTY: AtomicBool = AtomicBool::new(false);

pub fn register(_r: &mut dyn Registrar) {}

pub fn read<R>(read: impl FnOnce(&SoulNetwork) -> R) -> Option<R> {
    let live = LIVE.lock().ok()?;
    live.as_ref().map(read)
}

pub fn update<R>(change: impl FnOnce(&mut SoulNetwork) -> R) -> Option<R> {
    let mut live = LIVE.lock().ok()?;
    let out = live.as_mut().map(change)?;
    DIRTY.store(true, Ordering::Relaxed);
    Some(out)
}

pub fn take() -> Option<SoulNetwork> {
    let mut live = LIVE.lock().ok()?;
    live.as_mut().map(std::mem::take)
}

pub fn put_back(table: SoulNetwork, changed: bool) {
    if let Ok(mut live) = LIVE.lock() {
        *live = Some(table);
    }
    if changed {
        DIRTY.store(true, Ordering::Relaxed);
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    if level.dimension_id() != OVERWORLD {
        return;
    }
    if LIVE.lock().is_ok_and(|live| live.is_none()) {
        match TABLE.get_existing(host, Holder::Level) {
            Ok(saved) => {
                if let Ok(mut live) = LIVE.lock()
                    && live.is_none()
                {
                    *live = Some(saved.unwrap_or_default());
                }
            }

            Err(error) => log::error!("the soul network was not read: {error:?}"),
        }
    }
    save(host);
}

fn save(host: &mut dyn ServerHost) {
    if !DIRTY.swap(false, Ordering::Relaxed) {
        return;
    }
    let Some(table) = LIVE.lock().ok().and_then(|live| live.clone()) else {
        return;
    };
    if let Err(error) = TABLE.set(host, Holder::Level, table) {
        DIRTY.store(true, Ordering::Relaxed);
        log::error!("the soul network was not saved: {error:?}");
    }
}

pub fn stopped(host: &mut dyn ServerHost) {
    save(host);
    if let Ok(mut live) = LIVE.lock() {
        *live = None;
    }
    DIRTY.store(false, Ordering::Relaxed);
}

pub fn owner_of(stack: &ItemStack) -> Option<Binding> {
    let data = bridge::custom_data(stack);
    let owner = data.get(OWNER)?.parse::<Owner>().ok()?;
    Some(Binding {
        owner,
        name: data.get(OWNER_NAME).cloned().unwrap_or_default(),
    })
}

pub fn bind(stack: &mut ItemStack, item: &str, player: Owner, name: &str, allowed: bool) -> bool {
    if !item.starts_with(NAMESPACE) {
        return false;
    }
    let mut slot = owner_of(stack);
    let fresh = slot.is_none();
    let bound = bind_if_unbound(&mut slot, player, name, allowed);
    if let Some(binding) = slot.as_ref().filter(|_| fresh) {
        let entries = HashMap::from([
            (OWNER.to_owned(), binding.owner.to_string()),
            (OWNER_NAME.to_owned(), binding.name.clone()),
        ]);
        bridge::set_custom_data(stack, &entries, None);
    }
    bound
}

pub(super) fn charge(game: &mut Game<'_>, owner: Owner, cost: i32) -> bool {
    let Some(paid) = update(|net| net.syphon(owner, cost)) else {
        return false;
    };
    if !paid && !game.is_creative() {
        hurt(game, cost as f32 / 100.0);
    }
    true
}

pub(super) fn hurt(game: &mut Game<'_>, amount: f32) {
    let Some(player) = game.player() else {
        return;
    };
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let Some(health) = living.health(&*game.host) else {
        return;
    };
    let left = health - amount;
    if left <= DEATH_HEALTH {
        entity.hurt(&mut *game.host, MAGIC, KILL_DAMAGE, None, None);
    } else {
        living.set_health(&mut *game.host, left);
    }
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let item = seen(host, event.stack).item;
    if !(item.starts_with(NAMESPACE) && item.ends_with(ORB_SUFFIX)) {
        return;
    }
    event.lines.push((Text::literal(STORES), GREY));
    if let Some(binding) = owner_of(event.stack) {
        event.lines.push((
            Text::literal(format!("{CURRENT_OWNER}{}", binding.name)),
            GREY,
        ));
    }
}
