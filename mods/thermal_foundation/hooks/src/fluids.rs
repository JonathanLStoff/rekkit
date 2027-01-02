use std::sync::atomic::{AtomicU64, Ordering};

use mod_api::*;
use rekkit_hooks::{Game, game};
use tf::fluids::{self, Fluid};

const PREFIX: &str = "thermal_foundation:";
const CONVERT_ODDS: u64 = 3;
const CONVERT_PERIOD: u64 = 8;
const GLOWSTONE_MAX_HEIGHT: i32 = 120;
const SIDES: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

static SEED: AtomicU64 = AtomicU64::new(0x6A09_E667_F3BC_C908);
static CONTACT_TICK: AtomicU64 = AtomicU64::new(0);

pub fn register(r: &mut dyn Registrar) {
    for fluid in fluids::ALL {
        let key = r.block_key(&format!("{PREFIX}{}", fluid.name()));
        r.block_part(key, FluidBlock(fluid));
        r.fluid_part(&format!("{PREFIX}{}", fluid.name()), FluidRules(fluid));
    }
}

fn roll(bound: u64) -> u64 {
    game::sample(&SEED, bound)
}

fn fluid_of(block: &str) -> Option<Fluid> {
    let name = block.strip_prefix(PREFIX)?;
    fluids::ALL.into_iter().find(|f| f.name() == name)
}

pub fn entity_tick(host: &mut dyn ServerHost, entity: u32) {
    let Some(handle) = host.entity(entity) else {
        return;
    };
    let Some([x, y, z]) = handle.position(&*host) else {
        return;
    };
    let feet = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.host.living(handle).is_none() {
        return;
    }
    let tick = CONTACT_TICK.fetch_add(1, Ordering::Relaxed);
    if tick.is_multiple_of(CONVERT_PERIOD) {
        convert_around(&mut game, feet);
    }
    let Some(fluid) = fluid_of(&game.native_block(feet)) else {
        return;
    };
    if let Some(next) = handle
        .velocity(&*game.host)
        .and_then(|velocity| fluids::motion_in(fluid, velocity))
    {
        let _ = handle.set_velocity(game.host, next);
    }
    let Some(living) = game.host.living(handle) else {
        return;
    };
    let Some(period) = fluid.contact_ticks() else {
        return;
    };
    if !tick.is_multiple_of(period as u64) {
        return;
    }
    let kind = handle
        .kind(&*game.host)
        .map(|k| k.id(&*game.host).to_string())
        .unwrap_or_default();
    if let Some(radius) = fluid
        .creeper_blast()
        .filter(|_| kind == "minecraft:creeper")
    {
        handle.discard(game.host);
        let _ = game.level.explode(
            game.host,
            None,
            [x, y, z],
            radius,
            true,
            ExplosionInteraction::Block,
            ExplosionSettings::default(),
        );
        return;
    }
    if fluid == Fluid::Cryotheum
        && matches!(kind.as_str(), "minecraft:zombie" | "minecraft:creeper")
    {
        handle.discard(game.host);
        let body = EntitySpawn::new(SpawnBody::General);
        let _ = game
            .level
            .spawn_entity(game.host, "minecraft:snow_golem", [x, y, z], &body);
        return;
    }
    let potions = fluids::contact_potions(fluid, &kind);
    for potion in potions {
        if let Some(key) = game.host.effect_key(potion.id) {
            let effect = ActiveEffect::new(
                key,
                potion.ticks,
                i32::from(potion.level) - 1,
                false,
                true,
                true,
            );
            living.add_effect(game.host, &effect);
        }
    }
    if let Some(amount) = fluids::cryotheum_damage(&kind).filter(|_| fluid == Fluid::Cryotheum) {
        let _ = handle.hurt(game.host, "minecraft:freeze", amount, None, None);
    }
    if fluid == Fluid::Ender {
        teleport_near(&mut game, handle, feet, fluids::ENDER_CONTACT_RANGE);
    }
    if fluid == Fluid::Mana && roll(fluids::MANA_CONTACT_ODDS.into()) == 0 {
        teleport_near(&mut game, handle, feet, fluids::MANA_CONTACT_RANGE);
    }
}

fn teleport_near(game: &mut Game<'_>, handle: EntityRef, feet: [i32; 3], range: i32) {
    let rolls = [
        roll((2 * range + 1) as u64) as i32,
        roll(8) as i32,
        roll((2 * range + 1) as u64) as i32,
    ];
    let [dx, dy, dz] = fluids::teleport_offset(rolls);
    let at = [feet[0] + dx, feet[1] + dy, feet[2] + dz];
    if game.native_block(at) == "minecraft:air" {
        let _ = handle.teleport_to(game.host, at.map(|v| f64::from(v) + 0.5), None);
    }
}

fn convert_around(game: &mut Game<'_>, center: [i32; 3]) {
    for _ in 0..2 {
        let pos = [
            center[0] + roll(9) as i32 - 4,
            center[1] + roll(5) as i32 - 2,
            center[2] + roll(9) as i32 - 4,
        ];
        let Some(fluid) = fluid_of(&game.native_block(pos)) else {
            continue;
        };
        if roll(CONVERT_ODDS) != 0 {
            continue;
        }
        rise(game, pos, fluid);
        let side = SIDES[roll(6) as usize];
        let near = [pos[0] + side[0], pos[1] + side[1], pos[2] + side[2]];
        if let Some(next) = fluids::convert(fluid, &game.native_block(near)) {
            game.set_block(near, next);
        }
    }
}

fn rise(game: &mut Game<'_>, pos: [i32; 3], fluid: Fluid) {
    let above = [pos[0], pos[1] + 1, pos[2]];
    if game.native_block_property(pos, "level").as_deref() != Some("0") {
        return;
    }
    if fluid == Fluid::Glowstone && pos[1] >= GLOWSTONE_MAX_HEIGHT {
        game.set_block(pos, "minecraft:glowstone");
    } else if fluid.rises() && game.native_block(above) == "minecraft:air" {
        game.set_block(above, &format!("{PREFIX}{}", fluid.name()));
        game.set_block(pos, "minecraft:air");
    }
}

struct FluidBlock(Fluid);

#[mod_api::horizon_part]
impl BlockPart for FluidBlock {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = self.0 == Fluid::Redstone;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if self.0 == Fluid::Redstone {
            let states = level.block_states();
            let depth = event
                .state
                .property(&states, "level")
                .ok()
                .flatten()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            event.signal = fluids::redstone_power(self.0, depth);
        }
    }
}

struct FluidRules(Fluid);

#[mod_api::horizon_part]
impl FluidPart for FluidRules {
    fn fluid_rules(&self, _: &dyn LevelHost, event: &mut FluidRulesEvent<'_>) {
        event.drop_off = self.0.drop_off();
    }
}
