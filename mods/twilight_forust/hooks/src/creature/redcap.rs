use super::bites::due;
use super::shy::gazes;
use mod_api::*;
use rekkit_hooks::Game;

const DATA: &str = "data";
const PLANT_RANGE_SQR: f64 = 16.0;
const PLANT_PERIOD: i64 = 200;
const TNT_MAX: u32 = 3;
const TNT_FUSE: i16 = 80;
const RUN_SPEED: f64 = 0.4;

#[derive(Default, Clone)]
struct Plant {
    placed: u32,
    last: i64,
}

static PLANTED: AttachmentType<Plant> = AttachmentType {
    namespace: "twilight_forust",
    name: "redcap_sapper_tnt",
    default: Plant::default,
    codec: Some(AttachmentCodec {
        encode: |plant| {
            let mut nbt = Compound::default();
            let text = format!("{}|{}", plant.placed, plant.last);
            nbt.insert(DATA.into(), Tag::String(text.as_str().into()));
            Ok(nbt)
        },
        decode: |nbt| {
            let text = match nbt.get(&DATA.into()) {
                Some(Tag::String(text)) => text.to_string_lossy().to_string(),
                _ => String::new(),
            };
            let mut parts = text.split('|');
            let placed = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            let last = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            Ok(Plant { placed, last })
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub fn plant(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let (Some(me), Some(them), Some(level)) = (
        entity.position(host),
        target.position(host),
        entity.level(host),
    ) else {
        return;
    };
    let offset = [me[0] - them[0], me[2] - them[2]];
    let dist_sqr = offset[0] * offset[0] + offset[1] * offset[1];
    let griefing = matches!(
        level.game_rule(host, "minecraft:mob_griefing"),
        Ok(Some(GameRuleValue::Bool(true)))
    );
    if dist_sqr > PLANT_RANGE_SQR || !griefing {
        return;
    }
    let game = Game::at(host, level);
    let now = game.game_time();
    let mut plant = PLANTED
        .get_existing(game.host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default();
    if plant.placed >= TNT_MAX || (plant.placed > 0 && now < plant.last + PLANT_PERIOD) {
        return;
    }
    let feet = me.map(|v| v.floor() as i32);
    if game.native_block(feet) != "minecraft:air" {
        return;
    }
    let dimension = level.dimension_id().to_string();
    let mut fuse = Compound::default();
    fuse.insert("fuse".into(), Tag::Short(TNT_FUSE));
    let at = [feet[0] as f64 + 0.5, feet[1] as f64, feet[2] as f64 + 0.5];
    if game
        .host
        .summon(&dimension, "minecraft:tnt", at, fuse)
        .is_none()
    {
        return;
    }
    plant.placed += 1;
    plant.last = now;
    let length = dist_sqr.sqrt().max(1e-6);
    entity.set_velocity(
        game.host,
        [
            offset[0] / length * RUN_SPEED,
            0.0,
            offset[1] / length * RUN_SPEED,
        ],
    );
    if let Err(error) = PLANTED.set(game.host, Holder::Entity(id), plant) {
        log::error!("twilight_forust: a sapper's TNT count was not saved: {error:?}");
    }
}

const AVOID_SQR: f64 = 36.0;
const FLEE_SPEED: f64 = 0.3;
const AVOID_PERIOD: u32 = 4;

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    if !due(id, AVOID_PERIOD) {
        return;
    }
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let (Some(me), Some(them)) = (entity.position(host), target.position(host)) else {
        return;
    };
    let offset = [me[0] - them[0], me[1] - them[1], me[2] - them[2]];
    let dist_sqr: f64 = offset.iter().map(|v| v * v).sum();
    if dist_sqr > AVOID_SQR || dist_sqr < 1e-6 {
        return;
    }
    if !gazes(host, target, offset, dist_sqr) {
        return;
    }
    let horizontal = (offset[0] * offset[0] + offset[2] * offset[2])
        .sqrt()
        .max(1e-6);
    let push = [
        offset[0] / horizontal * FLEE_SPEED,
        0.0,
        offset[2] / horizontal * FLEE_SPEED,
    ];
    entity.set_velocity(host, push);
}
