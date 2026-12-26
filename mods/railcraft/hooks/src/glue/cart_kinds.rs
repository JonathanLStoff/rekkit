//! Railcraft's own carts. An item used on a rail summons the game's minecart with our kind and shown block.
//! A broken cart drops its own item (`EntityCartTank`, `EntityCartEnergy`, `CartBase`); the gift and pumpkin
//! carts explode on their triggers; anchors hold chunks while they burn ender pearls.

use super::{bore, work_carts};
use mod_api::*;
use rail::loader::{EnergyCart, FluidTank};
use rekkit_hooks::{Game, Stack, bridge, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The tunnel bore: its head, fuel, ballast and rails (`glue::bore`).
    Bore,
    Tank,
    /// The loader tier: 1 BatBox, 2 MFE, 3 MFSU.
    Energy(u32),
    Work,
    Anchor {
        personal: bool,
    },
    Gift,
    Pumpkin,
}

pub struct Kind {
    pub item: &'static str,
    /// The block the cart shows.
    pub shown: &'static str,
    /// The IC2 block shown instead when IC2 is loaded.
    pub ic2: Option<&'static str>,
    pub role: Role,
}

/// Tank cart capacity (`RailcraftConfig.getTankCartCapacity`, 16000 mB).
pub const TANK_MB: f32 = 16000.0;
/// One bucket of liquid.
pub const BUCKET_MB: f32 = 1000.0;
/// Anchor fuel: 12 hours per ender pearl (`anchors.refuel` and `anchors.personal.refuel` default 12).
const REFUEL_TICKS: u64 = 12 * 72_000;
/// A personal anchor lets go after its owner is offline this long (`ticksSincePlayerLogged > 6000`).
const PERSONAL_OFFLINE_TICKS: u32 = 6000;
const VANILLA_MINECART: &str = "minecraft:minecart";

pub static KINDS: [Kind; 12] = [
    Kind {
        item: "railcraft:tank_cart",
        shown: "railcraft:cart_tank",
        ic2: None,
        role: Role::Tank,
    },
    Kind {
        item: "railcraft:batbox_cart",
        shown: "railcraft:cart_energy",
        ic2: Some("inrustrialcraft_2:batbox"),
        role: Role::Energy(1),
    },
    Kind {
        item: "railcraft:mfe_cart",
        shown: "railcraft:cart_energy",
        ic2: Some("inrustrialcraft_2:mfe"),
        role: Role::Energy(2),
    },
    Kind {
        item: "railcraft:mfsu_cart",
        shown: "railcraft:cart_energy",
        ic2: Some("inrustrialcraft_2:mfsu"),
        role: Role::Energy(3),
    },
    Kind {
        item: "railcraft:work_cart",
        shown: "minecraft:crafting_table",
        ic2: None,
        role: Role::Work,
    },
    Kind {
        item: "railcraft:gift_cart",
        shown: "railcraft:cart_gift",
        ic2: None,
        role: Role::Gift,
    },
    Kind {
        item: "railcraft:pumpkin_cart",
        shown: "minecraft:pumpkin",
        ic2: None,
        role: Role::Pumpkin,
    },
    Kind {
        item: "railcraft:anchor_cart",
        shown: "railcraft:cart_anchor",
        ic2: None,
        role: Role::Anchor { personal: false },
    },
    Kind {
        item: "railcraft:personal_anchor_cart",
        shown: "railcraft:cart_anchor_personal",
        ic2: None,
        role: Role::Anchor { personal: true },
    },
    Kind {
        item: work_carts::RELAYER_ITEM,
        shown: "railcraft:cart_track_relayer",
        ic2: None,
        role: Role::Work,
    },
    Kind {
        item: bore::ITEM,
        shown: "railcraft:cart_bore_iron",
        ic2: None,
        role: Role::Bore,
    },
    Kind {
        item: work_carts::UNDERCUTTER_ITEM,
        shown: "railcraft:cart_undercutter",
        ic2: None,
        role: Role::Work,
    },
];

fn kind_of(item: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.item == item)
}

/// What a cart made by this mod holds, kept on the cart only.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Contents {
    pub item: String,
    pub liquid: Option<String>,
    pub amount: f32,
    pub energy: f32,
    /// Anchor: ticks of fuel left, ender pearls in its fuel slot, the chunks it holds, its placer and
    /// the ticks since that player was last online.
    pub fuel: u64,
    pub pearls: u32,
    /// Work cart: the nine grid cells, row by row (`cart_menus`).
    pub grid: Vec<Option<super::cart_menus::Held>>,
    pub chunks: Vec<[i32; 2]>,
    pub owner: Option<u128>,
    pub offline: u32,
}

