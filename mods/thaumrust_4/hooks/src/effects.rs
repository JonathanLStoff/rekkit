use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use mod_api::*;
use rekkit_hooks::Game;
use tc::trees::Dice;
use tc::warp::{self, Kind};

use crate::flux;
use crate::knowledge::{self, Rolls};

const PURIFYING: &str = "thaumrust_4:purifying_fluid";
const SALTS: &str = "thaumrust_4:purifying_bath_salts";
const SOAP: &str = "thaumrust_4:sanitizing_soap";
const CURES: [&str; 2] = ["minecraft:rotten_flesh", "thaumrust_4:zombie_brain"];
const WATER: &str = "minecraft:water";

#[derive(Clone, Copy)]
struct Keys {
    ward: EffectKey,
    gaze: EffectKey,
    hunger: EffectKey,
    scorned: EffectKey,
    exhaustion: EffectKey,
    thaum: EffectKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static TICKS: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());

const GAZE_TICKS: i32 = 80;
const GAZE_EVERY: u32 = 10;
const HUNGER_EVERY: u32 = 20;
const SCORN_EVERY: u32 = 40;
const DARK_EVERY: u32 = 100;
const DARK_TICKS: i32 = 300;
const THAUM_EVERY: u32 = 20;
const THAUM_ODDS: u32 = 15;
const DAY: i64 = 24000;
const DAY_HALF: i64 = 12000;

pub fn register(r: &mut dyn Registrar) {
    let keys = Keys {
        ward: r.effect_key("thaumrust_4:warp_ward"),
        gaze: r.effect_key("thaumrust_4:death_gaze"),
        hunger: r.effect_key("thaumrust_4:unhunger"),
        scorned: r.effect_key("thaumrust_4:sun_scorned"),
        exhaustion: r.effect_key("thaumrust_4:visual_exhaustion"),
        thaum: r.effect_key("thaumrust_4:thaumarhia"),
    };
    if KEYS.set(keys).is_err() {
        log::warn!("thaumrust_4: warp effects registered twice");
    }
}

pub fn warded(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let Some(key) = KEYS.get().map(|keys| keys.ward) else {
        return false;
    };
    host.living(player.entity())
        .and_then(|living| living.effects(host))
        .is_some_and(|effects| effects.into_iter().any(|effect| effect.id == key))
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(keys) = KEYS.get().copied() else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(active) = living.effects(&*host) else {
        return;
    };
    let level = |key: EffectKey| {
        active
            .iter()
            .find(|effect| effect.id == key)
            .map(|effect| effect.amplifier + 1)
    };
    let count = {
        let mut ticks = TICKS.lock().unwrap_or_else(|e| e.into_inner());
        let count = ticks.entry(player.uuid()).or_insert(0);
        *count = count.wrapping_add(1);
        *count
    };
    if !warded(&*host, player) {
        bathe(host, player, keys.ward);
    }
    if level(keys.thaum).is_some() && count.is_multiple_of(THAUM_EVERY) {
        let mut dice = Rolls;
        if dice.below(THAUM_ODDS) == 0 {
            flux::thaumarhia(host, player);
        }
    }
    if let Some(level) = level(keys.gaze).filter(|_| count.is_multiple_of(GAZE_EVERY)) {
        gaze(host, player, keys.gaze, level);
    }
    let hungry = level(keys.hunger).is_some() && count.is_multiple_of(HUNGER_EVERY);
    if let Some(food) = player.food(&*host).filter(|food| hungry && food.level > 0) {
        player.set_food_level(host, food.level - 1);
    }
    if level(keys.scorned).is_some() && count.is_multiple_of(SCORN_EVERY) && sunlit(host, player) {
        player
            .entity()
            .hurt(host, "minecraft:on_fire", 1.0, None, None);
    }
    if let Some(dark) = host
        .effect_key("minecraft:darkness")
        .filter(|_| level(keys.exhaustion).is_some() && count.is_multiple_of(DARK_EVERY))
    {
        living.add_effect(
            host,
            &ActiveEffect::new(dark, DARK_TICKS, 0, false, false, false),
        );
    }
}

pub fn finish(host: HostSide, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let Some(player) = host.acting_player() else {
        return;
    };
    let Some(item) = Game::new(host).map(|game| game.stack(event.stack).item) else {
        return;
    };
    if CURES.contains(&item.as_str()) {
        cure(host, player);
    } else if item == SOAP {
        soap(host, player, event.stack);
    }
}

