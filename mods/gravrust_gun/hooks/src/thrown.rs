//! Thrown things: they hurt what they hit and themselves, and creepers explode.

use crate::gun::touches;
use crate::held::{Thrown, holding, measured_position};
use crate::settings::settings;
use crate::targeting::border;
use gravity::settings::CreeperExplosion;
use mod_api::*;

/// How much wider than its box an entity is to a thing flying into it.
const HIT_BORDER: f64 = 0.3;
/// How far around the way entities are looked for.
const SEARCH_BORDER: f64 = 1.0;

const DAMAGE_TYPE: &str = "minecraft:arrow";
const CREEPER: &str = "minecraft:creeper";

type Bounds = [[f64; 3]; 2];

/// What a thing that flew at `speed`, in blocks a tick, takes itself when it lands.
fn landing_damage(speed: f64) -> i32 {
    (2.5 * speed).floor() as i32
}

/// What the entity with the box `hit` takes from a thing with the box `thrown`: the larger
/// the thing is next to it, the more.
fn hit_damage(speed: f64, thrown: Bounds, hit: Bounds) -> i32 {
    let ratio = size(thrown) / size(hit) / 0.925;
    (f64::from(landing_damage(speed)) * ratio) as i32
}

/// About the edge of a cube as large as the box.
fn size([low, high]: Bounds) -> f64 {
    let width = high[0] - low[0];
    ((high[1] - low[1]) * width * width).powf(0.33333)
}

/// How far along the way `from`..`to`, as a part of it, it first crosses a side of the box
/// grown by `border`. Out of the box counts like into it; a way wholly inside crosses none.
fn crossing(from: [f64; 3], to: [f64; 3], [low, high]: Bounds, border: f64) -> Option<f64> {
    let (mut enter, mut leave) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        let (low, high) = (low[i] - border, high[i] + border);
        let way = to[i] - from[i];
        if way == 0.0 {
            if from[i] < low || from[i] > high {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - from[i]) / way, (high - from[i]) / way);
        enter = enter.max(a.min(b));
        leave = leave.min(a.max(b));
    }
    if enter > leave {
        return None;
    }
    [enter, leave]
        .into_iter()
        .find(|at| (0.0..=1.0).contains(at))
}

fn explodes(setting: CreeperExplosion, supercharged: bool) -> bool {
    match setting {
        CreeperExplosion::Never => false,
        CreeperExplosion::BothGuns => true,
        CreeperExplosion::SuperchargedOnly => supercharged,
    }
}

/// One tick of what flies in `level`, after everything held there has been moved. What flies in
/// another level, or is gone, is left alone.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    // Its own statement: the lock must be free again before the game is asked anything.
    let list: Vec<u128> = holding().thrown.keys().copied().collect();
    for thing in list {
        // An earlier one's blow or blast may have ended this one.
        let entry = holding().thrown.get(&thing).copied();
        let Some(entry) = entry else {
            continue;
        };
        let Some(entity) = level.entity_by_uuid(&*host, EntityUuid(thing)) else {
            continue;
        };
        // Come here from a level that ticked before this one: it had its tick.
        let first = holding().thrown_seen.see(thing);
        if !first {
            continue;
        }
        let speed = fly(host, level, thing, entity, entry);
        let mut holding = holding();
        match speed {
            Some(speed) => {
                if let Some(thrown) = holding.thrown.get_mut(&thing) {
                    thrown.speed = speed;
                }
            }
            None => {
                holding.thrown.remove(&thing);
                holding.creepers.remove(&thing);
            }
        }
    }
}

/// One tick of a thrown thing: its speed now, or None when its flight is over.
fn fly(
    host: &mut dyn ServerHost,
    level: LevelRef,
    thing: u128,
    entity: EntityRef,
    entry: Thrown,
) -> Option<f64> {
    // One who is in another level by now has no place to push it away from.
    let thrower = level.entity_by_uuid(&*host, EntityUuid(entry.thrower));

    if let Some(hit) = entity_on_way(&*host, level, entity) {
        if let (Some(own), Some(other)) = (entity.bounding_box(&*host), hit.bounding_box(&*host)) {
            hurt(host, hit, hit_damage(entry.speed, own, other), thrower);
        }
        if blow_up(host, thing, entity) {
            return None;
        }
        // The blow may have set off something that ended it.
        level.entity_by_uuid(&*host, EntityUuid(thing))?;
    }

    if !touches(host, entity) {
        let velocity = entity.velocity(&*host)?;
        return Some(velocity.iter().map(|v| v * v).sum::<f64>().sqrt());
    }
    if !blow_up(host, thing, entity) {
        hurt(host, entity, landing_damage(entry.speed), thrower);
    }
    None
}