static CONTENTS: AttachmentType<Contents> = AttachmentType {
    namespace: "railcraft",
    name: "cart_kind",
    default: Contents::default,
    codec: Some(AttachmentCodec {
        encode: |contents| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, contents);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

pub fn held_by(host: &mut dyn ServerHost, cart: EntityRef) -> Option<Contents> {
    CONTENTS
        .get_existing(host, Holder::Entity(cart.id()))
        .ok()
        .flatten()
}

pub fn put(host: &mut dyn ServerHost, cart: EntityRef, value: Option<Contents>) {
    let holder = Holder::Entity(cart.id());
    let kept = match value {
        Some(value) => CONTENTS.set(host, holder, value).map(|_| ()),
        None => CONTENTS.remove(host, holder).map(|_| ()),
    };
    if let Err(error) = kept {
        log::error!("a cart's contents were not saved: {error:?}");
    }
}

/// The item id of one of our carts (`railcraft:tank_cart`), None for any other minecart.
pub fn kind(host: &mut dyn ServerHost, cart: EntityRef) -> Option<&'static str> {
    let item = held_by(host, cart)?.item;
    kind_of(&item).map(|kind| kind.item)
}

pub fn role_of(item: &str) -> Option<Role> {
    kind_of(item).map(|kind| kind.role)
}

/// The tank of a tank cart, as the loaders read it.
pub fn tank(host: &mut dyn ServerHost, cart: EntityRef) -> Option<FluidTank> {
    let held = held_by(host, cart)?;
    if role_of(&held.item)? != Role::Tank {
        return None;
    }
    Some(FluidTank {
        liquid: held.liquid,
        amount: held.amount,
        capacity: TANK_MB,
    })
}

/// Writes a tank's liquid and amount back to the cart. False for a cart that is not a tank.
pub fn set_tank(host: &mut dyn ServerHost, cart: EntityRef, tank: &FluidTank) -> bool {
    let Some(mut held) = held_by(host, cart) else {
        return false;
    };
    if role_of(&held.item) != Some(Role::Tank) {
        return false;
    }
    held.liquid = tank.liquid.clone();
    held.amount = tank.amount;
    put(host, cart, Some(held));
    true
}

/// The store of an energy cart, as the loaders read it; energy is EU only.
pub fn energy(host: &mut dyn ServerHost, cart: EntityRef) -> Option<EnergyCart> {
    let held = held_by(host, cart)?;
    let Role::Energy(tier) = role_of(&held.item)? else {
        return None;
    };
    let (capacity, limit) = energy_limits(tier);
    Some(EnergyCart {
        stored: held.energy,
        capacity,
        tier,
        limit,
    })
}

/// Writes an energy cart's stored EU back. False for a cart that is not an energy cart.
#[allow(dead_code)] // for the loaders' write-back, which rc-loaders adds
pub fn set_energy(host: &mut dyn ServerHost, cart: EntityRef, store: &EnergyCart) -> bool {
    let Some(mut held) = held_by(host, cart) else {
        return false;
    };
    if !matches!(role_of(&held.item), Some(Role::Energy(_))) {
        return false;
    }
    held.energy = store.stored;
    put(host, cart, Some(held));
    true
}

/// Capacity and per-tick limit of a loader tier (`CAPACITY`, `TRANSFER_RATE` in `EntityCartEnergy`).
fn energy_limits(tier: u32) -> (f32, f32) {
    match tier {
        1 => (40_000.0, 128.0),
        2 => (600_000.0, 512.0),
        _ => (10_000_000.0, 2048.0),
    }
}

/// Anchors' chunk tickets. One controller for every anchor cart, named for this mod.
/// Anchor blocks (`anchors.rs`) and anchor carts share it: a second registration is refused.
pub(super) static TICKETS: OnceLock<TicketController> = OnceLock::new();

/// Our carts seen in their last tick, by UUID. A cart that is gone is found by its drop; its chunks let go.
struct Gone {
    level: LevelRef,
    pos: [f64; 3],
    contents: Contents,
}

static GONE: Mutex<Option<HashMap<u128, Gone>>> = Mutex::new(None);
static RNG: Mutex<u64> = Mutex::new(0x9E37_79B9_7F4A_7C15);

/// Per cart: its last motion and how long it has been in the air off a rail (`EntityCartTNT#j_`).
#[derive(Clone, Copy)]
struct Motion {
    x: f64,
    z: f64,
    ground: bool,
    rail: bool,
    air: u32,
}

static MOTION: Mutex<Option<HashMap<u128, Motion>>> = Mutex::new(None);

/// A uniform 0..n draw from a small generator (the engine's random is not reached from here).
fn roll(n: u32) -> u32 {
    let mut state = RNG.lock().unwrap_or_else(PoisonError::into_inner);
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state % u64::from(n.max(1))) as u32
}

