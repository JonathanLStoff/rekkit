use super::allowed;
use ferris_weaponry::V3;
use ferris_weaponry::weapons::{Row, Target, Weapon, push};
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError, RwLock};

const STABBING: &str = "stabbing";
const STABBING_PROPERTY: &str = "ferris_weaponry:stabbing";
const ATTACK_DAMAGE: &str = "minecraft:attack_damage";
const PLAYER: &str = "minecraft:player";
const PLAYER_ATTACK: &str = "minecraft:player_attack";
const SHIELD_BLOCK: &str = "shield_block";
const MOST_PUSHES: usize = 256;

struct Push {
    victim: EntityRef,
    attacker: EntityRef,
    strength: f64,
}

static PUSHES: Mutex<Vec<Push>> = Mutex::new(Vec::new());

static WEAPONS: RwLock<Vec<(ItemKey, String, Weapon)>> = RwLock::new(Vec::new());

fn weapon(stack: &ItemStack) -> Option<Weapon> {
    let weapons = WEAPONS.read().unwrap_or_else(PoisonError::into_inner);
    let (_, id, weapon) = weapons.iter().find(|(item, ..)| *item == stack.item())?;
    allowed(id).then_some(*weapon)
}

fn stabbing(stack: &ItemStack) -> bool {
    bridge::custom_data(stack).contains_key(STABBING)
}

fn stabbing_halberd(stack: &ItemStack) -> Option<Weapon> {
    weapon(stack).filter(|weapon| weapon.row == Row::Halberd && stabbing(stack))
}

fn held(host: &dyn Host, entity: EntityRef) -> Option<ItemStack> {
    host.living(entity)?
        .equipment(host, EquipmentSlot::MainHand)
}

fn pushed(host: &dyn Host, attacker: EntityRef, victim: EntityRef, strength: f64) -> Option<V3> {
    let (from, to) = (attacker.position(host)?, victim.position(host)?);
    Some(push(strength, from, to))
}

struct Pushes;

#[mod_api::horizon_part]
impl ItemPart for Pushes {
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let motion = weapon(event.stack)
            .and_then(|weapon| weapon.knockback(stabbing(event.stack)))
            .and_then(|strength| {
                let attacker = host.acting_player()?.entity();
                let victim = host.entity(event.entity)?;
                Some((victim, pushed(host, attacker, victim, strength)?))
            });
        if let Some((victim, motion)) = motion {
            victim.set_velocity(host, motion);
        }
    }
}

struct Halberd;

#[mod_api::horizon_part]
impl ItemPart for Halberd {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        weapon(event.stack)?;
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        let game = Game::new(host)?.with_player(event.player, None);
        if game.answered() {
            return None;
        }
        let host = game.host;
        let player = host.player(event.player)?;
        let mut stack = event.stack.clone();
        if stabbing(&stack) {
            bridge::remove_custom_data(&mut stack, STABBING);
        } else {
            let mode = HashMap::from([(STABBING.to_string(), "1".to_string())]);
            bridge::set_custom_data(&mut stack, &mode, None);
        }
        let slot = match event.hand {
            Hand::Main => EquipmentSlot::MainHand,
            Hand::Off => EquipmentSlot::OffHand,
        };
        LivingRef::new(player.entity())
            .set_equipment(host, slot, Some(stack))
            .ok()?;
        Some(InteractionResult::Consume)
    }
}

struct Blocks {
    id: String,
}

