//! The item a cannon shoots, as an entity of the mod's own. It lands as an ordinary item.

use mod_api::*;
use ox::world::projectile::*;
use ox::xp::xp_orb_no_fly::{WAYS, pushed_out};
use rekkit_hooks::game::Game;

use super::projectile_look;

const PATH: &str = "entity_item_projectile";
pub const KIND: &str = "openblocks:entity_item_projectile";
/// The original's 64 blocks.
const TRACKING_CHUNKS: i32 = 4;
/// So far under the world's lowest block it is gone.
const VOID: f64 = 64.0;

/// A flying item as the engine keeps it, under the names a lying one has.
#[derive(Clone, Debug, Default, PartialEq, Wire)]
struct Kept {
    /// Empty when a command made it without one.
    item: Option<Compound>,
    age: i32,
    pickup_delay: i32,
    health: i16,
    fire: i16,
}

impl Kept {
    fn new(item: Option<Compound>, flight: Flight) -> Self {
        Self {
            item,
            age: flight.age,
            pickup_delay: flight.pickup_delay,
            health: flight.health,
            fire: flight.fire,
        }
    }

    fn flight(&self) -> Flight {
        Flight {
            age: self.age,
            pickup_delay: self.pickup_delay,
            health: self.health,
            fire: self.fire,
        }
    }
}

const ITEM: &str = "Item";
const AGE: &str = "Age";
const DELAY: &str = "PickupDelay";
const HEALTH: &str = "Health";
const FIRE: &str = "Fire";

static FLYING: AttachmentType<Kept> = AttachmentType {
    namespace: "openblocks",
    name: "projectile",
    default: || Kept::new(None, Flight::default()),
    codec: Some(AttachmentCodec {
        encode: |kept| {
            let mut saved = Compound::new();
            if let Some(item) = &kept.item {
                saved.insert(ITEM.into(), Tag::Compound(item.clone()));
            }
            saved.insert(AGE.into(), Tag::Int(kept.age));
            saved.insert(DELAY.into(), Tag::Int(kept.pickup_delay));
            saved.insert(HEALTH.into(), Tag::Short(kept.health));
            saved.insert(FIRE.into(), Tag::Short(kept.fire));
            Ok(saved)
        },
        // What is missing or odd is that of a new one.
        decode: |saved| {
            let number = |key: &str| match saved.get(&key.into()) {
                Some(Tag::Short(value)) => Some(i32::from(*value)),
                Some(Tag::Int(value)) => Some(*value),
                _ => None,
            };
            let short = |key: &str| number(key).and_then(|v| i16::try_from(v).ok());
            let new = Flight::default();
            let item = match saved.get(&ITEM.into()) {
                Some(Tag::Compound(item)) => Some(item.clone()),
                _ => None,
            };
            let flight = Flight {
                age: number(AGE).unwrap_or(new.age),
                pickup_delay: number(DELAY).unwrap_or(new.pickup_delay),
                health: short(HEALTH).unwrap_or(new.health),
                fire: short(FIRE).unwrap_or(new.fire).max(0),
            };
            Ok(Kept::new(item, flight))
        },
    }),
    copy_on_death: false,
    sync: false,
};

struct Projectile;

impl EntityPartState for Projectile {
    type Data = Kept;
    const DATA: &'static AttachmentType<Kept> = &FLYING;
}

#[mod_api::horizon_part]
impl EntityPart for Projectile {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        if tick(host, event.entity).is_none() && host.entity_is_valid(event.entity) {
            event.entity.discard(host);
        }
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        SIZE,
        SIZE,
        GeneralSavePolicy::Save,
        true,
        TRACKING_CHUNKS,
        1,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    if let Err(error) = r.entity_part_with_state(KIND, Projectile) {
        log::error!("{error}");
    }
}