fn force(host: &mut dyn ServerHost, level: LevelRef, uuid: u128, chunks: &[[i32; 2]], on: bool) {
    let Some(&tickets) = TICKETS.get() else {
        return;
    };
    for &chunk in chunks {
        ChunkRef::new(level, chunk).set_mod_forced(
            host,
            tickets,
            TicketOwner::Entity(uuid),
            on,
            false,
        );
    }
}

/// One of our carts, ticked in its own level (`entity_tick_pre`, which runs for every minecart).
pub fn before_tick(host: &mut dyn ServerHost, cart: EntityRef, dimension: &str) {
    let Some(mut contents) = held_by(host, cart) else {
        return;
    };
    let Some(kind) = kind_of(&contents.item) else {
        return;
    };
    if kind.item == work_carts::RELAYER_ITEM || kind.item == work_carts::UNDERCUTTER_ITEM {
        super::work_carts::tick(host, cart, dimension);
    }
    if kind.item == bore::ITEM {
        super::bore::tick(host, cart, dimension);
    }
    let (Some(uuid), Some(pos), Some(level)) = (
        cart.uuid(host),
        cart.position(&*host),
        host.level(dimension),
    ) else {
        return;
    };
    let speed = cart.velocity(&*host).unwrap_or([0.0; 3]);
    let rail = host
        .minecart(cart)
        .and_then(|minecart| minecart.is_on_rails(&*host))
        .unwrap_or(false);
    let ground = cart.on_ground(&*host) == Some(true);
    let mut motion = MOTION.lock().unwrap_or_else(PoisonError::into_inner);
    let motion = motion.get_or_insert_with(HashMap::new);
    let before = motion.get(&uuid).copied();
    let air = if !ground && !rail {
        before.map_or(0, |m| m.air) + 1
    } else {
        0
    };
    let now = Motion {
        x: speed[0],
        z: speed[2],
        ground,
        rail,
        air,
    };
    motion.insert(uuid, now);
    if let Some(prev) = before {
        // The triggers of `EntityCartTNT#j_`: a sudden stop along one axis, or a landing after 5 ticks in the air.
        let sudden = (prev.x.abs() > 0.4 && now.x == 0.0 && now.z == 0.0 && prev.x != 0.0)
            || (prev.z.abs() > 0.4 && now.z == 0.0 && now.x == 0.0 && prev.z != 0.0);
        let landed = ground && !prev.ground && !prev.rail && prev.air > 5;
        if matches!(kind.role, Role::Gift | Role::Pumpkin) && (sudden || landed) {
            motion.remove(&uuid);
            explode(host, level, cart, kind.role, pos);
            return;
        }
    }
    if let Role::Anchor { personal } = kind.role {
        let wanted = anchor_step(host, pos, personal, &mut contents);
        let released: Vec<[i32; 2]> = contents
            .chunks
            .iter()
            .copied()
            .filter(|c| !wanted.contains(c))
            .collect();
        force(host, level, uuid, &released, false);
        force(host, level, uuid, &wanted, true);
        contents.chunks = wanted;
        put(host, cart, Some(contents.clone()));
    }
    GONE.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(HashMap::new)
        .insert(
            uuid,
            Gone {
                level,
                pos,
                contents,
            },
        );
}

/// Once per level tick: the carts that are gone let their chunks go, and their entries leave.
pub fn sweep(host: &mut dyn ServerHost) {
    let mut gone = GONE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(map) = gone.as_mut() else {
        return;
    };
    let vanished: Vec<u128> = map
        .keys()
        .filter(|uuid| host.entity_by_uuid(EntityUuid(**uuid)).is_none())
        .copied()
        .collect();
    for uuid in vanished {
        if let Some(old) = map.remove(&uuid) {
            force(host, old.level, uuid, &old.contents.chunks, false);
        }
        if let Some(motion) = MOTION
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            motion.remove(&uuid);
        }
    }
}

