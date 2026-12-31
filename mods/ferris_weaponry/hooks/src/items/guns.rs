use super::allowed;
use crate::entities::cannon::rng;
use crate::entities::projectile::{Puff, puff};
use crate::entities::shots;
use ferris_weaponry::flight::Kind;
use ferris_weaponry::reload::{Gun, HOLD_TICKS, Kick, MUZZLE_ANGLE, Press, Reload};
use ferris_weaponry::weapons::ahead;
use ferris_weaponry::{MOD_ID, Sound, V3, look};
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

const RELOAD: &str = "reload";
const GUNS: [&str; 3] = ["musket", "musket_bayonet", "blunderbuss"];
const MUZZLE_PUFFS: [Puff; 4] = [Puff::Smoke, Puff::Smoke, Puff::Smoke, Puff::Flame];
const BLOCKED_PART: f32 = 0.5;
const UNBLOCKABLE: &str = "minecraft:bypasses_shield";

static RAISED: Mutex<Vec<(i32, u128)>> = Mutex::new(Vec::new());

fn raised() -> MutexGuard<'static, Vec<(i32, u128)>> {
    RAISED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn gun_of(host: &dyn Host, stack: &ItemStack) -> Option<Gun> {
    let id = stack.item().id(host).to_string();
    Gun::of(&id).filter(|_| allowed(&id))
}

pub(super) fn load(gun: Gun, stack: &ItemStack) -> Reload {
    let code = bridge::custom_data(stack)
        .get(RELOAD)
        .and_then(|code| code.parse().ok());
    code.map_or_else(Reload::default, |code| Reload::from_code(gun, code))
}

fn with_load(stack: &ItemStack, load: Reload) -> ItemStack {
    let mut stack = stack.clone();
    if load == Reload::default() {
        bridge::remove_custom_data(&mut stack, RELOAD);
    } else {
        let entry = HashMap::from([(RELOAD.to_string(), load.code().to_string())]);
        bridge::set_custom_data(&mut stack, &entry, None);
    }
    stack
}

pub(super) fn slot_of(hand: Hand) -> EquipmentSlot {
    match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    }
}

pub(super) fn play(host: &mut dyn ServerHost, player: PlayerRef, sound: Sound) -> Option<()> {
    let level = player.entity().level(host)?;
    let at = player.entity().position(host)?;
    let (volume, pitch) = (sound.volume as f32, sound.pitch as f32);
    level.play_sound(host, sound.event, at, SoundSource::Players, volume, pitch);
    Some(())
}

fn has_ammo(host: &dyn ServerHost, player: PlayerRef, gun: Gun) -> bool {
    player.is_creative(host) == Some(true)
        || player
            .inventory_slots(host)
            .is_some_and(|slots| slots.iter().any(|(_, s)| s.item().id(host) == gun.ammo()))
}

fn carries_ammo(host: &dyn ClientHost, player: PlayerRef, gun: Gun) -> bool {
    let is_ammo = |stack: &ItemStack| stack.item().id(host) == gun.ammo();
    player.is_creative(host) == Some(true)
        || LivingRef::new(player.entity())
            .equipment(host, EquipmentSlot::OffHand)
            .is_some_and(|stack| is_ammo(&stack))
        || host
            .local_inventory()
            .is_some_and(|slots| slots.iter().flatten().any(is_ammo))
}

fn take_ammo(host: &mut dyn ServerHost, player: PlayerRef, gun: Gun, hand: Hand) {
    if player.is_creative(host) != Some(false) {
        return;
    }
    let living = LivingRef::new(player.entity());
    let other = match hand {
        Hand::Main => EquipmentSlot::OffHand,
        Hand::Off => EquipmentSlot::MainHand,
    };
    let is_ammo = |host: &dyn ServerHost, stack: &ItemStack| stack.item().id(host) == gun.ammo();
    if let Some(stack) = living
        .equipment(host, other)
        .filter(|stack| is_ammo(host, stack))
    {
        if let Err(error) = living.set_equipment(host, other, stack.split(1).remainder) {
            log::error!("a shot took no ammunition: {error:?}");
        }
        return;
    }
    let found = player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .find(|(_, stack)| is_ammo(host, stack));
    if let Some((slot, stack)) = found
        && let Err(error) = player.set_inventory_slot(host, slot, stack.split(1).remainder)
    {
        log::error!("a shot took no ammunition: {error:?}");
    }
}