/// Lets `stack` fly off with `motion`, its middle at `middle`. False where it cannot.
pub fn shoot(
    game: &mut Game,
    middle: [f64; 3],
    stack: &ItemStack,
    motion: [f64; 3],
    pickup_delay: i32,
) -> bool {
    let Some(item) = stack.to_saved_nbt(&*game.host) else {
        return false;
    };
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.velocity = motion;
    let [x, y, z] = middle;
    let feet = [x, y - SIZE / 2.0, z];
    let Some(entity) = game.level.spawn_entity(game.host, KIND, feet, &spawn) else {
        return false;
    };
    let flight = Flight {
        pickup_delay,
        ..Flight::default()
    };
    let kept = Kept::new(Some(item), flight);
    if let Err(error) = FLYING.set(game.host, Holder::Entity(entity.id()), kept) {
        log::error!("{KIND} got no item: {error:?}");
        entity.discard(game.host);
        return false;
    }
    true
}

/// What the flying item `entity` holds; None for anything else.
pub fn held(host: &mut dyn ServerHost, entity: EntityRef) -> Option<ItemStack> {
    let kind = entity.kind(&*host)?;
    if kind.id(&*host) != KIND {
        return None;
    }
    let kept = Projectile::edit_state(host, entity, |_, kept| kept.item.clone());
    ItemStack::from_saved_nbt(&*host, &kept.ok()??)
}

/// Leaves only `rest` of its stack in the flying item `entity`. False where it cannot.
pub fn leave(host: &mut dyn ServerHost, entity: EntityRef, rest: &ItemStack) -> bool {
    let Some(item) = rest.to_saved_nbt(&*host) else {
        return false;
    };
    Projectile::edit_state(host, entity, |_, kept| kept.item = Some(item)).is_ok()
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|c| c.floor() as i32)
}

/// Its box, or its cell `grown` by some blocks to the sides.
fn body([x, y, z]: [f64; 3], grown: f64) -> [[f64; 3]; 2] {
    let half = SIZE / 2.0 + grown;
    [[x - half, y, z - half], [x + half, y + SIZE, z + half]]
}

/// One tick of the flying item; None when it is gone.
fn tick(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let from = entity.position(&*host)?;
    let kept = match Projectile::edit_state(host, entity, |_, kept| kept.clone()) {
        Ok(kept) => kept,
        Err(error) => {
            log::error!("{KIND} at {from:?} removed, its item cannot be read: {error}");
            return None;
        }
    };
    let (lowest, _) = level.height(&*host)?;
    if from[1] < f64::from(lowest) - VOID {
        return None;
    }
    // One without an item flies too, as in the original; one with an emptied stack does not.
    let mut stack = match &kept.item {
        Some(item) => Some(ItemStack::from_saved_nbt(&*host, item)?),
        None => None,
    };
    let mut flight = kept.flight();
    let fireproof = stack.as_ref().is_some_and(|stack| {
        let resists = host.item_default_component(stack.item(), "minecraft:damage_resistant");
        resists.is_some()
    });
    if !flight.before(touching(&*host, level, from), fireproof) {
        return None;
    }
    let chance: [f32; 6] = level
        .with_random(host, |random| std::array::from_fn(|_| random.next_float()))
        .unwrap_or([0.5; 6]);
    let [a, b, c, d, push, pitch] = chance;

    let mut asked = falls(entity.velocity(&*host).unwrap_or_default());
    let middle = [from[0], from[1] + SIZE / 2.0, from[2]];
    // One in a block goes through it, and is pushed towards the nearest way out.
    let stuck = collides(&*host, level, body(from, 0.0));
    if stuck {
        let here = cell(middle);
        let open = WAYS.map(|way| !full(&*host, level, std::array::from_fn(|i| here[i] + way[i])));
        asked = pushed_out(asked, middle.map(|c| c - c.floor()), open, push);
        entity.set_no_physics(host, true);
    }
    let moved = entity.displace(host, asked, MoveCause::SelfMovement);
    if stuck {
        entity.set_no_physics(host, false);
    }
    let (mut motion, ground) = stopped(asked, moved.unwrap_or(asked));
    let feet = entity.position(&*host)?;
    let to = [feet[0], feet[1] + SIZE / 2.0, feet[2]];

    if looks_around(middle, to, flight.age.saturating_add(1)) {
        if is(&*host, level, cell(to), "minecraft:lava") {
            motion = thrown([a, b, c, d]);
            let fizz = "minecraft:block.fire.extinguish";
            Game::at(host, level).play_sound(fizz, to, 0.4, 2.0 + pitch * 0.4);
        }
        if let Some(own) = &mut stack {
            join(host, level, entity, feet, own, &mut flight)?;
        }
    }
    if ground {
        let under = level.block_state(&*host, cell([feet[0], feet[1] - 1.0, feet[2]]));
        let slipperiness = under
            .and_then(|state| host.block_states().friction(state))
            .unwrap_or(0.6);
        motion = lands(motion, slipperiness.into());
    }
    if !flight.ages() {
        return None;
    }
    if ground {
        // Gone first, so that no item is there twice.
        if entity.discard(host)
            && let Some(stack) = stack
        {
            lie_down(host, level, feet, stack, flight, motion);
        }
        return None;
    }
    entity.set_velocity(host, motion);
    if let Some(stack) = &stack {
        projectile_look::seen(entity, level, stack, flight.age);
    }
    let item = match stack {
        Some(stack) => Some(stack.to_saved_nbt(&*host)?),
        None => None,
    };
    let now = Kept::new(item, flight);
    if let Err(error) = Projectile::edit_state(host, entity, |_, kept| *kept = now) {
        log::error!("{KIND} at {feet:?} kept its old state: {error}");
    }
    Some(())
}