/// One tick of an anchor: its fuel, its pearls and the chunks it wants (`EntityCartAnchor#j_`, `#setupChunks`).
fn anchor_step(
    host: &mut dyn ServerHost,
    pos: [f64; 3],
    personal: bool,
    contents: &mut Contents,
) -> Vec<[i32; 2]> {
    if personal {
        let online = contents
            .owner
            .is_some_and(|owner| host.player(owner).is_some());
        contents.offline = if online {
            0
        } else {
            contents.offline.saturating_add(1)
        };
        if contents.offline > PERSONAL_OFFLINE_TICKS {
            contents.fuel = 0;
        }
        if !online {
            return Vec::new();
        }
    }
    if contents.fuel > 0 {
        contents.fuel -= 1;
    }
    if contents.fuel == 0 && contents.pearls > 0 {
        contents.pearls -= 1;
        contents.fuel = REFUEL_TICKS;
    }
    if contents.fuel == 0 {
        return Vec::new();
    }
    let [cx, cz] = [pos[0].floor() as i32 >> 4, pos[2].floor() as i32 >> 4];
    (cx - 1..=cx + 1)
        .flat_map(|x| (cz - 1..=cz + 1).map(move |z| [x, z]))
        .collect()
}

/// A gift or pumpkin cart goes off where it stands (`EntityCartGift#explode`, `EntityCartPumpkin#explode`).
fn explode(host: &mut dyn ServerHost, level: LevelRef, cart: EntityRef, role: Role, pos: [f64; 3]) {
    cart.discard(host);
    // The blast radius is the clamped byte times 0.5 (`EntityCartTNT#setBlastRadius`): gift 1.5 clamps to
    // 2 (max 2), so 1.0; pumpkin 1.5 clamps up to 4 (min 4), so 2.0.
    let radius: f32 = if role == Role::Gift { 1.0 } else { 2.0 };
    // The fifth argument of `World.a(Entity, x, y, z, radius, boolean)` is the flaming flag (1.2.5): true.
    let _ = level.explode(
        host,
        Some(cart),
        pos,
        radius,
        true,
        ExplosionInteraction::Tnt,
        ExplosionSettings::default(),
    );
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let at = pos.map(|v| v.floor() as i32);
    match role {
        Role::Gift => {
            // Two gifts half the time, else one coal (`EntityCartGift#explode`).
            if roll(100) >= 50 {
                gift(&mut game, at);
                gift(&mut game, at);
            } else {
                game.pop_resource(at, plain("minecraft:coal", 1));
            }
        }
        _ => {
            let pick = loop {
                let index = roll(MOBS.len() as u32) as usize;
                if MOBS[index].2 >= roll(100) {
                    break index;
                }
            };
            let (mob, count, _) = MOBS[pick];
            let dimension = game.host.dimension();
            for _ in 0..count {
                let nbt = if mob == "minecraft:skeleton" {
                    skeleton_nbt()
                } else {
                    Compound::default()
                };
                game.host.summon(dimension, mob, pos, nbt);
            }
            game.pop_resource(at, plain("minecraft:potion", 1));
        }
    }
}

/// A skeleton from `EntityCartPumpkin#spawnMob`: a stone sword (1 in 4) or a bow, and a jack-o'-lantern (1 in 4)
/// or a pumpkin on its head. The Java's melee AI is not set here: the summoned skeleton keeps its default AI.
fn skeleton_nbt() -> Compound {
    let item = |id: &str| {
        let mut slot = Compound::default();
        slot.insert("id".into(), Tag::String(id.into()));
        slot.insert("Count".into(), Tag::Byte(1));
        Tag::Compound(slot)
    };
    let empty = || Tag::Compound(Compound::default());
    let hand = if roll(4) == 0 {
        "minecraft:stone_sword"
    } else {
        "minecraft:bow"
    };
    let head = if roll(4) == 0 {
        "minecraft:jack_o_lantern"
    } else {
        "minecraft:pumpkin"
    };
    let mut nbt = Compound::default();
    nbt.insert("HandItems".into(), Tag::List(vec![item(hand), empty()]));
    nbt.insert(
        "ArmorItems".into(),
        Tag::List(vec![empty(), empty(), empty(), item(head)]),
    );
    nbt
}

