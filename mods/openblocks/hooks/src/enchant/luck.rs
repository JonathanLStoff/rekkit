//! The luck of each player (`FlimFlamEnchantmentsHandler`): saved with them, lowered by hits, and
//! looked at in each of their ticks. In the middle of a hit the game shows nobody's things, so the
//! levels are read before it and its rolls are taken off at the next tick.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::enchant::luck::{ID, Rolls, Unlucky, unlucky};
use ox::enchant::store::Timer;

use super::registry;

const PLAYER: &str = "minecraft:player";
const BOOK: &str = "minecraft:enchanted_book";
const ARMOUR: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];
const VALUE: &str = "value";

/// 0 after a death, as in the original.
static LUCK: AttachmentType<i32> = AttachmentType {
    namespace: "openblocks",
    name: "luck",
    default: i32::default,
    codec: Some(AttachmentCodec {
        encode: |luck| {
            let mut out = Compound::new();
            out.insert(VALUE.into(), Tag::Int(*luck));
            Ok(out)
        },
        decode: |read| {
            Ok(match read.get(&VALUE.into()) {
                Some(&Tag::Int(luck)) => luck,
                _ => 0,
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// What of a player is not saved.
#[derive(Default)]
struct Known {
    uuid: u128,
    timer: Timer,
    /// The levels of the enchantment on what they hold, and on all they wear.
    tool: u32,
    armour: u32,
    /// The rolls of hits since their last tick.
    hits: Vec<Rolls>,
}

static KNOWN: Mutex<BTreeMap<u32, Known>> = Mutex::new(BTreeMap::new());

fn known() -> MutexGuard<'static, BTreeMap<u32, Known>> {
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// 0 while the enchantment is off: then nobody has any.
pub fn luck(host: &mut dyn ServerHost, player: PlayerRef) -> i32 {
    if !registry::is_on() {
        return 0;
    }
    let luck = LUCK.get_existing(host, Holder::Player(player.uuid()));
    luck.ok().flatten().unwrap_or(0)
}

pub fn set_luck(host: &mut dyn ServerHost, player: PlayerRef, luck: i32) {
    if !registry::is_on() {
        return;
    }
    if let Err(error) = LUCK.set(host, Holder::Player(player.uuid()), luck) {
        log::error!("the luck of a player is not kept: {error:?}");
    }
}

pub fn player_tick_pre(host: &mut dyn ServerHost, player: PlayerRef) {
    if !registry::is_on() || player.entity().is_alive(&*host) == Some(false) {
        return;
    }
    look(&*host, player);
    let before = luck(host, player);
    let (after, chance) = {
        let mut known = known();
        let known = known.entry(player.entity().id()).or_default();
        let mut luck = before;
        for rolls in known.hits.drain(..) {
            let forces;
            (luck, forces) = rolls.take_from(luck);
            known.timer.force_next |= forces;
        }
        (luck, known.timer.tick(luck))
    };
    if after != before {
        set_luck(host, player, after);
    }
    if chance > 0.0 && comes(host, player, chance) {
        karma(host, player, after);
    }
}

fn comes(host: &mut dyn ServerHost, player: PlayerRef, chance: f64) -> bool {
    let level = player.level(&*host);
    let drawn = level.and_then(|level| level.with_random(host, |random| random.next_double()));
    drawn.is_some_and(|drawn| drawn < chance)
}

/// One prank, and its cost.
fn karma(host: &mut dyn ServerHost, player: PlayerRef, luck: i32) {
    let Some(prank) = registry::play_any(host, player, luck) else {
        return;
    };
    let left = luck.saturating_sub(prank.cost);
    set_luck(host, player, left);
    log::debug!("flim-flammed with {}, current luck: {left}", prank.key);
    if !prank.silent {
        let _ = player.tell(host, Text::translate("openblocks.flim_flammed", vec![]));
    }
}

/// Reads the levels of a player for the hits to come.
fn look(host: &dyn ServerHost, player: PlayerRef) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let level = |slot| {
        let stack = living.equipment(host, slot);
        stack.map_or(0, |stack| level_of(host, &stack))
    };
    let tool = level(EquipmentSlot::MainHand);
    let armour = ARMOUR.into_iter().map(level).sum();
    let mut known = known();
    let known = known.entry(player.entity().id()).or_default();
    known.uuid = player.uuid();
    known.tool = tool;
    known.armour = armour;
}

/// On a book it counts as well.
fn level_of(host: &dyn Host, stack: &ItemStack) -> u32 {
    let mut enchantments = stack.enchantments();
    if enchantments.is_empty() && stack.item().id(host) == BOOK {
        enchantments = stack.stored_enchantments();
    }
    let ours = enchantments.into_iter().find(|(id, _)| id == ID);
    ours.map_or(0, |(_, level)| level)
}

/// The attacker may have taken something else in hand since their last tick.
pub fn attack_entity(host: &dyn ServerHost, event: &AttackEntityEvent<'_>) {
    if event.kind == PLAYER
        && registry::is_on()
        && let Some(attacker) = host.players().acting_player()
    {
        look(host, attacker);
    }
}

pub fn living_damage_post(level: &mut dyn LevelRandomHost, event: &LivingDamagePostEvent<'_>) {
    if event.kind != PLAYER || event.source.causing == event.entity || !registry::is_on() {
        return;
    }
    let (attacker, victim) = (event.source.causing as u32, event.entity as u32);
    let mut known = known();
    // Only players are known.
    let Some((tool, armour)) = known
        .get(&attacker)
        .and_then(|attacker| Some((attacker.tool, known.get(&victim)?.armour)))
    else {
        return;
    };
    let Some((who, count)) = unlucky(tool, armour) else {
        return;
    };
    let rolls = level.with_random(|random| {
        Rolls::roll(count, |bound| random.next_int_bound(bound).unwrap_or(0))
    });
    let who = match who {
        Unlucky::Attacker => attacker,
        Unlucky::Victim => victim,
    };
    if let (Some(rolls), Some(known)) = (rolls, known.get_mut(&who)) {
        known.hits.push(rolls);
    }
}

/// The dead come back as new ones.
pub fn player_clone(event: &PlayerCloneEvent<'_>) {
    known().retain(|_, known| known.uuid != event.player);
}

pub fn left(player: u32) {
    known().remove(&player);
}

pub fn server_stopped() {
    known().clear();
}