/// The nearest entity between `entity` and where it is next tick, with no block before it.
fn entity_on_way(host: &dyn ServerHost, level: LevelRef, entity: EntityRef) -> Option<EntityRef> {
    let from = measured_position(host, entity)?;
    let velocity = entity.velocity(host)?;
    let [low, high] = entity.bounding_box(host)?;
    let next: [f64; 3] = std::array::from_fn(|i| from[i] + velocity[i]);
    let clip = level.clip_typed(
        host,
        from,
        next,
        ClipBlock::Collider,
        ClipFluid::None,
        CollisionContext::Entity(entity),
    );
    let to = match clip.ok()? {
        ClipOutcome::Hit(hit) => hit.location,
        _ => next,
    };
    level
        .entities_in(
            host,
            std::array::from_fn(|i| low[i] + velocity[i].min(0.0) - SEARCH_BORDER),
            std::array::from_fn(|i| high[i] + velocity[i].max(0.0) + SEARCH_BORDER),
        )?
        .into_iter()
        .filter(|&other| other != entity && border(host, other).is_some())
        .filter_map(|other| {
            let at = crossing(from, to, other.bounding_box(host)?, HIT_BORDER)?;
            Some((other, at))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(other, _)| other)
}

/// The thrower counts as the one who dealt it too, so the blow pushes away from them.
fn hurt(host: &mut dyn ServerHost, entity: EntityRef, damage: i32, thrower: Option<EntityRef>) {
    if damage > 0 {
        entity.hurt(host, DAMAGE_TYPE, damage as f32, thrower, thrower);
    }
}

/// Explodes a thrown creeper as the settings say: its own explosion, which minds
/// `mobGriefing` and is larger when powered, and removes it. Its first hit uses up what the
/// supercharged gun gave it. False when it did not explode.
fn blow_up(host: &mut dyn ServerHost, thing: u128, entity: EntityRef) -> bool {
    let creeper = entity
        .kind(&*host)
        .is_some_and(|kind| kind.id(&*host) == CREEPER);
    if !creeper {
        return false;
    }
    let supercharged = holding().creepers.remove(&thing).unwrap_or(false);
    explodes(settings().creeper_explosion, supercharged) && entity.detonate(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sized(width: f64, height: f64) -> Bounds {
        [[0.0; 3], [width, height, width]]
    }

    #[test]
    fn a_pig_on_a_pig() {
        let pig = sized(0.9, 0.9);
        // floor(2.5 * 2.6) = 6, / 0.925 = 6.49
        assert_eq!(hit_damage(2.6, pig, pig), 6);
        // floor(2.5 * 2.8) = 7, / 0.925 = 7.57
        assert_eq!(hit_damage(2.8, pig, pig), 7);
    }

    #[test]
    fn an_iron_golem_on_a_chicken() {
        let (golem, chicken) = (sized(1.4, 2.7), sized(0.4, 0.7));
        // 5 * (1.742 / 0.482) / 0.925 = 19.5
        assert_eq!(hit_damage(2.0, golem, chicken), 19);
        assert_eq!(hit_damage(2.0, chicken, golem), 1);
    }

    #[test]
    fn slow_things_hurt_nothing() {
        assert_eq!(landing_damage(0.39), 0);
        assert_eq!(landing_damage(0.4), 1);
        assert_eq!(hit_damage(0.39, sized(1.4, 2.7), sized(0.4, 0.7)), 0);
    }

    #[test]
    fn the_way_crosses_a_box_in_and_out() {
        let unit = sized(1.0, 1.0);
        let along = |from, to, y| crossing([from, y, 0.5], [to, y, 0.5], unit, 0.0);
        assert_eq!(along(-1.0, 1.0, 0.5), Some(0.5));
        assert_eq!(along(0.5, 1.5, 0.5), Some(0.5));
        assert_eq!(along(0.25, 0.75, 0.5), None);
        assert_eq!(along(-2.0, -1.0, 0.5), None);
        assert_eq!(along(-1.0, 1.0, 1.2), None);
        assert!(crossing([-1.0, 1.2, 0.5], [1.0, 1.2, 0.5], unit, HIT_BORDER).is_some());
    }

    #[test]
    fn creepers_explode_by_the_setting() {
        for (setting, normal, supercharged) in [
            (CreeperExplosion::Never, false, false),
            (CreeperExplosion::BothGuns, true, true),
            (CreeperExplosion::SuperchargedOnly, false, true),
        ] {
            assert_eq!(explodes(setting, false), normal);
            assert_eq!(explodes(setting, true), supercharged);
        }
    }
}