/// Pumpkin cart mobs: kind, number spawned and acceptance weight (`EntityCartPumpkin` `mobs`, `mobWeights`).
const MOBS: [(&str, u32, u32); 4] = [
    ("minecraft:skeleton", 1, 50),
    ("minecraft:bat", 3, 75),
    ("minecraft:witch", 1, 25),
    ("minecraft:wither", 1, 5),
];

fn plain(item: &str, count: u32) -> Stack {
    Stack {
        item: item.to_string(),
        count,
        damage: 0,
        extra: None,
    }
}

/// One gift from the table (`EntityCartGift#getGift`): a random entry, kept while its chance beats a roll.
fn gift(game: &mut Game, at: [i32; 3]) {
    let entry = loop {
        let index = roll(GIFTS.len() as u32) as usize;
        let (_, chance) = GIFTS[index];
        if chance >= roll(100) {
            break GIFTS[index];
        }
    };
    match entry.0 {
        // An entry with no stack is a potion (`spawnPotion`).
        None => game.pop_resource(at, plain("minecraft:potion", 1)),
        Some((item, count)) => game.pop_resource(at, plain(item, count)),
    }
}

/// The gift table of `EntityCartGift` (static block, lines 129-229): item and count (None: a potion), and the
/// chance each entry is accepted with. Obfuscated names are mapped with `planning/mods/railcraft.parts/letters.md`.
/// Items gone since 1.4.7 take their present-day successor: the records are music discs, the golden
/// tools and armour keep their names; the steel hoe is `railcraft:steel_hoe`.
const GIFTS: &[(Option<(&str, u32)>, u32)] = &[
    (None, 100),
    (None, 100),
    (None, 100),
    (None, 100),
    (None, 100),
    (Some(("minecraft:snowball", 16)), 50),
    (Some(("minecraft:cake", 1)), 25),
    (Some(("minecraft:mushroom_stew", 1)), 25),
    (Some(("minecraft:cookie", 15)), 75),
    (Some(("minecraft:cookie", 10)), 75),
    (Some(("minecraft:cookie", 5)), 75),
    (Some(("minecraft:pumpkin_pie", 1)), 20),
    (Some(("minecraft:note_block", 1)), 5),
    (Some(("minecraft:painting", 1)), 10),
    (Some(("minecraft:flower_pot", 1)), 25),
    (Some(("minecraft:compass", 1)), 25),
    (Some(("minecraft:clock", 1)), 25),
    (Some(("railcraft:crowbar", 1)), 20),
    (Some(("minecraft:experience_bottle", 32)), 5),
    (Some(("minecraft:experience_bottle", 16)), 10),
    (Some(("minecraft:experience_bottle", 8)), 20),
    (Some(("minecraft:experience_bottle", 4)), 40),
    (Some(("minecraft:experience_bottle", 2)), 80),
    (Some(("minecraft:diamond_block", 1)), 1),
    (Some(("minecraft:emerald_block", 1)), 2),
    (Some(("minecraft:emerald", 1)), 30),
    (Some(("minecraft:diamond", 1)), 20),
    (Some(("minecraft:gold_ingot", 1)), 30),
    (Some(("minecraft:gold_ingot", 2)), 30),
    (Some(("minecraft:gold_nugget", 8)), 80),
    (Some(("minecraft:gold_nugget", 16)), 40),
    (Some(("minecraft:gold_nugget", 32)), 20),
    (Some(("minecraft:ender_pearl", 1)), 30),
    (Some(("minecraft:nether_star", 1)), 2),
    (Some(("minecraft:music_disc_11", 1)), 1),
    (Some(("minecraft:music_disc_13", 1)), 1),
    (Some(("minecraft:music_disc_blocks", 1)), 1),
    (Some(("minecraft:music_disc_cat", 1)), 1),
    (Some(("minecraft:music_disc_chirp", 1)), 1),
    (Some(("minecraft:music_disc_far", 1)), 1),
    (Some(("minecraft:music_disc_mall", 1)), 1),
    (Some(("minecraft:music_disc_mellohi", 1)), 1),
    (Some(("minecraft:music_disc_stal", 1)), 1),
    (Some(("minecraft:music_disc_strad", 1)), 1),
    (Some(("minecraft:music_disc_ward", 1)), 1),
    (Some(("minecraft:music_disc_ward", 1)), 1),
    (Some(("minecraft:fishing_rod", 1)), 10),
    (Some(("minecraft:bow", 1)), 10),
    (Some(("minecraft:shears", 1)), 10),
    (Some(("minecraft:diamond_axe", 1)), 10),
    (Some(("minecraft:diamond_pickaxe", 1)), 10),
    (Some(("minecraft:diamond_shovel", 1)), 10),
    (Some(("minecraft:diamond_sword", 1)), 10),
    (Some(("minecraft:diamond_hoe", 1)), 10),
    (Some(("minecraft:golden_axe", 1)), 10),
    (Some(("minecraft:golden_pickaxe", 1)), 10),
    (Some(("minecraft:golden_shovel", 1)), 10),
    (Some(("minecraft:golden_sword", 1)), 10),
    (Some(("minecraft:golden_hoe", 1)), 10),
    (Some(("minecraft:iron_axe", 1)), 10),
    (Some(("minecraft:iron_pickaxe", 1)), 10),
    (Some(("minecraft:iron_shovel", 1)), 10),
    (Some(("minecraft:iron_sword", 1)), 10),
    (Some(("minecraft:iron_hoe", 1)), 10),
    (Some(("railcraft:steel_axe", 1)), 10),
    (Some(("railcraft:steel_pickaxe", 1)), 10),
    (Some(("railcraft:steel_sword", 1)), 10),
    (Some(("railcraft:steel_shovel", 1)), 10),
    (Some(("railcraft:steel_hoe", 1)), 10),
    (Some(("minecraft:diamond_helmet", 1)), 5),
    (Some(("minecraft:diamond_chestplate", 1)), 5),
    (Some(("minecraft:diamond_leggings", 1)), 5),
    (Some(("minecraft:diamond_boots", 1)), 5),
    (Some(("minecraft:golden_helmet", 1)), 5),
    (Some(("minecraft:golden_chestplate", 1)), 5),
    (Some(("minecraft:golden_leggings", 1)), 5),
    (Some(("minecraft:golden_boots", 1)), 5),
    (Some(("minecraft:iron_helmet", 1)), 5),
    (Some(("minecraft:iron_chestplate", 1)), 5),
    (Some(("minecraft:iron_leggings", 1)), 5),
    (Some(("minecraft:iron_boots", 1)), 5),
    (Some(("minecraft:leather_helmet", 1)), 5),
    (Some(("minecraft:leather_chestplate", 1)), 5),
    (Some(("minecraft:leather_leggings", 1)), 5),
    (Some(("minecraft:leather_boots", 1)), 5),
    (Some(("railcraft:steel_helmet", 1)), 5),
    (Some(("railcraft:steel_chestplate", 1)), 5),
    (Some(("railcraft:steel_leggings", 1)), 5),
    (Some(("railcraft:steel_boots", 1)), 5),
];

