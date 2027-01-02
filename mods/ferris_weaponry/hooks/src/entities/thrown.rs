use super::blast;
use super::cannon::rng;
use super::planes::Planes;
use super::projectile::{self, Flight, Projectile};
use ferris_weaponry::draw;
use ferris_weaponry::flight::{Kind, Shot};
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Arc;

const JAVELIN: &str = "ferris_weaponry:javelin";
const MATERIALS: [&str; 5] = ["wooden", "stone", "iron", "diamond", "golden"];
const HOLD_TICKS: i32 = 72_000;
const SHIELD_BLOCK: &str = "shield_block";
const BARE_HAND: f64 = 1.0;

struct Carried;

impl Projectile for Carried {
    fn carried_damage(&self, host: &dyn ServerHost, flight: &Flight) -> u32 {
        let modifiers = flight
            .stack(host)
            .and_then(|stack| host.item_stack_attribute_modifiers(&stack, EquipmentSlot::MainHand))
            .unwrap_or_default();
        let added: f64 = modifiers
            .iter()
            .filter(|row| row.attribute.to_string() == "minecraft:attack_damage")
            .filter(|row| matches!(row.modifier.operation, AttributeOperation::AddValue))
            .map(|row| row.modifier.amount)
            .sum();
        (BARE_HAND + added).round() as u32
    }
}

struct Javelin;

impl Projectile for Javelin {}

struct Weapon {
    kind: Kind,
    family: &'static str,
    can_throw: &'static str,
}

impl Weapon {
    fn throws(&self) -> bool {
        blast::setting(self.family) && blast::setting(self.can_throw)
    }

    fn blocks(&self) -> bool {
        blast::setting(self.family) && !blast::setting(self.can_throw)
    }
}

#[mod_api::horizon_part]
impl ItemPart for Weapon {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !self.throws() {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        let game = Game::new(host)?.with_player(event.player, None);
        if game.answered() {
            return None;
        }
        let player = game.host.player(event.player)?;
        throw_weapon(game.host, self.kind, player, event.hand, event.stack)?;
        Some(InteractionResult::Consume)
    }

    fn can_perform_action(&self, _: &dyn Host, event: &mut CanPerformActionEvent<'_>) {
        if event.ability == SHIELD_BLOCK && !self.blocks() {
            event.can_perform = false;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    projectile::attach(r, Kind::Spear, Carried);
    projectile::attach(r, Kind::Knife, Carried);
    projectile::attach(r, Kind::Javelin, Javelin);
    register_javelin_item(r);
    let families = [
        (Kind::Spear, blast::SPEAR, blast::CAN_THROW_SPEAR),
        (Kind::Knife, blast::KNIFE, blast::CAN_THROW_KNIFE),
    ];
    for (kind, family, can_throw) in families {
        for material in MATERIALS {
            let item = r.item_key(&format!("ferris_weaponry:{material}_{family}"));
            let part = Weapon {
                kind,
                family,
                can_throw,
            };
            r.item_part(item, part);
        }
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    let shapes = [
        (Kind::Spear, Planes::spear()),
        (Kind::Javelin, Planes::spear()),
        (Kind::Knife, Planes::knife()),
    ];
    for (kind, shape) in shapes {
        let id = projectile::entity_id(kind);
        event.renderers.register(id, Arc::new(shape));
    }
}

struct Drawn;

#[mod_api::horizon_part]
impl ItemPart for Drawn {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if blast::setting(blast::JAVELIN) {
            event.duration = HOLD_TICKS;
        }
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        if blast::setting(blast::JAVELIN) {
            *event.animation = UseAnimation::Bow;
        }
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        if let Some(player) = host.acting_player()
            && blast::setting(blast::JAVELIN)
        {
            throw_javelin(host, player, HOLD_TICKS - event.time_left);
        }
    }
}

pub fn register_javelin_item(r: &mut dyn Registrar) {
    let javelin = r.item_key(JAVELIN);
    r.item_part(javelin, Drawn);
}

pub fn throw_weapon(
    host: &mut dyn ServerHost,
    kind: Kind,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
) -> Option<EntityRef> {
    let creative = player.is_creative(host)?;
    if !creative {
        let slot = match hand {
            Hand::Main => EquipmentSlot::MainHand,
            Hand::Off => EquipmentSlot::OffHand,
        };
        let living = LivingRef::new(player.entity());
        living.set_equipment(host, slot, None).ok()?;
    }
    let thrown = throw(host, kind, player, stack, !creative, (1.0, false));
    if thrown.is_none() && !creative {
        give_back(host, player, stack);
    }
    thrown
}

pub fn throw_javelin(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    held_ticks: i32,
) -> Option<EntityRef> {
    let thrower = player.entity();
    let [_, pitch] = thrower.rotation(host)?;
    let [_, rise, _] = thrower.velocity(host)?;
    let airborne = thrower.on_ground(host) == Some(false);
    let in_water = thrower.is_in_water(host) != Some(false);
    let held_ticks = u32::try_from(held_ticks).ok()?;
    let javelin = draw::javelin(held_ticks, airborne, in_water, pitch.into(), rise)?;
    let stack = take_javelin(host, thrower)?;
    let draw = (javelin.draw, javelin.critical);
    let thrown = throw(host, Kind::Javelin, player, &stack, true, draw);
    if thrown.is_none() {
        give_back(host, player, &stack);
    }
    thrown
}

fn take_javelin(host: &mut dyn ServerHost, thrower: EntityRef) -> Option<ItemStack> {
    let living = LivingRef::new(thrower);
    let (slot, held) = [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .filter_map(|slot| Some((slot, living.equipment(host, slot)?)))
        .find(|(_, stack)| stack.item().id(host) == JAVELIN)?;
    let split = held.split(1);
    living.set_equipment(host, slot, split.remainder).ok()?;
    split.taken
}

fn throw(
    host: &mut dyn ServerHost,
    kind: Kind,
    player: PlayerRef,
    stack: &ItemStack,
    by_player: bool,
    (draw, critical): (f64, bool),
) -> Option<EntityRef> {
    let thrower = player.entity();
    let level = thrower.level(host)?;
    let feet = thrower.position(host)?;
    let eye = thrower.eye_position(host)?;
    let [yaw, pitch] = thrower.rotation(host)?.map(f64::from);
    let mut rng = rng(host, level);
    let mut shot = Shot::thrown(kind, by_player, eye, (yaw, pitch), draw, &mut rng);
    shot.critical = critical;
    let mut flight = Flight::new(shot);
    flight.stack = Some(stack.to_nbt(host)?);
    let thrown = projectile::spawn(host, level, flight, Some(thrower))?;
    let roll = level.with_random(host, |random| random.next_float());
    let pitch = 1.0 / (roll.unwrap_or_default() * 0.4 + 0.8);
    let sound = "minecraft:entity.arrow.shoot";
    level.play_sound(host, sound, feet, SoundSource::Players, 1.0, pitch);
    Some(thrown)
}

fn give_back(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack) {
    if let Err(error) = player.give_stack(host, stack.clone()) {
        log::error!("a weapon that was not thrown is lost: {error:?}");
    }
}
