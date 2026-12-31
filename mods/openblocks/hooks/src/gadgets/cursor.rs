//! The cursor in the world. A click in the air reaches the stored block as the player's own click
//! on it: the server allows one ([`ALLOWED`]), and the client then sends it. So the block's use has
//! a real player, whom it can show its screen.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::gadgets::cursor::{cost, distance, in_reach, side_of};
use ox::transport::elevator_teleport::{level_of, points};
use rekkit_hooks::game::Game;

const CURSOR: &str = "openblocks:cursor";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const AIR: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
/// The reach the engine adds for a screen that is open already.
const OPEN_SCREEN: f64 = 4.0;

/// The block a cursor stores.
#[derive(Clone, Debug, PartialEq)]
struct Link {
    dimension: String,
    pos: [i32; 3],
    side: u8,
}

struct Click {
    link: Link,
    offhand: bool,
}

/// Server: the one click from afar each player may make now.
static ALLOWED: LazyLock<Mutex<HashMap<u128, [i32; 3]>>> = LazyLock::new(Mutex::default);
/// Server: who holds a cursor, whose screens stay open at any distance.
static HOLDERS: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Mutex::default);
/// Client: the clicks to send once the server has heard of the one in the air.
static CLICKS: Mutex<Vec<Click>> = Mutex::new(Vec::new());

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let cursor = r.item_key(CURSOR);
    r.item_part(cursor, Cursor);
}

struct Cursor;

#[mod_api::horizon_part]
impl ItemPart for Cursor {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            store(host, event);
        }
        Some(InteractionResult::Success)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                allow(host, event);
            }
            HostSide::Client(host) => {
                let link = host
                    .local_player()
                    .and_then(|player| aimed(host, player, event.stack));
                if let Some((link, _)) = link {
                    let offhand = event.hand == Hand::Off;
                    lock(&CLICKS).push(Click { link, offhand });
                }
            }
        }
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }
}

fn store(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<()> {
    let level = host.level(host.dimension())?;
    let dimension = level.dimension().id(&*host)?;
    let side = side_of(event.face)?;
    let mut data = custom_data(event.stack).unwrap_or_default();
    data.insert("dimension".into(), Tag::String(dimension.as_str().into()));
    for (key, at) in ["x", "y", "z"].into_iter().zip(event.pos) {
        data.insert(key.into(), Tag::Int(at));
    }
    data.insert("side".into(), Tag::Int(side.into()));
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    let hand = ItemPlace::PlayerHand {
        player: event.player,
        hand: event.hand,
    };
    let stored = host.transaction(|host, tx| {
        let done = hand.edit(host, tx, |stack| {
            if let Err(error) = stack.apply_components(&patch) {
                log::error!("{CURSOR}: the block was not stored: {error:?}");
            }
        });
        if done { Ok(()) } else { Err(()) }
    });
    stored.ok()
}

fn custom_data(stack: &ItemStack) -> Option<Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }
}

/// None without a stored block, also when the data is not a cursor's.
fn link(stack: &ItemStack) -> Option<Link> {
    let data = custom_data(stack)?;
    let int = |key: &str| match data.get(&key.into()) {
        Some(&Tag::Int(value)) => Some(value),
        _ => None,
    };
    let Some(Tag::String(dimension)) = data.get(&"dimension".into()) else {
        return None;
    };
    Some(Link {
        dimension: dimension.to_string().ok()?,
        pos: [int("x")?, int("y")?, int("z")?],
        side: u8::try_from(int("side")?).ok().filter(|&side| side < 6)?,
    })
}

/// The stored block and how far it is, when the player is in its dimension and near enough.
fn aimed(host: &dyn Host, player: PlayerRef, stack: &ItemStack) -> Option<(Link, f64)> {
    let link = link(stack)?;
    if player.level(host)?.dimension().id(host)? != link.dimension {
        return None;
    }
    let far = distance(player.entity().position(host)?, link.pos);
    in_reach(far, settings().cursor.cursor_max_distance).then_some((link, far))
}

/// What the click costs this player: None when they cannot pay it.
fn price(host: &dyn Host, player: PlayerRef, far: f64) -> Option<i32> {
    if player.is_creative(host)? {
        return Some(0);
    }
    let experience = player.experience(host)?;
    let price = cost(far);
    (price <= points(experience.level, experience.progress)).then_some(price)
}

fn allow(host: &mut dyn ServerHost, event: &UseItemEvent<'_>) -> Option<()> {
    lock(&ALLOWED).remove(&event.player);
    let player = host.player(event.player)?;
    let (link, far) = aimed(&*host, player, event.stack)?;
    let level = player.level(&*host)?;
    let game = Game::at(host, level);
    if !game.is_loaded(link.pos) || AIR.contains(&game.native_block(link.pos).as_str()) {
        return None;
    }
    price(&*game.host, player, far)?;
    lock(&ALLOWED).insert(event.player, link.pos);
    None
}

pub fn client_tick_post(host: &mut dyn ClientHost) {
    let clicks = std::mem::take(&mut *lock(&CLICKS));
    for Click { link, offhand } in clicks {
        host.send_use_item_on(link.pos, link.side, offhand);
    }
}

pub fn block_interaction_range(event: &mut BlockInteractionRangeEvent) {
    let BlockPos { x, y, z } = event.pos;
    let holds = || lock(&HOLDERS).contains(&event.player);
    if lock(&ALLOWED).get(&event.player) == Some(&[x, y, z])
        || (event.buffer >= OPEN_SCREEN && holds())
    {
        event.within = true;
    }
}

/// The click from afar has come. The block is used whether or not the player sneaks, and the
/// cursor stores nothing.
pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let click = event.click;
    {
        let mut allowed = lock(&ALLOWED);
        if allowed.get(&click.player) != Some(&click.pos) {
            return;
        }
        allowed.remove(&click.player);
    }
    if pay(host, click).is_none() {
        event.cancelled = true;
        return;
    }
    *event.use_block = TriState::True;
    *event.use_item = TriState::False;
}

fn pay(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<()> {
    let player = host.player(click.player)?;
    let (_, far) = aimed(&*host, player, click.stack?)?;
    let price = price(&*host, player, far)?;
    if price > 0 {
        let experience = player.experience(&*host)?;
        let had = points(experience.level, experience.progress);
        let (level, into) = level_of(had - price);
        player.set_experience_levels(host, level);
        player.set_experience_points(host, into);
    }
    Some(())
}

pub fn player_tick_pre(host: &HostSide, player: PlayerRef) {
    let HostSide::Server(host) = host else {
        return;
    };
    let living = host.living(player.entity());
    let holds = [Hand::Main, Hand::Off].into_iter().any(|hand| {
        let held = living.and_then(|living| living.hand_item(&**host, hand));
        held.is_some_and(|stack| stack.item().id(&**host) == CURSOR)
    });
    if holds {
        lock(&HOLDERS).insert(player.uuid());
    } else if lock(&HOLDERS).remove(&player.uuid()) {
        lock(&ALLOWED).remove(&player.uuid());
    }
}

/// Nothing carries over into the next world.
pub fn stopped() {
    lock(&ALLOWED).clear();
    lock(&HOLDERS).clear();
    lock(&CLICKS).clear();
}