pub fn register(r: &mut dyn Registrar) {
    let _ = TICKETS.set(r.register_ticket_controller("railcraft:anchor", false));
    for kind in KINDS.iter() {
        let key = r.item_key(kind.item);
        let shown = r.block_key(kind.shown);
        r.item_part(key, Placer { kind, shown });
    }
}

/// The server stopped: nothing is carried over to the next world.
pub fn stopped() {
    *GONE.lock().unwrap_or_else(PoisonError::into_inner) = None;
    *MOTION.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// An item joins the level: a minecart item where one of our carts was last ticked is that cart's drop. The
/// cart is removed before its drop (`save_lending.rs`), so the match is on a gone cart. Ours drops instead, with
/// its kind; an anchor keeps its fuel ticks in the item (`EntityCartAnchor#getCartItemForDrop`, lines 230-236).
/// True when the vanilla minecart is cancelled.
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
    let mut gone = GONE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(map) = gone.as_mut() else {
        return false;
    };
    let distance = |g: &Gone| (g.pos[0] - pos[0]).hypot(g.pos[2] - pos[2]);
    let found = map
        .iter()
        .filter(|(_, g)| distance(g) < 2.5 && (g.pos[1] - pos[1]).abs() < 2.5)
        .filter(|(uuid, _)| game.host.entity_by_uuid(EntityUuid(**uuid)).is_none())
        .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
        .map(|(uuid, _)| *uuid);
    let Some(uuid) = found else {
        return false;
    };
    let Some(old) = map.remove(&uuid) else {
        return false;
    };
    drop(gone);
    let at = old.pos.map(|v| v.floor() as i32);
    let Some(mut engine) = game.engine(&plain(&old.contents.item, 1)) else {
        return false;
    };
    if old.contents.fuel > 0 {
        let mut entries = HashMap::new();
        entries.insert("fuel".to_string(), old.contents.fuel.to_string());
        bridge::set_custom_data(&mut engine, &entries, None);
    }
    let dropped = game.stack(&engine);
    force(game.host, old.level, uuid, &old.contents.chunks, false);
    game.pop_resource(at, dropped);
    true
}

