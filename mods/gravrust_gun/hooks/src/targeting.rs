//! What the holder looks at, and whether the gun may take it.

use crate::crossing;
use crate::settings::{EntityMode, Settings, settings};
use mod_api::*;

/// The block in flight's entity type.
const FLYING_BLOCK: &str = "gravrust_gun:block";

/// How much wider than its box an entity is to the look.
const BORDER: f64 = 0.1;
/// The same for a fireball, which is easier to aim at.
const FIREBALL_BORDER: f64 = 1.0;

/// The entities, projectiles and displays apart, that a look passes through.
const NOT_PICKED: [&str; 8] = [
    "minecraft:area_effect_cloud",
    "minecraft:evoker_fangs",
    "minecraft:experience_orb",
    "minecraft:eye_of_ender",
    "minecraft:item",
    "minecraft:lightning_bolt",
    "minecraft:marker",
    "minecraft:ominous_item_spawner",
];

/// Whether `kind` is a display. The original knows none, and some are only the picture of a
/// block in flight: the gun acts as if there were none.
pub fn is_display(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:block_display" | "minecraft:item_display" | "minecraft:text_display"
    )
}

fn is_picked(kind: &str) -> bool {
    !is_display(kind) && !NOT_PICKED.contains(&kind)
}

/// What a look ends at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target<E = EntityRef> {
    Entity(E),
    Block([i32; 3]),
    /// Nothing within the range. Not the same as a target the gun cannot take.
    Nothing,
}

/// The nearest of `entities`, if it is nearer than `block`. Each comes with its distance
/// from the eyes.
fn nearest<E>(
    block: Option<([i32; 3], f64)>,
    entities: impl IntoIterator<Item = (E, f64)>,
) -> Target<E> {
    let entity = entities.into_iter().min_by(|a, b| a.1.total_cmp(&b.1));
    match (entity, block) {
        (Some((entity, distance)), Some((_, wall))) if distance < wall => Target::Entity(entity),
        (Some((entity, _)), None) => Target::Entity(entity),
        (_, Some((block, _))) => Target::Block(block),
        (None, None) => Target::Nothing,
    }
}

/// Whether `point` is inside the box from `low` to `high`, grown by `border`.
fn inside(point: [f64; 3], [low, high]: [[f64; 3]; 2], border: f64) -> bool {
    (0..3).all(|i| point[i] > low[i] - border && point[i] < high[i] + border)
}

/// How far `entity`'s box is grown for the look, or None when a look passes through it.
pub fn border(host: &dyn ServerHost, entity: EntityRef) -> Option<f64> {
    let kind = entity.kind(host)?.id(host);
    // The dragon itself is not hit, its parts are. They share its type.
    if !is_picked(&kind) || entity.is_multipart(host)? {
        return None;
    }
    if host.projectile(entity).is_none() || kind == "minecraft:shulker_bullet" {
        return Some(BORDER);
    }
    // Of the projectiles only those a player can hit back.
    host.entity_type_in_tag(&kind, "minecraft:redirectable_projectile")
        .then_some(FIREBALL_BORDER)
}

/// What `living`, a player or a mob, looks at within `range` blocks. Blocks count by their
/// outline, so tall grass stops the look; fluids do not.
pub fn look_target(host: &dyn ServerHost, living: EntityRef, range: f64) -> Target {
    look(host, living, range).unwrap_or(Target::Nothing)
}

fn look(host: &dyn ServerHost, living: EntityRef, range: f64) -> Option<Target> {
    let level = living.level(host)?;
    let eyes = living.eye_position(host)?;
    let view = living.view_vector(host)?;
    let end: [f64; 3] = std::array::from_fn(|i| eyes[i] + view[i] * range);

    let clip = level.clip_typed(
        host,
        eyes,
        end,
        ClipBlock::Outline,
        ClipFluid::None,
        CollisionContext::Entity(living),
    );
    let (block, end) = match clip.ok()? {
        ClipOutcome::Hit(hit) => {
            let squared: f64 = (0..3).map(|i| (hit.location[i] - eyes[i]).powi(2)).sum();
            (Some((hit.block, squared.sqrt())), hit.location)
        }
        _ => (None, end),
    };

    let mut entities = Vec::new();
    for margin in [BORDER, FIREBALL_BORDER] {
        let hits = level.ray_trace_entities(host, eyes, end, margin, Some(living))?;
        // Nearest first, so the first that counts is enough.
        entities.extend(
            hits.iter()
                .find(|hit| border(host, hit.entity) == Some(margin))
                .map(|hit| (hit.entity, hit.distance)),
        );
    }
    // The trace leaves out the boxes it starts in. Neither gives spectators.
    let around = level.entities_in(
        host,
        eyes.map(|at| at - FIREBALL_BORDER),
        eyes.map(|at| at + FIREBALL_BORDER),
    )?;
    entities.extend(
        around
            .into_iter()
            .filter(|&entity| entity != living)
            .find(|&entity| {
                entity.bounding_box(host).is_some_and(|bounds| {
                    border(host, entity).is_some_and(|border| inside(eyes, bounds, border))
                })
            })
            .map(|entity| (entity, 0.0)),
    );
    Some(nearest(block, entities))
}