#[mod_api::horizon_part]
impl ItemPart for Blocks {
    fn can_perform_action(&self, _: &dyn Host, event: &mut CanPerformActionEvent<'_>) {
        if event.ability == SHIELD_BLOCK && !allowed(&self.id) {
            event.can_perform = false;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let mut weapons = Vec::new();
    for id in super::all() {
        let Some(weapon) = Weapon::of(&id) else {
            continue;
        };
        let item = r.item_key(&id);
        if weapon.knockback(false).is_some() {
            r.item_part(item, Pushes);
        }
        if weapon.row == Row::Halberd {
            r.item_part(item, Halberd);
        }
        if matches!(weapon.row, Row::Battleaxe | Row::FireRod) {
            r.item_part(item, Blocks { id: id.clone() });
        }
        weapons.push((item, id, weapon));
    }
    *WEAPONS.write().unwrap_or_else(PoisonError::into_inner) = weapons;
}

pub(super) fn player_struck<'a>(
    level: &'a dyn LevelRandomHost,
    event: &LivingDamagePostEvent<'_>,
) -> Option<(LivingView<'a>, LivingView<'a>)> {
    let source = event.source;
    let landed = event.container.blocked() <= 0.0 || event.container.new_damage() > 0.0;
    if event.kind != PLAYER
        || source.damage_type != PLAYER_ATTACK
        || source.direct != source.causing
        || !landed
        || super::flail::ball_hits()
    {
        return None;
    }
    let hit = level.hit()?;
    Some((hit.victim()?, hit.causing()?))
}

pub fn living_damage_post(level: &dyn LevelRandomHost, event: &LivingDamagePostEvent<'_>) {
    let Some((victim, attacker)) = player_struck(level, event) else {
        return;
    };
    let strength = attacker.with_hand_item(Hand::Main, |stack| {
        let stack = stack?;
        weapon(stack)?.knockback(stabbing(stack))
    });
    let Some(strength) = strength else {
        return;
    };
    let mut pushes = PUSHES.lock().unwrap_or_else(PoisonError::into_inner);
    if pushes.len() < MOST_PUSHES {
        pushes.push(Push {
            victim: victim.entity(),
            attacker: attacker.entity(),
            strength,
        });
    }
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let pushes = std::mem::take(&mut *PUSHES.lock().unwrap_or_else(PoisonError::into_inner));
    for push in pushes {
        let motion = pushed(host, push.attacker, push.victim, push.strength);
        let player = push.victim.uuid(host).and_then(|uuid| host.player(uuid));
        if let (Some(player), Some(motion)) = (player, motion) {
            player.set_velocity(host, motion);
        }
    }
}

pub fn server_stopped() {
    PUSHES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}

pub fn break_block(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    if event.cancelled || host.block_states().destroy_speed(event.state) != Some(0.0) {
        return;
    }
    let Some(player) = host.acting_player() else {
        return;
    };
    let wear = held(host, player.entity())
        .and_then(|stack| weapon(&stack))
        .map_or(0, Weapon::block_wear);
    if wear > 0 && player.is_creative(host) == Some(false) {
        LivingRef::new(player.entity()).hurt_and_break(host, EquipmentSlot::MainHand, wear as i32);
    }
}

pub fn break_speed(host: &dyn Host, event: &mut PlayerBreakSpeedEvent) {
    let halberd = host
        .entity(event.player)
        .and_then(|player| held(host, player))
        .and_then(|stack| stabbing_halberd(&stack));
    if let Some(halberd) = halberd {
        let slower =
            halberd.mining_speed(Target::Other, true) / halberd.mining_speed(Target::Other, false);
        event.new_speed *= slower as f32;
    }
}

pub fn attribute_modifier(event: &mut ItemAttributeModifierEvent<'_>) {
    let Some(halberd) = stabbing_halberd(event.stack) else {
        return;
    };
    let extra = halberd.damage(true) - halberd.damage(false);
    let row = event
        .modifiers
        .iter()
        .find(|row| {
            row.attribute.to_string() == ATTACK_DAMAGE
                && matches!(row.modifier.operation, AttributeOperation::AddValue)
        })
        .cloned();
    if let Some(mut row) = row {
        row.modifier.amount += f64::from(extra);
        event
            .modifiers
            .replace(row.attribute, row.modifier, row.slot);
    }
}

pub fn modify_default_components(event: &mut ModifyDefaultComponentsEvent<'_>) {
    let can_block =
        Weapon::of(event.item).is_some_and(|weapon| matches!(weapon.row, Row::Spear | Row::Knife));
    if can_block {
        let raised = mod_api::serde_json::json!({
            "block_delay_seconds": 0.0,
            "disable_cooldown_scale": 0.0,
            "damage_reductions": [{
                "horizontal_blocking_angle": 180.0,
                "base": 0.0,
                "factor": 0.5
            }],
            "item_damage": { "threshold": 0.0, "base": 0.0, "factor": 0.0 },
            "bypassed_by": "#minecraft:bypasses_shield"
        });
        event
            .components
            .insert("minecraft:blocks_attacks".into(), raised);
    }
}

pub fn item_model_property(event: &mut ItemModelPropertyEvent<'_>) {
    if event.property == STABBING_PROPERTY {
        event.value = stabbing_halberd(event.stack).is_some();
    }
}