fn press(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    gun: Gun,
    stack: &ItemStack,
) -> Option<InteractionResult> {
    let living = LivingRef::new(player.entity());
    let level = player.entity().level(host)?;
    let mut rng = rng(host, level);
    let before = load(gun, stack);
    let mut now = before;
    let press = now.press(gun, has_ammo(host, player, gun), &mut rng);
    if now != before {
        living
            .set_equipment(host, slot_of(hand), Some(with_load(stack, now)))
            .ok()?;
    }
    let who = (player.entity().id() as i32, player.uuid());
    raised().retain(|(_, uuid)| *uuid != who.1);
    let sound = match press {
        Press::Empty(sound) => {
            play(host, player, sound);
            return Some(InteractionResult::Fail);
        }
        Press::Step { sound, .. } => {
            raised().push(who);
            sound
        }
        Press::Loaded(sound) => {
            raised().push(who);
            living.swing(host, hand, true);
            Some(sound)
        }
        Press::Aim(sound) => sound,
    };
    if let Some(sound) = sound {
        play(host, player, sound);
    }
    None
}

fn shoot(host: &mut dyn ServerHost, player: PlayerRef, gun: Gun, aimed: i32) -> bool {
    match gun.kind() {
        Kind::Pellet => shots::fire_pellets(host, player) > 0,
        Kind::Bolt => shots::fire_bolt(host, player, aimed).is_some(),
        Kind::Dart => shots::fire_dart(host, player, aimed).is_some(),
        _ => shots::fire_bullet(host, player, aimed).is_some(),
    }
}

fn let_go(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    time_left: i32,
) -> Option<()> {
    let gun = gun_of(host, stack)?;
    let aimed = (HOLD_TICKS as i32 - time_left).max(0);
    let before = load(gun, stack);
    let mut now = before;
    let shot = now.release(gun, aimed as u32, has_ammo(host, player, gun));
    let living = LivingRef::new(player.entity());
    let slot = slot_of(hand);
    if shot.is_some() && !shoot(host, player, gun, aimed) {
        return None;
    }
    if now != before {
        living
            .set_equipment(host, slot, Some(with_load(stack, now)))
            .ok()?;
    }
    shot?;
    take_ammo(host, player, gun, hand);
    let wear = gun.shot_wear() as i32;
    if wear > 0 && player.is_creative(host) == Some(false) {
        living.hurt_and_break(host, slot, wear);
    }
    let whole = living
        .equipment(host, slot)
        .is_some_and(|left| left.item() == stack.item());
    if whole {
        recoil(host, player, gun);
    }
    Some(())
}

fn recoil(host: &mut dyn ServerHost, player: PlayerRef, gun: Gun) -> Option<()> {
    let entity = player.entity();
    let level = entity.level(host)?;
    let mut rng = rng(host, level);
    for sound in gun.shot_sounds(&mut rng) {
        play(host, player, sound);
    }
    let Kick { back, up } = gun.kick(entity.is_shift_key_down(host) == Some(true));
    let [yaw, mut pitch] = entity.rotation(host)?.map(f64::from);
    if back > 0.0 {
        let [x, _, z] = look(yaw, 0.0);
        let [east, rise, south] = entity.velocity(host)?;
        player.set_velocity(host, [east - x * back, rise, south - z * back]);
    }
    if up > 0.0 {
        pitch = (pitch - up).max(-90.0);
    }
    let eye: V3 = entity.eye_position(host)?;
    let muzzle = ahead(eye, (yaw, pitch), MUZZLE_ANGLE);
    let puffs: &[Puff] = match gun {
        Gun::Musket | Gun::Bayonet | Gun::Blunderbuss => &MUZZLE_PUFFS,
        Gun::Crossbow => &[],
        Gun::Blowgun => &[Puff::Poof],
    };
    for &particle in puffs {
        puff(host, level, particle, muzzle, [0.0; 3]);
    }
    Some(())
}

