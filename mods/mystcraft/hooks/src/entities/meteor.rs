use mod_api::*;
use rekkit_hooks::game::Game;
use std::sync::{Arc, Mutex, PoisonError};

pub const KIND: &str = "mystcraft:meteor";
const ITEM: &str = "mystcraft:crystal";
const SPIN_DEGREES_PER_TICK: f32 = 20.0;

const OPEN: &[&str] = &[
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:water",
    "minecraft:lava",
    "mystcraft:lavastill",
    "mystcraft:lavaflow",
];

static CRYSTAL: Mutex<Option<ItemKey>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    if let Err(error) = r.declare_general_entity(
        "meteor",
        GeneralEntityCategory::Misc,
        0.625,
        0.625,
        GeneralSavePolicy::NoSave,
        true,
        4,
        1,
        1,
        &[],
    ) {
        log::error!("mystcraft: the meteor entity was refused: {error:?}");
    }
    r.entity_part(KIND, Part);
}

pub fn spawn(host: &mut dyn ServerHost, level: LevelRef, pos: [f32; 3], velocity: [f32; 3]) {
    summon(host, level, pos, velocity);
}

pub fn summon(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [f32; 3],
    velocity: [f32; 3],
) -> bool {
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.velocity = velocity.map(f64::from);
    level
        .spawn_entity(host, KIND, pos.map(f64::from), &spawn)
        .is_some()
}

struct Part;

#[mod_api::horizon_part]
impl EntityPart for Part {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let (Some(pos), Some(level), Some(vel)) = (
        entity.position(&*host),
        entity.level(&*host),
        entity.velocity(&*host),
    ) else {
        entity.discard(host);
        return;
    };
    let (bottom, _) = Game::at(&mut *host, level).native_world_height();
    if pos[1] < f64::from(bottom) {
        entity.discard(host);
        return;
    }
    let Some(hit) = contact(&*host, level, pos, vel) else {
        let _ = entity.teleport_to(
            host,
            [pos[0] + vel[0], pos[1] + vel[1], pos[2] + vel[2]],
            None,
        );
        return;
    };
    entity.discard(host);
    detonate(host, level, hit);
}

fn contact(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [f64; 3],
    vel: [f64; 3],
) -> Option<[f64; 3]> {
    let reach = vel.iter().fold(0.0_f64, |most, v| most.max(v.abs()));
    let steps = (reach * 2.0).ceil().max(1.0) as u32;
    (0..=steps)
        .map(|i| {
            let t = f64::from(i) / f64::from(steps);
            [
                pos[0] + vel[0] * t,
                pos[1] + vel[1] * t,
                pos[2] + vel[2] * t,
            ]
        })
        .find(|&at| stopped(host, level, at))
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

pub fn client_tick(host: &dyn ClientHost) {
    let key = Identifier::parse(ITEM)
        .ok()
        .and_then(|id| host.item_key(&id));
    *CRYSTAL.lock().unwrap_or_else(PoisonError::into_inner) = key;
}

struct Drawn;

impl EntityRenderer for Drawn {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let shown = *CRYSTAL.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(item) = shown else {
            return Ok(());
        };
        let stack = ItemStack::of(item);
        let pivot = [0.0; 3];
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], entity.age * SPIN_DEGREES_PER_TICK, pivot);
        draw.translate([-0.5; 3]);
        let drawn = draw.item(&stack, ItemDisplayContext::None, None, 0);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err("mystcraft: the meteor's item model is missing".into())
        }
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(KIND.to_string(), Arc::new(Drawn));
}
