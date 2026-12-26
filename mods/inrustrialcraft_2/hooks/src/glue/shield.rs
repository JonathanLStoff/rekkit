//! What the NanoSuit, the QuantumSuit and the hazmat suit take of a hit or a fall. Those hooks cannot
//! read what is worn, so each player tick notes it here, and pays what the last hits cost.

use super::kit;
use ic2::gear::combat::{self, Piece, Slot, Source};
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const SLOTS: [(EquipmentSlot, Slot); 4] = [
    (EquipmentSlot::Head, Slot::Helmet),
    (EquipmentSlot::Chest, Slot::Chest),
    (EquipmentSlot::Legs, Slot::Legs),
    (EquipmentSlot::Feet, Slot::Boots),
];
const HAZMAT: [&str; 4] = [
    "scuba_helmet",
    "hazmat_suit",
    "hazmat_suit_leggings",
    "rubber_boots",
];
const HAZMAT_MAX: i32 = 64;

/// One worn piece: what is left of it, and what hits have cost it since the last tick.
#[derive(Clone, Copy)]
enum Worn {
    Suit {
        piece: Piece,
        charge: i32,
        cost: i32,
    },
    Hazmat {
        slot: Slot,
        used: i32,
        cost: i32,
    },
}

#[derive(Default)]
struct Player {
    worn: [Option<Worn>; 4],
    /// Ticks of fire resistance the hazmat helmet owes.
    fireproof: Option<(i32, i32)>,
}

/// By entity id.
static PLAYERS: Mutex<Option<HashMap<u32, Player>>> = Mutex::new(None);

fn with<R>(entity: u32, f: impl FnOnce(&mut Player) -> R) -> R {
    let mut all = PLAYERS.lock().unwrap_or_else(|broken| broken.into_inner());
    f(all.get_or_insert_default().entry(entity).or_default())
}

/// The world is left: entity ids start again.
pub fn forget() {
    if let Ok(mut all) = PLAYERS.lock() {
        *all = None;
    }
}

fn read(item: &ItemStack, id: &str, slot: Slot) -> Option<Worn> {
    if let Some(piece) = Piece::from_id(id) {
        return Some(Worn::Suit {
            piece,
            charge: kit::charge_of(item),
            cost: 0,
        });
    }
    let name = id.strip_prefix("inrustrialcraft_2:")?;
    HAZMAT.contains(&name).then(|| Worn::Hazmat {
        slot,
        used: item.damage() as i32,
        cost: 0,
    })
}

pub fn tick(host: &mut dyn ServerHost, player: &PlayerRef) {
    let entity = player.entity();
    let Some(living) = host.living(entity) else {
        return;
    };
    let last = with(entity.id(), std::mem::take);
    let mut now = Player::default();
    for (index, (place, slot)) in SLOTS.into_iter().enumerate() {
        let Some(mut item) = living.equipment(&*host, place) else {
            continue;
        };
        let id = item.item().id(&*host).to_string();
        let Some(mut worn) = read(&item, &id, slot) else {
            continue;
        };
        let mut left = Some(());
        match (&mut worn, last.worn[index]) {
            (Worn::Suit { charge, .. }, Some(Worn::Suit { cost, .. })) if cost > 0 => {
                *charge = (*charge - cost).max(0);
                kit::set_charge(&mut item, *charge);
            }
            (Worn::Hazmat { used, .. }, Some(Worn::Hazmat { cost, .. })) if cost > 0 => {
                *used += cost;
                item.set_damage(*used as u32);
                left = (*used <= HAZMAT_MAX).then_some(());
            }
            _ => {
                now.worn[index] = Some(worn);
                continue;
            }
        }
        if let Err(error) = living.set_equipment(host, place, left.map(|()| item)) {
            log::error!("{id} did not pay for a hit: {error:?}");
        }
        now.worn[index] = left.map(|()| worn);
    }
    if let (Some((ticks, amplifier)), Some(effect)) =
        (last.fireproof, host.effect_key("minecraft:fire_resistance"))
    {
        let effect = ActiveEffect::new(effect, ticks, amplifier, false, true, true);
        living.add_effect(host, &effect);
    }
    with(entity.id(), |player| *player = now);
}