fn kick_view(host: &mut dyn ClientHost, stack: &ItemStack) -> Option<()> {
    let gun = gun_of(host, stack)?;
    let player = host.local_player()?;
    if load(gun, stack) != Reload::Ready || !carries_ammo(host, player, gun) {
        return None;
    }
    let wear = gun.shot_wear();
    let breaks = wear > 0 && stack.damage() + wear >= host.max_damage(stack.item())?;
    if breaks && player.is_creative(host) != Some(true) {
        return None;
    }
    let up = gun
        .kick(player.entity().is_shift_key_down(host) == Some(true))
        .up;
    if up == 0.0 {
        return None;
    }
    let [yaw, pitch] = host.local_rotation()?;
    if let Err(error) = host.set_local_rotation(yaw, (pitch - up as f32).max(-90.0)) {
        log::error!("a shot did not lift the view: {error:?}");
    }
    Some(())
}

struct Reloadable {
    id: String,
    gun: Gun,
}

#[mod_api::horizon_part]
impl ItemPart for Reloadable {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !allowed(&self.id) {
            return None;
        }
        match host {
            HostSide::Server(host) => {
                let game = Game::new(host)?.with_player(event.player, None);
                if game.answered() {
                    return None;
                }
                let player = game.host.player(event.player)?;
                press(game.host, player, event.hand, self.gun, event.stack)
            }
            HostSide::Client(host) => {
                let player = host.local_player()?;
                let empty = !load(self.gun, event.stack).is_loaded()
                    && !carries_ammo(host, player, self.gun);
                empty.then_some(InteractionResult::Fail)
            }
        }
    }

    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if !allowed(&self.id) {
            return;
        }
        event.duration = match load(self.gun, event.stack) {
            Reload::Steps(done) if done < self.gun.steps() => self.gun.step_ticks() as i32,
            _ => HOLD_TICKS as i32,
        };
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        if allowed(&self.id) {
            *event.animation = if load(self.gun, event.stack).blocks_attacks() {
                UseAnimation::Block
            } else {
                UseAnimation::Bow
            };
        }
    }

    fn should_cause_reequip_animation(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationEvent<'_>,
    ) {
        let same = event
            .old
            .as_ref()
            .is_some_and(|old| old.item() == event.stack.item());
        if same && !event.slot_changed {
            event.reequip = false;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    attach(r, &GUNS);
}

pub(super) fn attach(r: &mut dyn Registrar, names: &[&str]) {
    for name in names {
        let id = format!("{MOD_ID}:{name}");
        if let Some(gun) = Gun::of(&id) {
            let item = r.item_key(&id);
            r.item_part(item, Reloadable { id, gun });
        }
    }
}

pub fn finish_using(host: &dyn Host, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    if event.entity.is_some() {
        return;
    }
    let Some(gun) = gun_of(host, event.stack) else {
        return;
    };
    if let Some(held) = event.result.as_mut()
        && held.item() == event.stack.item()
    {
        let mut now = load(gun, held);
        now.step_over(gun);
        *held = with_load(held, now);
    }
}

pub fn stop_using(host: HostSide, event: &LivingEntityUseItemStopEvent<'_>) {
    if event.entity.is_some() {
        return;
    }
    match host {
        HostSide::Server(host) => {
            if let Some(player) = host.acting_player() {
                let_go(host, player, event.hand, event.stack, event.duration);
            }
        }
        HostSide::Client(host) => {
            kick_view(host, event.stack);
        }
    }
}

pub fn shield_block(level: &dyn LevelRandomHost, event: &mut LivingShieldBlockEvent<'_>) {
    if event.original_blocked || !raised().iter().any(|(id, _)| *id == event.entity) {
        return;
    }
    let tags = level.tags();
    let through = Identifier::parse(UNBLOCKABLE)
        .ok()
        .and_then(|name| tags.key(&name))
        .is_some_and(|tag| tags.damage_type_in_tag(event.source.damage_type, tag) == Some(true));
    if !through {
        event.block.blocked = true;
        event.block.blocked_damage = event.damage * BLOCKED_PART;
        event.block.shield_damage = 0;
    }
}

pub fn server_tick(host: &dyn ServerHost) {
    raised().retain(|(_, uuid)| {
        host.player(*uuid).is_some_and(|player| {
            LivingRef::new(player.entity())
                .used_item_hand(host)
                .is_some()
        })
    });
}

pub fn server_stopped() {
    raised().clear();
}
