mod attach;

use std::hash::{BuildHasher, Hasher};

use ex::mobs;
use mod_api::*;

const BLUE_ID: &str = "tconstruct:blue_slime";
const KING_ID: &str = "tconstruct:king_blue_slime";
const ITEM: &str = "minecraft:item";
const SIZE: &str = "Size";

pub fn register(r: &mut dyn Registrar) {
    let rows: [(&str, f64, f64); 2] =
        [(mobs::BLUE, 4.0, 0.0), (mobs::KING, mobs::KING_HEALTH, 8.0)];
    for (name, health, attack) in rows {
        let attributes = vec![
            ("minecraft:max_health".into(), health),
            ("minecraft:movement_speed".into(), 0.2),
            ("minecraft:attack_damage".into(), attack),
        ];
        if let Err(error) = r.declare_entity_attributes(name, "minecraft:slime", attributes) {
            log::error!("tconstruct: attributes for {name} not declared: {error:?}");
        }
    }
    let rule = SpawnPlacementRule {
        placement: SpawnPlacementType::OnGround,
        heightmap: Heightmap::MotionBlockingNoLeaves,
        spawnable_on: None,
        light: SpawnLight::Dark,
        biome_tag: None,
    };
    if let Err(error) = r.declare_spawn_placement(mobs::BLUE, rule) {
        log::error!("tconstruct: spawn placement for blue slime not declared: {error:?}");
    }
}

fn roll(n: u32) -> u32 {
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u32(n);
    (hasher.finish() % u64::from(n.max(1))) as u32
}

fn size_nbt(size: u8) -> Compound {
    let mut nbt = Compound::default();
    nbt.insert(SIZE.into(), Tag::Int(i32::from(size) - 1));
    nbt
}

fn apply(host: &mut dyn ServerHost, id: u32, health: f64, damage: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    living.set_attribute_base(host, "minecraft:max_health", health);
    living.set_attribute_base(host, "minecraft:attack_damage", f64::from(damage));
    living.set_health(host, health as f32);
}

fn stats(king: bool, size: u8) -> (f64, u32) {
    if king {
        (mobs::KING_HEALTH, mobs::contact_damage(mobs::KING_SIZE))
    } else {
        (mobs::max_health(size), mobs::contact_damage(size))
    }
}

fn settle(host: &mut dyn ServerHost, id: u32, size: u8) {
    attach::put(host, id, size);
    if let Some(body) = host.entity(id) {
        body.merge_nbt(host, size_nbt(size));
    }
    let (health, damage) = stats(false, size);
    apply(host, id, health, damage);
}

pub fn join(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    let king = event.kind == KING_ID;
    if !king && event.kind != BLUE_ID {
        return;
    }
    match attach::get(host, event.entity) {
        Some(size) => {
            let (health, damage) = stats(king, size);
            apply(host, event.entity, health, damage);
        }
        None if king => settle(host, event.entity, mobs::KING_SIZE),
        None => settle(host, event.entity, mobs::spawn_size(&mut roll)),
    }
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if event.kind != BLUE_ID {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(level) = entity.level(host) else {
        return;
    };
    if level.difficulty(host) == Some("peaceful") {
        entity.discard(host);
        return;
    }
    let Some(size) = attach::get(host, event.entity) else {
        return;
    };
    hop(host, event.entity, entity, level, size);
    let Some(at) = entity.position(host) else {
        return;
    };
    let block = at.map(|axis| axis.floor() as i32);
    let bright = level
        .brightness(host, LightLayer::Block, block)
        .is_some_and(|light| light >= 14);
    let next = mobs::shrink(size, bright, &mut roll);
    if next == size {
        return;
    }
    if next == 0 {
        entity.discard(host);
    } else {
        settle(host, event.entity, next);
    }
}

const NEAR_SQ: f64 = 64.0;

fn sq_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum()
}

fn nearest_player(
    host: &dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
) -> Option<(f64, EntityRef)> {
    level
        .online_players(host)?
        .into_iter()
        .filter(|player| player.is_spectator(host) != Some(true))
        .filter_map(|player| {
            let body = player.entity();
            let there = body.position(host)?;
            Some((sq_distance(at, there), body))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

fn hop(host: &mut dyn ServerHost, id: u32, body: EntityRef, level: LevelRef, size: u8) {
    let Some(at) = body.position(host) else {
        return;
    };
    let target = nearest_player(host, level, at);
    if let Some((distance_sq, player)) = &target
        && mobs::touches(size, *distance_sq)
    {
        player.hurt(
            host,
            "minecraft:mob_attack",
            mobs::contact_damage(size) as f32,
            None,
            Some(body),
        );
    }
    if body.on_ground(host) != Some(true) || attach::countdown(host, id) > 0 {
        return;
    }
    let near = target
        .as_ref()
        .is_some_and(|(distance_sq, _)| *distance_sq < NEAR_SQ);
    attach::set_jump(host, id, mobs::jump_delay(near, &mut roll));
    let [x, _, z] = body.velocity(host).unwrap_or_default();
    body.set_velocity(host, [x, mobs::jump_height(size), z]);
}

pub fn experience_drop(host: &mut dyn ServerHost, event: &mut LivingExperienceDropEvent<'_>) {
    if event.kind == KING_ID {
        event.amount = mobs::KING_EXPERIENCE as _;
    } else if event.kind == BLUE_ID {
        let size = attach::get(host, event.entity).unwrap_or(1);
        event.amount = mobs::experience(size) as _;
    }
}

fn drop_food(host: &mut dyn ServerHost, dimension: &str, at: [f64; 3], count: u32) {
    if count == 0 {
        return;
    }
    let mut item = Compound::default();
    item.insert("id".into(), Tag::String(mobs::FOOD.into()));
    item.insert("count".into(), Tag::Int(count as i32));
    let mut nbt = Compound::default();
    nbt.insert("Item".into(), Tag::Compound(item));
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    let _ = host.summon(dimension, ITEM, at, nbt);
}

pub fn died(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) {
    let king = event.kind == KING_ID;
    if !king && event.kind != BLUE_ID {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(at) = entity.position(host) else {
        return;
    };
    let dimension = entity
        .level(host)
        .map(|level| level.dimension_id())
        .unwrap_or_default();
    let size = if king {
        mobs::KING_SIZE
    } else {
        attach::get(host, event.entity).unwrap_or(1)
    };
    let food = mobs::food_drops(size, 0, &mut roll);
    drop_food(host, dimension, at, food);

    if king {
        let children = mobs::king_children(&mut roll);
        for _ in 0..children {
            let kick = mobs::burst_velocity(&mut roll);
            let Some(child) = host.summon(dimension, BLUE_ID, at, size_nbt(1)) else {
                continue;
            };
            attach::put(host, child, 1);
            apply(host, child, mobs::max_health(1), mobs::contact_damage(1));
            if let Some(body) = host.entity(child) {
                body.set_velocity(host, kick);
            }
        }
        return;
    }

    let Some(child_size) = mobs::split_size(size) else {
        return;
    };
    let near = [at[0] + 0.3, at[1], at[2]];
    if let Some(child) = host.summon(dimension, BLUE_ID, near, size_nbt(child_size)) {
        attach::put(host, child, child_size);
        apply(
            host,
            child,
            mobs::max_health(child_size),
            mobs::contact_damage(child_size),
        );
    }
}
