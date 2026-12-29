//! The two guns: which blocks they take, picking up and launching.

use crate::crossing;
use crate::flying_block::{ran_into_something, take_block};
use crate::held::{Thrown, holding, measured_position};
use crate::settings::settings;
use crate::targeting::{Target, can_grab, is_crossing, is_display, look_target};
use gravity::rules::{block_allowed, fuel_cost, fuel_plan, launch_velocity};
use mod_api::*;

/// How far both guns pick up, in blocks.
const PICK_UP_RANGE: f64 = 4.0;
/// The main inventory with the hotbar: fuel anywhere else does not count.
const MAIN_SLOTS: u32 = 36;

/// How far an entity that is not held is launched from, in blocks.
const LAUNCH_RANGE: f64 = 10.0;
const SUPERCHARGED_LAUNCH_RANGE: f64 = 15.0;

pub const PICK_UP_SOUND: &str = "gravrust_gun:pickup";
const LAUNCH_SOUND: &str = "gravrust_gun:fire";
const GUN_VOLUME: f32 = 0.3;

const CANNOT_GRAB: &str = "gravrust_gun:cannot_grab";
const CHEST_TYPE: &str = "gravrust_gun:chest_type";
const GRABABLE_SHAPES: &str = "gravrust_gun:grabable_shapes";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// What a payment leaves in the slots it takes from.
type Bill = Vec<(u32, Option<ItemStack>)>;

pub fn is_player(host: &dyn ServerHost, holder: EntityRef) -> bool {
    holder
        .kind(host)
        .is_some_and(|kind| kind.id(host) == "minecraft:player")
}

fn rule_is_on(host: &dyn ServerHost, rule: &str) -> bool {
    matches!(host.game_rule(rule), Ok(GameRuleValue::Bool(true)))
}