/// An item of ours used on a rail: the minecart is summoned there, then the item is used up.
pub struct Placer {
    kind: &'static Kind,
    shown: BlockKey,
}

#[mod_api::horizon_part]
impl ItemPart for Placer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        place(host, self, event)
    }
}

/// A rail the cart can sit on: the game's rails and this mod's track blocks.
pub(super) fn is_rail(block: &str) -> bool {
    block.ends_with("rail") || (block.starts_with("railcraft:") && block.ends_with("_track"))
}

fn place(
    host: &mut dyn ServerHost,
    placer: &Placer,
    event: &UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let pos = event.pos;
    if !is_rail(&game.native_block(pos)) {
        return None;
    }
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.0625,
        f64::from(pos[2]) + 0.5,
    ];
    let dimension = game.host.dimension();
    // Summoned before anything is used, so a failed summon takes nothing from the player.
    let entity = game
        .host
        .summon(dimension, "minecraft:minecart", at, Compound::default())?;
    let cart = game.host.entity(entity)?;
    // Another mod's block is looked up when placed, never at registration (IC2 may be absent).
    let shown = placer
        .kind
        .ic2
        .and_then(|name| game.host.block_key(name))
        .and_then(|key| game.host.block_state_default(key))
        .or_else(|| game.host.block_state_default(placer.shown));
    let minecart = game.host.minecart(cart);
    let (Some(shown), Some(minecart)) = (shown, minecart) else {
        cart.discard(game.host);
        return None;
    };
    if !minecart.set_custom_display_block(game.host, Some(shown)) {
        cart.discard(game.host);
        return None;
    }
    let entries = bridge::custom_data(event.stack);
    let contents = Contents {
        item: placer.kind.item.to_string(),
        owner: Some(event.player),
        fuel: entries
            .get("fuel")
            .and_then(|fuel| fuel.parse().ok())
            .unwrap_or(0),
        ..Contents::default()
    };
    put(game.host, cart, Some(contents));
    if !game.is_creative() {
        game.consume_held();
    }
    Some(InteractionResult::Success)
}

/// A player's click on one of our carts: a tank takes or gives a bucket; a work cart opens the game's crafting
/// table with no block.
pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let cart = host.entity(event.entity as u32)?;
    let held_contents = held_by(host, cart)?;
    let role = role_of(&held_contents.item)?;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, event.stack);
    let stack = game.held().cloned();
    match role {
        Role::Tank => {
            let stack = stack?;
            let mut store = tank(game.host, cart)?;
            let new = match stack.item.as_str() {
                "minecraft:bucket" => {
                    let liquid = store.liquid.clone()?;
                    if store.amount < BUCKET_MB {
                        return None;
                    }
                    store.amount -= BUCKET_MB;
                    if store.amount <= 0.0 {
                        store.liquid = None;
                    }
                    format!("{liquid}_bucket")
                }
                full @ ("minecraft:water_bucket" | "minecraft:lava_bucket") => {
                    let liquid = full.trim_end_matches("_bucket").to_string();
                    if store.liquid.as_ref().is_some_and(|held| *held != liquid)
                        || TANK_MB - store.amount < BUCKET_MB
                    {
                        return None;
                    }
                    store.liquid = Some(liquid);
                    store.amount += BUCKET_MB;
                    "minecraft:bucket".to_string()
                }
                _ => return None,
            };
            set_tank(game.host, cart, &store);
            if stack.count == 1 {
                game.set_held(&plain(&new, 1));
            } else {
                game.consume_held();
                game.give(&plain(&new, 1));
            }
            Some(InteractionResult::Success)
        }
        Role::Work | Role::Anchor { .. } => {
            drop(game);
            super::cart_menus::open(host, cart, player)
        }
        _ => None,
    }
}