pub fn dropped(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let pos = at.map(|v| v.floor() as i32);
    let water = {
        let game = Game::at(host, level);
        game.native_block(pos) == WATER
            && game.native_block_property(pos, "level").as_deref() == Some("0")
    };
    if !water || !Game::at(host, level).lying(entity).is_some_and(|stack| stack.item == SALTS) {
        return;
    }
    let mut game = Game::at(host, level);
    if game.take_from_entity(entity, || true).is_none() {
        return;
    }
    game.set_block_with(pos, PURIFYING, &[("level", "0")]);
}

fn cure(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(key) = KEYS.get().map(|keys| keys.hunger) else {
        return;
    };
    if let Some(living) = host.living(player.entity()) {
        living.remove_effect(host, key);
    }
}

fn soap(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack) {
    let mut dice = Rolls;
    let me = player.entity();
    let on_purifying = match (me.position(&*host), me.level(&*host)) {
        (Some(at), Some(level)) => {
            let pos = at.map(|v| v.floor() as i32);
            Game::at(host, level).native_block(pos) == PURIFYING
        }
        _ => false,
    };
    let chance =
        33 + if warded(&*host, player) { 25 } else { 0 } + if on_purifying { 25 } else { 0 };
    let roll = dice.below(100) as i32;
    let uuid = player.uuid();
    knowledge::change(host, uuid, |know| {
        if roll < chance && know.warp.normal > 0 {
            warp::add(&mut know.warp, Kind::Sticky, -1);
        }
        let temp = know.warp.temporary;
        if temp > 0 {
            warp::add(&mut know.warp, Kind::Temporary, -temp);
        }
    });
    if let Some(mut game) = Game::new(host).map(|g| g.with_player(uuid, Some(stack))) {
        game.consume_held();
    }
}

fn bathe(host: &mut dyn ServerHost, player: PlayerRef, ward: EffectKey) {
    let me = player.entity();
    let (Some(at), Some(level)) = (me.position(&*host), me.level(&*host)) else {
        return;
    };
    let pos = at.map(|v| v.floor() as i32);
    let mut game = Game::at(host, level);
    let source = game.native_block(pos) == PURIFYING
        && game.native_block_property(pos, "level").as_deref() == Some("0");
    if !source {
        return;
    }
    game.set_block(pos, "minecraft:air");
    let permanent = knowledge::change(host, player.uuid(), |know| know.warp.permanent)
        .unwrap_or(0)
        .max(0);
    let divisor = (f64::from(permanent).sqrt().floor() as i32).max(1);
    let ticks = (200_000 / divisor).min(32_000);
    if let Some(living) = host.living(me) {
        living.add_effect(
            host,
            &ActiveEffect::new(ward, ticks, 0, false, false, false),
        );
    }
}

fn sunlit(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let entity = player.entity();
    let (Some(at), Some(level)) = (entity.position(host), entity.level(host)) else {
        return false;
    };
    let pos = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    level
        .day_time(host)
        .is_some_and(|time| time % DAY < DAY_HALF)
        && level.can_see_sky(host, pos).unwrap_or(false)
}

fn gaze(host: &mut dyn ServerHost, player: PlayerRef, key: EffectKey, level: i32) {
    let range = f64::from((8 + 3 * level).min(24));
    let me = player.entity();
    let (Some(at), Some(level)) = (me.position(&*host), me.level(&*host)) else {
        return;
    };
    let min = [at[0] - range, at[1] - range, at[2] - range];
    let max = [at[0] + range, at[1] + range, at[2] + range];
    let Some(found) = level.entities_in(&*host, min, max) else {
        return;
    };
    let Some(target) = host.living(me) else {
        return;
    };
    for entity in found {
        let Some(mob) = host.mob(entity) else {
            continue;
        };
        let Some(pos) = entity.position(&*host) else {
            continue;
        };
        let near = (0..3).map(|i| (pos[i] - at[i]).powi(2)).sum::<f64>() <= range * range;
        if !near {
            continue;
        }
        let seen = host
            .living(entity)
            .map(|l| l.has_line_of_sight(host, me) == Some(true));
        if seen != Some(true) {
            continue;
        }
        if let Some(living) = host.living(entity) {
            living.add_effect(
                host,
                &ActiveEffect::new(key, GAZE_TICKS, 0, false, true, true),
            );
        }
        mob.set_target(host, Some(target));
    }
}
