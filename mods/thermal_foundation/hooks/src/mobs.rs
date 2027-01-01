use crate::bolts;
use mod_api::*;
use tf::mobs::{Action, AttackInput, AttackState, MOBS, MobSpec, step};

pub const NAMESPACE: &str = "thermal_foundation:";
const EYE: f64 = 1.62;
const SHOT_HEIGHT: f64 = 1.4;
const FACE_OVERLAP: f64 = 2.0;
const HOVER_OFFSET: f64 = 2.0;
const HOVER_RISE: f64 = 0.3;
const SINK_SCALE: f64 = 0.6;
const FALL: f64 = 0.02;
const CHASE_GAP: f64 = 6.0;
const CHASE_SCALE: f64 = 0.1;

pub fn register(r: &mut dyn Registrar) {
    bolts::register(r);
    for (index, spec) in MOBS.iter().enumerate() {
        declare(r, spec);
        let id = format!("{NAMESPACE}{}", spec.id);
        r.entity_part(&id, MobPart { index });
    }
}

fn declare(r: &mut dyn Registrar, spec: &MobSpec) {
    let id = format!("{NAMESPACE}{}", spec.id);
    if let Err(error) = r.declare_general_entity(
        &id,
        GeneralEntityCategory::Monster,
        0.6,
        1.8,
        GeneralSavePolicy::Save,
        true,
        64,
        3,
        1,
        &[],
    ) {
        log::error!("thermal_foundation: entity {id} not declared: {error:?}");
        return;
    }
    let attributes = vec![
        ("minecraft:max_health".into(), f64::from(spec.max_health)),
        (
            "minecraft:movement_speed".into(),
            f64::from(spec.movement_speed),
        ),
        (
            "minecraft:follow_range".into(),
            f64::from(spec.follow_range),
        ),
        (
            "minecraft:attack_damage".into(),
            f64::from(spec.melee_damage),
        ),
    ];
    if let Err(error) = r.declare_entity_attributes(&id, "minecraft:blaze", attributes) {
        log::error!("thermal_foundation: attributes for {id} not declared: {error:?}");
    }
    let rule = SpawnPlacementRule {
        placement: SpawnPlacementType::OnGround,
        heightmap: Heightmap::MotionBlockingNoLeaves,
        spawnable_on: None,
        light: if spec.spawn.light_limit {
            SpawnLight::Dark
        } else {
            SpawnLight::Any
        },
        biome_tag: None,
    };
    if let Err(error) = r.declare_spawn_placement(&id, rule) {
        log::error!("thermal_foundation: spawn placement for {id} not declared: {error:?}");
    }
}

static ATTACK: AttachmentType<AttackState> = AttachmentType {
    namespace: "thermal_foundation",
    name: "mob_attack",
    default: AttackState::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

struct MobPart {
    index: usize,
}

#[mod_api::horizon_part]
impl EntityPart for MobPart {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity, self.index);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef, index: usize) {
    let spec = &MOBS[index];
    let (Some(level), Some(pos), Some(vel)) = (
        entity.level(host),
        entity.position(host),
        entity.velocity(host),
    ) else {
        return;
    };
    let mut state = ATTACK
        .get_existing(host, Holder::Entity(entity.id()))
        .ok()
        .flatten()
        .unwrap_or_default();
    state.cooldown = (state.cooldown - 1).max(0);
    let mut next = vel;
    match nearest_target(&*host, level, pos, spec.follow_range) {
        Some((target, tpos)) => {
            let delta = [0, 1, 2].map(|axis| tpos[axis] - pos[axis]);
            let horiz = (delta[0] * delta[0] + delta[2] * delta[2]).sqrt();
            let distance = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
            if horiz > CHASE_GAP {
                let scale = CHASE_SCALE * f64::from(spec.movement_speed);
                next[0] = delta[0] / horiz * scale;
                next[2] = delta[2] / horiz * scale;
            } else {
                next[0] *= 0.5;
                next[2] *= 0.5;
            }
            next[1] = hover(next[1], tpos[1], pos[1]);
            let input = AttackInput {
                distance: distance as f32,
                vertical_overlap: delta[1].abs() < FACE_OVERLAP,
            };
            let (action, after) = step(state, input);
            state = after;
            match action {
                Action::Melee => {
                    let _ =
                        target.hurt(host, "minecraft:mob_attack", spec.melee_damage, None, None);
                }
                Action::Shoot => {
                    let origin = [pos[0], pos[1] + SHOT_HEIGHT, pos[2]];
                    let aim = [tpos[0], tpos[1] + EYE, tpos[2]];
                    bolts::launch(host, level, origin, aim, index);
                }
                Action::WindUp | Action::Wait => {}
            }
        }
        None => {
            next[0] *= 0.5;
            next[2] *= 0.5;
            next[1] = fall(next[1]);
        }
    }
    let end = [0, 1, 2].map(|axis| pos[axis] + next[axis]);
    let at = level
        .clip(&*host, pos, end, ClipBlock::Collider, ClipFluid::None)
        .filter(|hit| !hit.miss)
        .map_or(end, |hit| hit.location);
    if at != end {
        next[0] = 0.0;
        next[2] = 0.0;
    }
    let _ = entity.teleport_to(host, at, None);
    let _ = entity.set_velocity(host, next);
    if level
        .with_random(host, |random| random.next_double())
        .is_some_and(|roll| roll < 1.0 / f64::from(spec.ambient_roll))
    {
        level.play_sound(
            host,
            &format!("{NAMESPACE}{}", spec.ambient_sound),
            at,
            SoundSource::Hostile,
            0.2,
            0.5,
        );
    }
    let _ = ATTACK.set(host, Holder::Entity(entity.id()), state);
}

fn hover(vy: f64, target_y: f64, mob_y: f64) -> f64 {
    if target_y > mob_y + HOVER_OFFSET {
        vy + (HOVER_RISE - vy) * 0.3
    } else if vy < 0.0 {
        vy * SINK_SCALE
    } else {
        vy - FALL
    }
}

fn fall(vy: f64) -> f64 {
    if vy < 0.0 { vy * SINK_SCALE } else { vy - FALL }
}

fn visible(host: &dyn ServerHost, level: LevelRef, from: [f64; 3], to: [f64; 3]) -> bool {
    level
        .clip(host, from, to, ClipBlock::Collider, ClipFluid::None)
        .filter(|hit| !hit.miss)
        .is_none()
}

fn nearest_target(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [f64; 3],
    range: f32,
) -> Option<(EntityRef, [f64; 3])> {
    if level.difficulty(host) == Some("peaceful") {
        return None;
    }
    let range = f64::from(range);
    let low = pos.map(|c| c - range);
    let high = pos.map(|c| c + range);
    let eye = [pos[0], pos[1] + EYE, pos[2]];
    level
        .entities_in(host, low, high)?
        .into_iter()
        .filter_map(|entity| {
            let player = host.player(entity.known_uuid(host)?)?;
            if player.is_spectator(host) != Some(false) || player.is_creative(host) != Some(false) {
                return None;
            }
            let at = entity.position(host)?;
            let there = [at[0], at[1] + EYE, at[2]];
            visible(host, level, eye, there).then_some((entity, at))
        })
        .min_by(|a, b| {
            let da: f64 = (0..3).map(|i| (a.1[i] - pos[i]).powi(2)).sum();
            let db: f64 = (0..3).map(|i| (b.1[i] - pos[i]).powi(2)).sum();
            da.total_cmp(&db)
        })
}