/// The ordinary item it becomes: with its stack, its age, its fire and what is left of its speed.
/// It can be picked up at once: the original hands its delay on to none.
fn lie_down(
    host: &mut dyn ServerHost,
    level: LevelRef,
    feet: [f64; 3],
    stack: ItemStack,
    flight: Flight,
    motion: [f64; 3],
) {
    let [x, y, z] = feet;
    let lying = level.spawn_item_with_motion(host, x, y, z, stack.clone(), motion, 0);
    let Ok(Some(lying)) = lying else {
        log::warn!("{KIND} did not lie down at {feet:?}: {lying:?}");
        let _ = level.pop_resource(host, cell(feet), stack);
        return;
    };
    let mut rest = Compound::new();
    let age = i16::try_from(flight.age).unwrap_or(i16::MAX);
    rest.insert(AGE.into(), Tag::Short(age));
    rest.insert(HEALTH.into(), Tag::Short(flight.health));
    rest.insert(FIRE.into(), Tag::Short(flight.fire));
    lying.merge_nbt(host, rest);
}

/// Joins it with the same items beside it, lying or flying. None when it went into another one.
fn join(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    feet: [f64; 3],
    own: &mut ItemStack,
    flight: &mut Flight,
) -> Option<()> {
    let [low, high] = body(feet, JOINS);
    let around = level.entities_in(&*host, low, high).unwrap_or_default();
    let near = around.into_iter().filter(|&other| other != entity);
    for other in near.take(JOINS_AT_MOST) {
        let most = host.max_stack_size(own.item()).unwrap_or(1);
        if let Some(item) = host.item_entity(other) {
            let (Some(mut stack), Some(delay), Some(age)) = (
                item.stack(&*host),
                item.pickup_delay(&*host),
                item.age(&*host),
            ) else {
                continue;
            };
            if !own.is_stackable_with(&stack) {
                continue;
            }
            let Some(joining) = joins(own.count(), stack.count(), most) else {
                continue;
            };
            let (delay, age) = flight.joined(delay, age);
            match joining {
                Joining::IntoThis => {
                    if other.discard(host) && own.grow(stack.count()).is_ok() {
                        (flight.pickup_delay, flight.age) = (delay, age);
                    }
                }
                Joining::IntoOther => {
                    let set = stack.grow(own.count()).is_ok()
                        && matches!(item.set_stack(host, stack), Ok(true));
                    if set {
                        item.set_pickup_delay(host, delay);
                        let mut younger = Compound::new();
                        let age = i16::try_from(age).unwrap_or(i16::MAX);
                        younger.insert(AGE.into(), Tag::Short(age));
                        other.merge_nbt(host, younger);
                        return None;
                    }
                }
            }
        } else if other
            .kind(&*host)
            .is_some_and(|kind| kind.id(&*host) == KIND)
        {
            join_flying(host, other, own, flight, most)?;
        }
    }
    Some(())
}

