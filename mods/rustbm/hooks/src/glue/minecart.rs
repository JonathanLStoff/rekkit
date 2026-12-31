use super::blast;
<<<<<<< HEAD
=======
use rustbm::blasts::{Act, Source};
use rustbm::explosive::Kind;
use rustbm::fragment::Fate;
use rustbm::minecart::{Cart, has_cart};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Game, Stack, machine};
use rustbm::blasts::{Act, Source};
use rustbm::explosive::Kind;
use rustbm::fragment::Fate;
use rustbm::minecart::{Cart, has_cart};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock, PoisonError};

const VANILLA_MINECART: &str = "minecraft:minecart";

const PLAIN_RAIL: &str = "minecraft:rail";

const RAILS: [&str; 4] = [
    "minecraft:rail",
    "minecraft:powered_rail",
    "minecraft:detector_rail",
    "minecraft:activator_rail",
];
const AIR: &str = "minecraft:air";
const FLINT_AND_STEEL: &str = "minecraft:flint_and_steel";

const RAIL_TOP: f64 = 0.0625;

const DROP_REACH: f64 = 2.5;

const CLICK: i32 = 1000;

static CART: AttachmentType<Option<Cart>> = AttachmentType {
    namespace: "rustbm",
    name: "explosive_cart",
    default: Option::<Cart>::default,
    codec: Some(AttachmentCodec {
        encode: |cart| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, cart);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

#[derive(Clone, Copy)]
struct Last {
    pos: [f64; 3],
    cart: Cart,
}

static LAST: Mutex<BTreeMap<u128, Last>> = Mutex::new(BTreeMap::new());

static DEFUSED: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());
static EXPLODE: OnceLock<ParticleKey> = OnceLock::new();
static SMOKE: OnceLock<ParticleKey> = OnceLock::new();

fn item_name(kind: Kind) -> String {
    format!(
        "rustbm:{}_minecart",
        kind.block().trim_end_matches("_explosives")
    )
}

fn block_name(kind: Kind) -> String {
    format!("rustbm:{}", kind.block())
}

pub fn register(r: &mut dyn Registrar) {
    EXPLODE.get_or_init(|| r.particle_key("minecraft:explosion_emitter"));
    SMOKE.get_or_init(|| r.particle_key("minecraft:large_smoke"));
    for kind in Kind::ALL.into_iter().filter(|&kind| has_cart(kind)) {
        let item = r.item_key(&item_name(kind));
        let shown = r.block_key(&block_name(kind));
        r.item_part(item, CartItem { kind, shown });
    }
}

pub struct CartItem {
    kind: Kind,
    shown: BlockKey,
}

#[mod_api::horizon_part]
impl ItemPart for CartItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        place(host, self, event)
    }

    fn dispense_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenseItemEvent<'_>,
    ) -> Option<Dispensed> {
        dispense(host, self, event)
    }
}

fn is_rail(block: &str) -> bool {
    RAILS.contains(&block)
}

fn place(
    host: &mut dyn ServerHost,
    part: &CartItem,
    event: &UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let pos = event.pos;
    if !is_rail(&game.native_block(pos)) {
        return None;
    }
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + RAIL_TOP,
        f64::from(pos[2]) + 0.5,
    ];

    summon(game.host, at, part)?;
    if !game.is_creative() {
        game.consume_held();
    }
    Some(InteractionResult::Success)
}

fn dispense(
    host: &mut dyn ServerHost,
    part: &CartItem,
    event: &DispenseItemEvent<'_>,
) -> Option<Dispensed> {
    let level = host.level(event.dimension)?;
    let [nx, ny, nz] = event.facing.normal();
    let [x, y, z] = event.pos;
    let front = [x + nx, y + ny, z + nz];
    let below = [front[0], front[1] - 1, front[2]];
    let (block, under) = {
        let game = Game::at(host, level);
        (game.native_block(front), game.native_block(below))
    };
    let rail_y = if is_rail(&block) {
        front[1]
    } else if block == AIR && is_rail(&under) {
        front[1] - 1
    } else {
        return None;
    };
    let at = [
        f64::from(x) + 0.5 + f64::from(nx) * 1.125,
        f64::from(rail_y) + RAIL_TOP,
        f64::from(z) + 0.5 + f64::from(nz) * 1.125,
    ];
    summon(host, at, part)?;
    Some((event.stack.clone().shrink(1), CLICK))
}

fn summon(host: &mut dyn ServerHost, at: [f64; 3], part: &CartItem) -> Option<()> {
    let dimension = host.dimension();
    let state = Cart::new(part.kind);
    let entity = host.summon(dimension, VANILLA_MINECART, at, Compound::default())?;
    let cart = host.entity(entity)?;
    let shown = host.block_state_default(part.shown);
    let minecart = host.minecart(cart);
    let (Some(shown), Some(minecart)) = (shown, minecart) else {
        cart.discard(host);
        return None;
    };
    if !minecart.set_custom_display_block(host, Some(shown)) {
        cart.discard(host);
        return None;
    }
    put(host, cart, state);
    Some(())
}

