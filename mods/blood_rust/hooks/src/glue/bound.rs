use std::collections::BTreeMap;
use std::sync::Mutex;

use blood_rust::forge::{self, Piece};
use blood_rust::network::Payment;
use blood_rust::world::Owner;
use mod_api::*;
use rekkit_hooks::{Game, bridge};

use super::{network, omega, worn_upgrades};

const NAMESPACE: &str = "blood_rust:";

const BOUND_PREFIX: &str = "blood_rust:bound_";

const REDUCTION: f32 = 0.9;
const PENETRATION: f32 = 0.9;
const OMEGA_PENETRATION: f32 = 0.5;

const NOT_TAKEN: [&str; 3] = [
    "minecraft:drown",
    "minecraft:out_of_world",
    "minecraft:generic_kill",
];

const UNBLOCKABLE: [&str; 9] = [
    "minecraft:on_fire",
    "minecraft:in_wall",
    "minecraft:starve",
    "minecraft:fall",
    "minecraft:generic",
    "minecraft:magic",
    "minecraft:indirect_magic",
    "minecraft:wither",
    "minecraft:fly_into_wall",
];

const SHOWN: [f64; 4] = [3.0, 8.0, 6.0, 3.0];

pub(super) const SLOTS: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];

pub(super) type Worn = [Option<(String, ItemStack)>; 4];

struct Seen {
    share: f32,
    piercing: f32,
    plain: f32,
    omega: bool,
    void: bool,
}

static SEEN: Mutex<BTreeMap<u32, Seen>> = Mutex::new(BTreeMap::new());

pub fn stopped() {
    if let Ok(mut seen) = SEEN.lock() {
        seen.clear();
    }
}

pub fn register(r: &mut dyn Registrar) {
    for piece in Piece::ALL {
        let key = r.item_key(piece.bound_id());
        r.item_part(key, Bound);
    }
}

struct Bound;

#[mod_api::horizon_part]
impl ItemPart for Bound {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if network::owner_of(event.stack).is_some() {
            return;
        }
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let name = name_of(&*host, holder);
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(holder, None);
        let item = game.item_id(event.stack.item());
        if !item.starts_with(NAMESPACE) {
            return;
        }
        let mut bound = event.stack.clone();
        if !network::bind(&mut bound, &item, Owner(holder), &name, true) {
            return;
        }
        let held = game.stack(&bound);
        if let Ok(slot) = usize::try_from(event.slot) {
            game.set_slot(slot, Some(&held));
        }
    }
}

pub fn anvil(host: &dyn ServerHost, event: &mut AnvilUpdateEvent<'_>) {
    let Some(right) = event.update.right.as_ref() else {
        return;
    };
    let bound = |stack: &ItemStack| {
        let id = stack.item().id(host).to_string();
        Piece::ALL.iter().any(|piece| piece.bound_id() == id)
    };
    if bound(&event.update.left) || bound(right) {
        event.cancelled = true;
    }
}

fn name_of(host: &dyn ServerHost, player: u128) -> String {
    host.player(player)
        .and_then(|player| player.name(host))
        .unwrap_or_default()
}

pub fn hit(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.kind != "minecraft:player" {
        return;
    }
    let (share, piercing, plain, void) = match SEEN.lock() {
        Ok(seen) => seen
            .get(&(event.entity as u32))
            .map_or((0.0, 0.0, 1.0, false), |s| {
                (s.share, s.piercing, s.plain, s.void)
            }),
        Err(_) => (0.0, 0.0, 1.0, false),
    };
    if plain < 1.0 {
        event
            .container
            .add_reduction_modifier(Reduction::Armor, ReductionChange::Scale(plain));
    }
    let kind = event.source.damage_type;
    if void && kind == "minecraft:out_of_world" {
        event.container.set_new_damage(0.0);
        return;
    }
    if share <= 0.0 || NOT_TAKEN.contains(&kind) {
        return;
    }
    let share = if UNBLOCKABLE.contains(&kind) {
        piercing
    } else {
        share
    };
    let damage = event.container.new_damage();
    event.container.set_new_damage(damage * (1.0 - share));
}

pub fn armor_hurt(host: &dyn ServerHost, event: &mut ArmorHurtEvent<'_>) {
    let protects = SEEN
        .lock()
        .is_ok_and(|seen| seen.get(&event.entity).is_some_and(|s| s.share > 0.0));
    if protects || event.kind != "minecraft:player" {
        return;
    }
    for entry in event.entries.iter_mut() {
        let id = entry.stack.item().id(host).to_string();
        if id.starts_with(BOUND_PREFIX) || omega::piece_of(&id).is_some() {
            entry.new_damage = 0.0;
        }
    }
}