fn source(kind: &str) -> Source {
    match kind {
        "minecraft:in_fire" | "minecraft:campfire" => Source::InFire,
        "minecraft:on_fire" => Source::OnFire,
        "minecraft:lava" => Source::Lava,
        "minecraft:in_wall" => Source::InWall,
        "minecraft:fall" => Source::Fall,
        "inrustrialcraft_2:electricity" => Source::Electricity,
        "inrustrialcraft_2:radiation" => Source::Radiation,
        _ => Source::Other,
    }
}

/// The sources 1.4.7 lets past armour (`setDamageBypassesArmor`), by their names now.
fn unblockable(kind: &str) -> bool {
    matches!(
        kind.strip_prefix("minecraft:").unwrap_or(kind),
        "on_fire"
            | "in_wall"
            | "drown"
            | "starve"
            | "out_of_world"
            | "generic"
            | "generic_kill"
            | "magic"
            | "indirect_magic"
            | "wither"
            | "inrustrialcraft_2:radiation"
    )
}

fn is_complete(player: &Player) -> bool {
    let hazmat = |worn: &Option<Worn>| matches!(worn, Some(Worn::Hazmat { .. }));
    player.worn.iter().all(hazmat)
}

/// `Hooks::living_incoming_damage`: the suits' share is taken off before the game's own armour rules.
pub fn hit(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.kind != "minecraft:player" {
        return;
    }
    let kind = event.source.damage_type;
    let (source, damage) = (source(kind), event.container.new_damage());
    let points = damage as i32;
    let left = with(event.entity as u32, |player| {
        let complete = is_complete(player);
        let mut places = Vec::new();
        let mut shares = Vec::new();
        for (index, worn) in player.worn.iter().enumerate() {
            let share = match *worn {
                Some(Worn::Suit {
                    piece,
                    charge,
                    cost,
                }) => {
                    let boots = piece.slot == Slot::Boots;
                    let past = unblockable(kind) || source == Source::Fall && !boots;
                    piece.protection((charge - cost).max(0), source, past, points)
                }
                Some(Worn::Hazmat { slot, used, cost }) => {
                    let used = (used + cost).min(HAZMAT_MAX);
                    combat::hazmat_protection(slot, source, complete, used, points)
                }
                None => continue,
            };
            places.push(index);
            shares.push(share);
        }
        let (left, paid) = combat::absorb(damage, &shares);
        for (index, points) in places.into_iter().zip(paid) {
            match &mut player.worn[index] {
                Some(Worn::Suit { piece, cost, .. }) => *cost += piece.armour_eu(points),
                Some(Worn::Hazmat { slot, cost, .. }) if points > 0 => {
                    *cost += combat::hazmat_wear(*slot, source, complete, points);
                    if let Some((_, ticks, amplifier)) =
                        combat::hazmat_helmet_effect(*slot, source, complete)
                    {
                        player.fireproof = Some((ticks, amplifier));
                    }
                }
                _ => {}
            }
        }
        left
    });
    if left < damage {
        event.container.set_new_damage(left);
        event.cancelled |= left <= 0.0;
    }
}

/// `onEntityLivingFallEvent`: boots that can pay for the whole fall cancel it.
pub fn fall(event: &mut LivingFallEvent<'_>) {
    // A shorter one does not hurt.
    if event.kind != "minecraft:player" || event.distance < 4.0 {
        return;
    }
    let distance = event.distance as f32;
    event.cancelled |= with(event.entity, |player| match &mut player.worn[3] {
        Some(Worn::Suit {
            piece,
            charge,
            cost,
        }) => piece
            .fall_cost(distance, *charge - *cost)
            .map(|eu| *cost += eu)
            .is_some(),
        Some(Worn::Hazmat { used, cost, .. }) => {
            combat::hazmat_fall(distance, HAZMAT_MAX - *used - *cost)
                .map(|wear| *cost += wear)
                .is_some()
        }
        None => false,
    });
}