/// Whether `entity` is a block on its way to another level, which nothing may take or move now.
pub fn is_crossing(host: &dyn ServerHost, entity: EntityRef) -> bool {
    // One that crosses was asked for its UUID, so it is known.
    entity.known_uuid(host).is_some_and(crossing::frozen)
}

/// Whether the guns may take `entity`, by the settings in force.
pub fn can_grab(host: &dyn ServerHost, entity: EntityRef) -> bool {
    !is_crossing(host, entity)
        && entity.kind(host).is_some_and(|kind| {
            let living = host.living(entity).is_some();
            grabbable(&kind.id(host), living, &settings())
        })
}

fn grabbable(kind: &str, living: bool, settings: &Settings) -> bool {
    match kind {
        _ if is_display(kind) => false,
        // The dragon's parts have its type.
        "minecraft:painting" | "minecraft:ender_dragon" => false,
        "minecraft:player" if !settings.grab_players => false,
        FLYING_BLOCK => true,
        _ => match settings.entity_mode {
            EntityMode::Most => true,
            EntityMode::Living => living,
        },
    }
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: [i32; 3] = [0, 64, 3];

    fn with_mode(entity_mode: EntityMode) -> Settings {
        Settings {
            entity_mode,
            ..Settings::default()
        }
    }

    #[test]
    fn an_entity_counts_only_in_front_of_the_block() {
        let wall = Some((WALL, 3.0));
        assert_eq!(nearest(wall, [("pig", 2.0)]), Target::Entity("pig"));
        assert_eq!(nearest(wall, [("pig", 4.0)]), Target::Block(WALL));
        assert_eq!(nearest(wall, [("pig", 3.0)]), Target::Block(WALL));
    }

    #[test]
    fn the_nearest_entity_wins_whatever_the_order() {
        let (pig, cow) = (("pig", 2.0), ("cow", 0.0));
        assert_eq!(nearest(None, [pig, cow]), Target::Entity("cow"));
        assert_eq!(nearest(None, [cow, pig]), Target::Entity("cow"));
    }

    #[test]
    fn nothing_is_not_a_block() {
        assert_eq!(nearest::<&str>(None, []), Target::Nothing);
        assert_eq!(nearest::<&str>(Some((WALL, 3.0)), []), Target::Block(WALL));
    }

    #[test]
    fn displays_are_neither_seen_nor_taken() {
        for kind in ["block_display", "item_display", "text_display"] {
            let kind = format!("minecraft:{kind}");
            assert!(!is_picked(&kind), "{kind}");
            for mode in [EntityMode::Most, EntityMode::Living] {
                assert!(!grabbable(&kind, false, &with_mode(mode)), "{kind}");
            }
        }
        assert!(is_picked(FLYING_BLOCK));
        assert!(is_picked("minecraft:pig"));
        assert!(!is_picked("minecraft:item"));
    }

    #[test]
    fn eyes_in_the_grown_box_are_inside() {
        let bounds = [[0.0; 3], [1.0; 3]];
        assert!(inside([0.5, 1.05, 0.5], bounds, BORDER));
        assert!(!inside([0.5, 1.15, 0.5], bounds, BORDER));
        assert!(inside([0.5, 1.15, 0.5], bounds, FIREBALL_BORDER));
    }

    #[test]
    fn mode_1_takes_most_entities() {
        let settings = with_mode(EntityMode::Most);
        assert!(grabbable("minecraft:pig", true, &settings));
        assert!(grabbable("minecraft:minecart", false, &settings));
        assert!(grabbable("minecraft:item_frame", false, &settings));
        assert!(grabbable(FLYING_BLOCK, false, &settings));
    }

    #[test]
    fn mode_2_takes_living_ones_and_blocks_in_flight() {
        let settings = with_mode(EntityMode::Living);
        assert!(grabbable("minecraft:pig", true, &settings));
        assert!(!grabbable("minecraft:minecart", false, &settings));
        assert!(grabbable(FLYING_BLOCK, false, &settings));
    }

    #[test]
    fn paintings_and_the_dragon_never() {
        for mode in [EntityMode::Most, EntityMode::Living] {
            let settings = with_mode(mode);
            assert!(!grabbable("minecraft:painting", false, &settings));
            assert!(!grabbable("minecraft:ender_dragon", true, &settings));
            assert!(!grabbable("minecraft:ender_dragon", false, &settings));
        }
    }

    #[test]
    fn players_only_when_allowed() {
        for mode in [EntityMode::Most, EntityMode::Living] {
            let mut settings = with_mode(mode);
            assert!(grabbable("minecraft:player", true, &settings));
            settings.grab_players = false;
            assert!(!grabbable("minecraft:player", true, &settings));
            assert!(grabbable("minecraft:zombie", true, &settings));
        }
    }
}