/// The properties in a block state's text: `name[key=value,...]`.
fn properties(state: &str) -> Vec<(String, String)> {
    state
        .split_once('[')
        .and_then(|(_, rest)| rest.strip_suffix(']'))
        .into_iter()
        .flat_map(|list| list.split(','))
        .filter_map(|property| property.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

/// Whether the block's hardness and the lists let a gun take it, from near or from a
/// distance. Its shape is not asked.
pub fn block_passes(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    passes(host, level, pos).unwrap_or(false)
}

fn passes(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let state = level.block_state(host, pos)?;
    let hardness = host.block_states().destroy_speed(state)?;
    let block = level.block(host, pos)?;
    let text = host.block_state_string(state)?;
    let name = text.split('[').next()?;
    let in_tag = |tag: &str| host.block_in_tag(block, tag) == Some(true);
    let settings = settings();
    let listed = settings.lists_block(name, &properties(&text), in_tag);
    Some(block_allowed(
        hardness,
        listed,
        settings.block_whitelist,
        in_tag(CANNOT_GRAB),
    ))
}

/// Whether `holder` may pick up the block at `pos` from near.
fn can_take_block(
    host: &dyn ServerHost,
    holder: EntityRef,
    level: LevelRef,
    pos: [i32; 3],
) -> bool {
    block_passes(host, level, pos)
        && (is_player(host, holder) || rule_is_on(host, "minecraft:mob_griefing"))
        && has_shape(host, level, pos).unwrap_or(false)
}

/// Whether the block at `pos` is a full cube to the guns. A piston never is, not even a
/// retracted one, which the engine calls solid.
pub fn is_full_cube(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let state = level.block_state(host, pos)?;
    let text = host.block_state_string(state)?;
    Some(!is_piston(&text) && host.block_states().is_solid_render(state) == Some(true))
}

/// Whether a block state's text is that of a piston's base.
fn is_piston(state: &str) -> bool {
    matches!(
        state.split('[').next(),
        Some("minecraft:piston" | "minecraft:sticky_piston")
    )
}

fn has_shape(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let block = level.block(host, pos)?;
    let in_tag = |tag| host.block_in_tag(block, tag) == Some(true);
    Some(
        is_full_cube(host, level, pos)?
            || (settings().grab_chests && in_tag(CHEST_TYPE))
            || in_tag(GRABABLE_SHAPES),
    )
}

/// What a pick up or a launch would take from `holder`: nothing when it is free, None when
/// they cannot pay. Only players pay.
fn bill(host: &dyn ServerHost, holder: EntityRef, launch: bool) -> Option<Bill> {
    let settings = settings();
    if !settings.fuel.enabled || !is_player(host, holder) {
        return Some(Bill::new());
    }
    let player = host.living(holder)?.player(host)?;
    let cost = fuel_cost(
        &settings.fuel,
        player.has_infinite_materials(host)?,
        rule_is_on(host, "minecraft:keep_inventory"),
        launch,
    );
    if cost == 0 {
        return Some(Bill::new());
    }
    let fuel: Vec<(u32, ItemStack)> = player
        .inventory_slots(host)?
        .into_iter()
        .filter(|(slot, stack)| {
            *slot < MAIN_SLOTS && *stack.item().id(host) == *settings.fuel_item()
        })
        .collect();
    let counts: Vec<i32> = fuel
        .iter()
        .map(|(_, stack)| i32::try_from(stack.count()).unwrap_or(i32::MAX))
        .collect();
    let plan = fuel_plan(&counts, cost)?;
    let bill = fuel
        .into_iter()
        .zip(plan)
        .filter(|&(_, taken)| taken > 0)
        .map(|((slot, stack), taken)| (slot, stack.shrink(taken.unsigned_abs())))
        .collect();
    Some(bill)
}

/// Takes what `bill` says, all of it or nothing.
fn settle(host: &mut dyn ServerHost, holder: EntityRef, bill: Bill) -> bool {
    if bill.is_empty() {
        return true;
    }
    let Some(player) = host.living(holder).and_then(|living| living.player(&*host)) else {
        return false;
    };
    let paid = host.transaction(|host, _| {
        bill.into_iter()
            .try_for_each(|(slot, left)| player.set_inventory_slot(host, slot, left))
    });
    if let Err(error) = &paid {
        log::warn!("the gun's fuel was not taken: {error:?}");
    }
    paid.is_ok()
}

/// Takes the fuel for a pick up, or for a launch, from `holder`. False, with nothing taken,
/// when there is not enough; always true when it is free.
pub fn pay(host: &mut dyn ServerHost, holder: EntityRef, launch: bool) -> bool {
    bill(&*host, holder, launch).is_some_and(|bill| settle(host, holder, bill))
}

/// Whether `holder` has the fuel for a pick up, or needs none. Takes nothing.
pub fn can_pay(host: &dyn ServerHost, holder: EntityRef) -> bool {
    bill(host, holder, false).is_some()
}

/// Picks up what `living`, a player or a mob with a gun, looks at. A player who looks at
/// nothing starts to pull instead. True when something is now held; a failure is silent.
///
/// Call it only while they hold nothing.
pub fn try_grab(host: &mut dyn ServerHost, living: EntityRef) -> bool {
    grab(host, living).is_some()
}

fn grab(host: &mut dyn ServerHost, living: EntityRef) -> Option<()> {
    let holder = living.uuid(host)?;
    let level = living.level(&*host)?;
    let taken = match look_target(&*host, living, PICK_UP_RANGE) {
        Target::Nothing => {
            if is_player(&*host, living) {
                holding().pulling.insert(holder);
            }
            return None;
        }
        Target::Block(pos) => {
            if !can_take_block(&*host, living, level, pos) {
                return None;
            }
            // Known to be there before the block goes, taken only once it did.
            let bill = bill(&*host, living, false)?;
            let block = take_block(host, level, pos)?;
            settle(host, living, bill);
            block
        }
        Target::Entity(entity) => {
            let entity = entity_to_hold(&*host, living, entity)?;
            if !pay(host, living, false) {
                return None;
            }
            entity
        }
    };
    let taken = taken.uuid(host)?;
    holding().set_held(holder, Some(taken));
    play_at(host, living, level, PICK_UP_SOUND);
    Some(())
}

/// Plays one of the gun's sounds where `living` stands.
pub fn play_at(host: &mut dyn ServerHost, living: EntityRef, level: LevelRef, sound: &str) {
    if let Some(at) = living.position(&*host) {
        let source = living.sound_source(&*host).unwrap_or(SoundSource::Players);
        level.play_sound(host, sound, at, source, GUN_VOLUME, 1.0);
    }
}

/// Launches what `living`, a player or a mob with a gun, holds, else the entity they look
/// at. The fuel and the sound go also when there is nothing to launch; without the fuel
/// nothing happens, and what is held stays held.
pub fn try_launch(host: &mut dyn ServerHost, living: EntityRef, supercharged: bool) {
    let (Some(holder), Some(level)) = (living.uuid(host), living.level(&*host)) else {
        return;
    };
    // Its own statement: the lock must be free again before the game is asked anything.
    let held = holding().held_by(holder);
    // On its way to another level it stays held: that takes a tick or two.
    if held.is_some_and(crossing::frozen) || !pay(host, living, true) {
        return;
    }
    // Its own statement: the lock must be free again before the game is asked anything.
    let held = holding().set_held(holder, None);
    let target = match held {
        Some(held) => {
            let entity = level.entity_by_uuid(&*host, EntityUuid(held));
            if let Some(entity) = entity {
                entity.set_portal_cooldown(host, 0);
            }
            entity
        }
        None => launch_target(&*host, living, supercharged),
    };
    play_at(host, living, level, LAUNCH_SOUND);
    if let Some(target) = target {
        launch(host, living, holder, target, supercharged);
    }
}

/// The entity a launch takes when nothing is held. A block that is not held stays.
fn launch_target(
    host: &dyn ServerHost,
    living: EntityRef,
    supercharged: bool,
) -> Option<EntityRef> {
    let range = if supercharged {
        SUPERCHARGED_LAUNCH_RANGE
    } else {
        LAUNCH_RANGE
    };
    match look_target(host, living, range) {
        Target::Entity(entity) if can_grab(host, entity) => Some(entity),
        _ => None,
    }
}

/// Sends `target` away from `living`, whose UUID is `holder`.
fn launch(
    host: &mut dyn ServerHost,
    living: EntityRef,
    holder: u128,
    target: EntityRef,
    supercharged: bool,
) -> Option<()> {
    let [low, high] = target.bounding_box(&*host)?;
    let push = launch_velocity(
        living.position(&*host)?,
        living.eye_position(&*host)?,
        measured_position(&*host, target)?,
        std::array::from_fn(|i| (low[i] + high[i]) / 2.0),
        supercharged,
    );
    let before = target.velocity(&*host)?;
    let velocity: [f64; 3] = std::array::from_fn(|i| before[i] + push[i]);
    let thing = target.uuid(host)?;
    let touching = touches(host, target);

    // A player's own client moves them, so it has to be told. A fireball only gets the
    // velocity: the engine has no call for its acceleration.
    let player = host.living(target).and_then(|living| living.player(&*host));
    let sent = match player {
        Some(player) => player.set_velocity(host, velocity),
        None => target.push(host, push),
    };
    if !sent {
        log::debug!("the engine does not move what the gun launched");
        return None;
    }

    let creeper = target
        .kind(&*host)
        .is_some_and(|kind| kind.id(&*host) == "minecraft:creeper");
    let mut holding = holding();
    if creeper {
        holding.creepers.insert(thing, supercharged);
    }
    if !touching {
        let speed = velocity.iter().map(|v| v * v).sum::<f64>().sqrt();
        holding.thrown.insert(
            thing,
            Thrown {
                speed,
                thrower: holder,
            },
        );
    }
    Some(())
}

/// Whether `entity` stands on something or ran into something on its last move. Only living
/// things and blocks in flight tell the latter.
pub fn touches(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    [
        entity.on_ground(&*host),
        entity.horizontal_collision(&*host),
        entity.vertical_collision(&*host),
    ]
    .contains(&Some(true))
        || ran_into_something(host, entity)
}

/// What is held when `living` aims at `entity`: what it rides, if anything. That one is not
/// checked by the settings.
fn entity_to_hold(
    host: &dyn ServerHost,
    living: EntityRef,
    entity: EntityRef,
) -> Option<EntityRef> {
    let held = entity_or_mount(living, living.vehicle(host), entity, entity.vehicle(host))?;
    // Something may ride a display, which is not to be held.
    let on_display = held
        .kind(host)
        .is_some_and(|kind| is_display(&kind.id(host)));
    (can_grab(host, entity) && !on_display && !is_crossing(host, held)).then_some(held)
}

/// `entity`, or its `mount` when it has one. None when `living` and `entity` ride one
/// another, or the same thing.
fn entity_or_mount<E: PartialEq>(
    living: E,
    ridden: Option<E>,
    entity: E,
    mount: Option<E>,
) -> Option<E> {
    if ridden.as_ref() == Some(&entity) || mount.as_ref() == Some(&living) {
        return None;
    }
    let held = mount.unwrap_or(entity);
    (ridden.as_ref() != Some(&held)).then_some(held)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_text_gives_its_properties() {
        let pair = |key: &str, value: &str| (key.to_owned(), value.to_owned());
        assert_eq!(
            properties("minecraft:oak_slab[type=top,waterlogged=false]"),
            [pair("type", "top"), pair("waterlogged", "false")]
        );
        assert!(properties("minecraft:stone").is_empty());
    }

    #[test]
    fn only_a_pistons_base_is_a_piston() {
        assert!(is_piston("minecraft:piston[extended=false,facing=up]"));
        assert!(is_piston(
            "minecraft:sticky_piston[extended=true,facing=up]"
        ));
        assert!(!is_piston("minecraft:piston_head[facing=up]"));
        assert!(!is_piston("minecraft:stone"));
    }

    #[test]
    fn a_rider_is_held_by_its_mount() {
        assert_eq!(entity_or_mount("ann", None, "pig", None), Some("pig"));
        assert_eq!(
            entity_or_mount("ann", None, "pig", Some("cart")),
            Some("cart")
        );
    }

    #[test]
    fn what_the_holder_rides_or_carries_is_not_held() {
        // Also when the pig itself sits in something.
        for mount in [None, Some("cart")] {
            assert_eq!(entity_or_mount("ann", Some("pig"), "pig", mount), None);
        }
        assert_eq!(entity_or_mount("ann", None, "pig", Some("ann")), None);
        assert_eq!(
            entity_or_mount("ann", Some("cart"), "pig", Some("cart")),
            None
        );
    }
}