fn held_by(host: &mut dyn ServerHost, cart: EntityRef) -> Option<Cart> {
    match CART.get_existing(host, Holder::Entity(cart.id())) {
        Ok(state) => state.flatten(),
        Err(error) => {
            log::error!("a minecart's state was not read: {error:?}");
            None
        }
    }
}

fn put(host: &mut dyn ServerHost, cart: EntityRef, value: Cart) {
    if let Err(error) = CART.set(host, Holder::Entity(cart.id()), Some(value)) {
        log::error!("a minecart's state was not saved: {error:?}");
    }
}

pub fn defuse(host: &mut dyn ServerHost, id: i32) -> bool {
    let Some(cart) = u32::try_from(id).ok().and_then(|id| host.entity(id)) else {
        return false;
    };

    let ours = cart.uuid(host).is_some_and(|uuid| {
        let ours = LAST
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(&uuid);
        if ours {
            DEFUSED
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(uuid);
        }
        ours
    });
    let Some(mut state) = held_by(host, cart) else {
        return ours;
    };
    state.primed = false;
    state.fuse = state.kind.fuse();
    put(host, cart, state);
    true
}

pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if event.kind != VANILLA_MINECART {
        return;
    }
    if let Some(cart) = host.entity(event.entity) {
        before_tick(host, cart, event.dimension);
    }
}

fn before_tick(host: &mut dyn ServerHost, cart: EntityRef, dimension: &str) {
    let Some(mut state) = held_by(host, cart) else {
        return;
    };
    let (Some(uuid), Some(pos), Some(level)) = (
        cart.uuid(host),
        cart.position(&*host),
        host.level(dimension),
    ) else {
        return;
    };
    let before = state;
    if DEFUSED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&uuid)
    {
        state.primed = false;
        state.fuse = state.kind.fuse();
    }
    let cell = pos.map(|c| c.floor() as i32);
    let powered = {
        let game = Game::at(host, level);
        game.native_block(cell) == PLAIN_RAIL && game.native_neighbor_signal(cell) > 0
    };
    let mut acts = Vec::new();
    let fate = state.tick(pos, powered, &mut acts);
    if matches!(fate, Fate::Gone) {
        LAST.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&uuid);
        cart.discard(host);
    } else {
        if state != before {
            put(host, cart, state);
        }
        LAST.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(uuid, Last { pos, cart: state });
    }
    for act in acts {
        match act {
            Act::Particles { name, at, motion } => particles(host, level, name, at, motion),
            Act::Next { what, at, .. } => blast::start(dimension, what, Source::default(), at),
            _ => {}
        }
    }
}

fn particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    name: &str,
    at: [f64; 3],
    motion: [f64; 3],
) {
    let key = if name == "hugeexplosion" {
        EXPLODE.get()
    } else {
        SMOKE.get()
    };
    if let Some(&key) = key {
        let options = ParticleOptions::simple(key);
        level.send_particles(host, &options, None, at, motion, 1.0, 0);
    }
}

pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let cart = host.entity(event.entity as u32)?;
    let mut state = held_by(host, cart)?;
    let player = host.acting_player()?.uuid();
    let game = Game::new(host)?.with_player(player, event.stack);
    let held = game
        .held()
        .map(|stack| stack.item.clone())
        .unwrap_or_default();
    drop(game);
    if held == "rustbm:tracker" {
        return None;
    }
    if held != FLINT_AND_STEEL {
        return Some(InteractionResult::Fail);
    }
    state.primed = true;
    put(host, cart, state);
    Some(InteractionResult::Success)
}

pub fn joined(host: &mut dyn ServerHost, entity: u32) -> bool {
    let Some(item_entity) = host.entity(entity) else {
        return false;
    };
    let Some(item) = host.item_entity(item_entity) else {
        return false;
    };
    let Some(lying) = item.stack(&*host) else {
        return false;
    };
    let Some(pos) = item_entity.position(&*host) else {
        return false;
    };
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if game.stack(&lying).item != VANILLA_MINECART {
        return false;
    }
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let distance = |l: &Last| (l.pos[0] - pos[0]).hypot(l.pos[2] - pos[2]);
    let found = last
        .iter()
        .filter(|(_, l)| distance(l) < DROP_REACH && (l.pos[1] - pos[1]).abs() < DROP_REACH)
        .filter(|(uuid, _)| game.host.entity_by_uuid(EntityUuid(**uuid)).is_none())
        .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
        .map(|(uuid, _)| *uuid);
    let Some(uuid) = found else {
        return false;
    };
    let Some(old) = last.remove(&uuid) else {
        return false;
    };
    drop(last);
    if !old.cart.primed {
        let at = old.pos.map(|v| v.floor() as i32);
        game.pop_resource(
            at,
            Stack {
                item: item_name(old.cart.kind),
                count: 1,
                damage: 0,
                extra: None,
            },
        );
    }
    true
}