/// Joins it with another flying one. None when it went into that.
fn join_flying(
    host: &mut dyn ServerHost,
    other: EntityRef,
    own: &mut ItemStack,
    flight: &mut Flight,
    most: u32,
) -> Option<()> {
    let theirs = Projectile::edit_state(host, other, |_, kept| kept.clone()).ok();
    let Some((stack, theirs)) = theirs.and_then(|kept| {
        let stack = ItemStack::from_saved_nbt(&*host, kept.item.as_ref()?)?;
        Some((stack, kept.flight()))
    }) else {
        return Some(());
    };
    let Some(joining) = joins(own.count(), stack.count(), most) else {
        return Some(());
    };
    if !own.is_stackable_with(&stack) {
        return Some(());
    }
    let (pickup_delay, age) = flight.joined(theirs.pickup_delay, theirs.age);
    match joining {
        Joining::IntoThis => {
            if other.discard(host) && own.grow(stack.count()).is_ok() {
                (flight.pickup_delay, flight.age) = (pickup_delay, age);
            }
            Some(())
        }
        Joining::IntoOther => {
            let mut stack = stack;
            stack.grow(own.count()).ok()?;
            let item = stack.to_saved_nbt(&*host)?;
            let grown = Flight {
                pickup_delay,
                age,
                ..theirs
            };
            let kept = Kept::new(Some(item), grown);
            match Projectile::edit_state(host, other, |_, old| *old = kept) {
                Ok(()) => None,
                Err(_) => Some(()),
            }
        }
    }
}

fn is(host: &dyn Host, level: LevelRef, pos: [i32; 3], id: &str) -> bool {
    let block = level.block(host, pos);
    block.is_some_and(|block| block.id(host) == id)
}

/// What is in the cells its box reaches into.
fn touching(host: &dyn Host, level: LevelRef, feet: [f64; 3]) -> Touching {
    let [low, high] = body(feet, 0.0).map(cell);
    let mut touching = Touching::default();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let Some(block) = level.block(host, [x, y, z]) else {
                    continue;
                };
                match block.id(host).as_ref() {
                    "minecraft:water" | "minecraft:bubble_column" => touching.water = true,
                    "minecraft:fire" | "minecraft:soul_fire" => touching.fire = true,
                    "minecraft:lava" => {
                        touching.lava = true;
                        touching.in_lava |= y == low[1] && sinks(feet[1]);
                    }
                    _ => {}
                }
            }
        }
    }
    touching
}

fn collides(host: &dyn Host, level: LevelRef, [low, high]: [[f64; 3]; 2]) -> bool {
    let own = [low[0], low[1], low[2], high[0], high[1], high[2]];
    level.has_collisions(host, own) == Some(true)
}

/// Whether the block at `pos` fills its cell, floor and ceiling.
fn full(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let [x, y, z] = pos.map(|c| f64::from(c) + 0.5);
    [y - 0.45, y + 0.4].into_iter().all(|low| {
        collides(
            host,
            level,
            [[x - 0.4, low, z - 0.4], [x + 0.4, low + 0.05, z + 0.4]],
        )
    })
}
