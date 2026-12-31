use super::ID;
use mod_api::*;

const RANGE_SQUARED: f64 = 50.0 * 50.0;

pub fn register(r: &mut dyn Registrar) {
    r.entity_tick_each(ID);
    let attributes = vec![
        ("minecraft:max_health".into(), 10.0),
        ("minecraft:movement_speed".into(), 0.0),
        ("minecraft:knockback_resistance".into(), 1.0),
    ];
    if let Err(error) = r.declare_entity_attributes("scarecrow", "minecraft:giant", attributes) {
        log::error!("{ID}: {error:?}");
    }
}

pub fn ticked(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    if event.kind != ID {
        return;
    }
    if let Some(entity) = host.entity(event.entity) {
        hold(host, entity);
    }
}

fn hold(host: &mut dyn ServerHost, entity: EntityRef) {
    if let Some([x, y, z]) = entity.velocity(host)
        && (x != 0.0 || z != 0.0)
    {
        entity.set_velocity(host, [0.0, y, 0.0]);
    }
    if let Some(yaw) = look_yaw(host, entity) {
        entity.set_rotation(host, yaw, 0.0);
    }
}

fn look_yaw(host: &mut dyn ServerHost, entity: EntityRef) -> Option<f32> {
    let level = entity.level(host)?;
    let [x, _, z] = entity.position(host)?;
    let mut nearest: Option<(f64, [f64; 2])> = None;
    for player in level.online_players(host)? {
        let Some([px, _, pz]) = player.entity().position(host) else {
            continue;
        };
        let (dx, dz) = (px - x, pz - z);
        let dist = dx * dx + dz * dz;
        if dist <= RANGE_SQUARED && nearest.is_none_or(|(best, _)| dist < best) {
            nearest = Some((dist, [dx, dz]));
        }
    }
    let (_, [dx, dz]) = nearest?;
    Some((-dx).atan2(dz).to_degrees() as f32)
}
