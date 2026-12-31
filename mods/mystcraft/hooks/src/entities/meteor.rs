use mod_api::*;
use rekkit_hooks::game::Game;

pub const KIND: &str = "mystcraft:meteor";

const OPEN: &[&str] = &[
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:water",
    "minecraft:lava",
    "mystcraft:lavastill",
    "mystcraft:lavaflow",
];

pub fn spawn(host: &mut dyn ServerHost, level: LevelRef, pos: [f32; 3], velocity: [f32; 3]) {
    let Some(entity) = level.spawn_mob(host, KIND, pos.map(f64::from), SpawnReason::Event) else {
        return;
    };
    entity.set_velocity(host, velocity.map(f64::from));
}

pub fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        entity.discard(host);
        return;
    };
    let (bottom, _) = Game::at(&mut *host, level).native_world_height();
    if pos[1] < f64::from(bottom) {
        entity.discard(host);
        return;
    }
    if !stopped(&*host, level, pos) {
        return;
    }
    entity.discard(host);
    detonate(host, level, pos);
}

fn stopped(host: &dyn ServerHost, level: LevelRef, pos: [f64; 3]) -> bool {
    let [x, y, z] = pos.map(|at| at.floor() as i32);
    [
        [x, y - 1, z],
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ]
    .into_iter()
    .any(|at| solid(host, level, at))
}

fn solid(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let Some(name) = host.block_state_string(state) else {
        return false;
    };
    let bare = name.split('[').next().unwrap_or_default();
    !OPEN.contains(&bare)
}

fn detonate(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3]) {
    let blasts = [
        ([0.0, 0.0, 0.0], 5.0, false),
        ([0.0, -2.0, 0.0], 10.0, false),
        ([0.0, -4.0, 0.0], 20.0, false),
        ([2.0, -4.0, 0.0], 10.0, true),
    ];
    for (offset, power, fire) in blasts {
        let at = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let _ = level.explode(
            host,
            None,
            at,
            power,
            fire,
            ExplosionInteraction::Mob,
            ExplosionSettings::default(),
        );
    }
}