pub(super) fn effect_level(host: &dyn ServerHost, living: LivingRef, name: &str) -> i32 {
    let Some(key) = host.effect_key(name) else {
        return 0;
    };
    living
        .effects(host)
        .unwrap_or_default()
        .iter()
        .find(|effect| effect.id == key)
        .map_or(0, |effect| effect.amplifier + 1)
}

fn share_of(host: &dyn ServerHost, living: LivingRef, worn: &Worn) -> (f32, f32) {
    let mut omega = 0u8;
    for piece in worn {
        let Some((id, _)) = piece else {
            return (0.0, 0.0);
        };
        omega += u8::from(omega::piece_of(id).is_some());
    }
    if omega == 4 {
        return (REDUCTION, REDUCTION * OMEGA_PENETRATION);
    }
    let harden = effect_level(host, living, "blood_rust:soul_harden");
    let fray = effect_level(host, living, "blood_rust:soul_fray");
    let bound = 1.0
        - (1.0 - REDUCTION) * (1.0f32 / 3.0).powi((harden - fray).max(0))
        - 0.1 * (fray - harden).max(0) as f32;
    let pieces = f32::from(omega);
    let omega = 0.25 * pieces * REDUCTION;
    let bound = 0.25 * (4.0 - pieces) * bound.max(0.0);
    (
        omega + bound,
        omega * OMEGA_PENETRATION + bound * PENETRATION,
    )
}

fn plain_share(host: &dyn ServerHost, living: LivingRef, worn: &Worn) -> f32 {
    let shown: f64 = worn
        .iter()
        .zip(SHOWN)
        .filter_map(|(piece, points)| piece.as_ref().map(|_| points))
        .sum();
    let total = living
        .attribute_value(host, "minecraft:armor")
        .unwrap_or_default();
    if total <= shown {
        return 0.0;
    }
    ((total - shown) / total) as f32
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity();
    let Some(living) = host.living(entity) else {
        return;
    };
    let mut worn = SLOTS.map(|slot| {
        let item = living.equipment(&*host, slot)?;
        let id = item.item().id(&*host).to_string();
        (id.starts_with(BOUND_PREFIX) || omega::piece_of(&id).is_some()).then_some((id, item))
    });
    let before = match SEEN.lock() {
        Ok(mut seen) => seen.remove(&entity.id()),
        Err(_) => None,
    };
    let was_omega = before.is_some_and(|seen| seen.omega);
    if worn.iter().all(Option::is_none) {
        if was_omega {
            omega::forget(host, player);
        }
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player.uuid(), None);
    let (worn_off, hurt) = repair(&mut game, living, &mut worn);
    worn_upgrades::tick(&mut game, player.uuid(), &worn);
    let (share, piercing) = share_of(&*game.host, living, &worn);
    let plain = plain_share(&*game.host, living, &worn);
    let omega = if worn
        .iter()
        .flatten()
        .any(|(id, _)| omega::piece_of(id).is_some())
    {
        omega::tick(&mut game, player, living, &worn, worn_off)
    } else {
        if was_omega {
            omega::forget(&mut *game.host, player);
        }
        false
    };
    let void = worn.iter().flatten().any(|(_, piece)| {
        bridge::custom_data(piece)
            .iter()
            .any(|(key, id)| key.starts_with("upgrade") && id == "blood_rust:void_sigil")
    });
    if let Ok(mut seen) = SEEN.lock() {
        seen.insert(
            entity.id(),
            Seen {
                share,
                piercing,
                plain,
                omega,
                void,
            },
        );
    }

    if hurt > 0.0 {
        network::hurt(&mut game, hurt);
    }
}

fn repair(game: &mut Game<'_>, living: LivingRef, worn: &mut Worn) -> (u32, f32) {
    let (mut worn_off, mut hurt) = (0, 0.0);
    if game.is_creative() {
        return (worn_off, hurt);
    }
    for (slot, piece) in SLOTS.into_iter().zip(worn) {
        let Some((id, item)) = piece else {
            continue;
        };
        let damage = item.damage();
        if damage == 0 {
            continue;
        }
        if network::owner_of(item).is_none()
            && let Some(player) = game.player()
        {
            let name = name_of(&*game.host, player);
            network::bind(item, id, Owner(player), &name, true);
        }
        let Some(owner) = network::owner_of(item).map(|binding| binding.owner) else {
            continue;
        };
        let cost = forge::repair_cost(i32::try_from(damage).unwrap_or(i32::MAX));

        let Some(paid) = network::update(|net| net.syphon_or_hurt(owner, cost)) else {
            continue;
        };
        if matches!(paid, Payment::Hurt { .. }) {
            hurt += cost as f32 / 100.0;
        }
        if omega::piece_of(id).is_some() {
            worn_off += damage;
        }
        item.set_damage(0);
        if let Err(error) = living.set_equipment(game.host, slot, Some(item.clone())) {
            log::error!("the bound armour was not repaired: {error:?}");
        }
    }
    (worn_off, hurt)
}
