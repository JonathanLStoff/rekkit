use super::allowed;
use crate::entities::cannon::rng;
use crate::entities::flail::{HELD, Held};
use crate::entities::projectile::{self, Flight};
use ferris_weaponry::MOD_ID;
use ferris_weaponry::flight::{Kind, Shot};
use ferris_weaponry::weapons::Material;
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

static BALLS: Mutex<Option<HashMap<u128, EntityRef>>> = Mutex::new(None);
static BALL_HITS: AtomicBool = AtomicBool::new(false);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn ball_hits() -> bool {
    BALL_HITS.load(Ordering::Relaxed)
}

pub fn hit_by_ball<T>(hit: impl FnOnce() -> T) -> T {
    BALL_HITS.store(true, Ordering::Relaxed);
    let result = hit();
    BALL_HITS.store(false, Ordering::Relaxed);
    result
}

struct Flail {
    id: String,
}

#[mod_api::horizon_part]
impl ItemPart for Flail {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !allowed(&self.id) {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let game = Game::new(host)?.with_player(event.player, None);
        if game.answered() {
            return None;
        }
        let player = game.host.player(event.player)?;
        throw(game.host, player, event.hand, event.stack);
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for material in Material::ALL {
        let id = format!("{MOD_ID}:{}_flail", material.prefix());
        let item = r.item_key(&id);
        r.item_part(item, Flail { id });
    }
}

fn take_back(host: &mut dyn ServerHost, owner: u128) {
    let ball = lock(&BALLS).get_or_insert_default().remove(&owner);
    let Some(ball) = ball else {
        return;
    };
    let kind = ball.kind(host).map(|kind| kind.id(host).to_string());
    if kind == Some(projectile::entity_id(Kind::Flail)) {
        projectile::remove(host, ball);
    }
}

fn wear(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
) -> Option<ItemStack> {
    if player.is_creative(host)? {
        return Some(stack.clone());
    }
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    let living = LivingRef::new(player.entity());
    if stack.damage() + 1 >= host.max_damage(stack.item())? {
        living.hurt_and_break(host, slot, 1);
        return None;
    }
    let mut worn = stack.clone();
    worn.set_damage(stack.damage() + 1);
    living.set_equipment(host, slot, Some(worn.clone())).ok()?;
    Some(worn)
}

fn throw(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
) -> Option<()> {
    take_back(host, player.uuid());
    let stack = wear(host, player, hand, stack)?;
    let thrower = player.entity();
    let level = thrower.level(host)?;
    let feet = thrower.position(host)?;
    let eye = thrower.eye_position(host)?;
    let look = thrower.rotation(host)?.map(f64::from);
    let mut rng = rng(host, level);
    let shot = Shot::thrown(Kind::Flail, true, eye, look.into(), 1.0, &mut rng);
    let mut flight = Flight::new(shot);
    flight.stack = Some(stack.to_nbt(host)?);
    let ball = projectile::spawn(host, level, flight, Some(thrower))?;
    let held = Held {
        owner: player.uuid(),
        item: stack.item().id(host).to_string(),
    };
    if let Err(error) = HELD.set(host, Holder::Entity(ball.id()), held) {
        log::error!("a flail's ball has no chain, its owner was refused: {error:?}");
    }
    lock(&BALLS)
        .get_or_insert_default()
        .insert(player.uuid(), ball);
    let roll = level.with_random(host, |random| random.next_float());
    let pitch = 0.4 / (roll.unwrap_or_default() * 0.4 + 0.8);
    let sound = "minecraft:entity.arrow.shoot";
    level.play_sound(host, sound, feet, SoundSource::Players, 0.5, pitch);
    Some(())
}
