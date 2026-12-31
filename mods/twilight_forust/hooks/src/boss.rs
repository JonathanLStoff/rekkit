mod hydra;
mod lich;
mod minoshroom;
mod naga;
mod ram;
pub(crate) mod tower;

use mod_api::*;
use rekkit_hooks::game::Game;

pub(crate) const KIND: &str = "twilight_forust:quest_ram";
const DELAY_KEY: &str = "Delay";
const VIEW_RANGE: f64 = 64.0;
const CROWD_HALF: [f64; 3] = [50.0, 10.0, 50.0];

pub fn register(r: &mut dyn Registrar) {
    ram::register(r);
    register_spawner(
        r,
        "naga_spawner",
        naga::HEAD,
        twilight_forust::boss::naga::SPAWN_RANGE,
    );
    register_spawner(r, "lich_spawner", lich::HEAD, lich::SPAWN_RANGE);
    register_spawner(r, "hydra_spawner", hydra::HEAD, hydra::SPAWN_RANGE);
}

fn register_spawner(r: &mut dyn Registrar, block: &str, boss: &'static str, range: f64) {
    let kind = r.block_entity_type(block).blocks(&[block]).build();
    let part = Spawner {
        boss,
        range,
        delay: twilight_forust::boss::naga::spawn_delay,
    };
    if let Err(error) = r.block_entity_part(&kind, part) {
        log::error!("twilight_forust:{block}: {error:?}");
    }
}

pub(super) fn nbt_int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

pub(crate) fn clear() {
    hydra::clear();
    lich::clear();
    naga::clear();
    tower::clear();
}

pub(crate) fn gone(host: &mut dyn ServerHost, id: u32) {
    close_bar(host, id);
}

pub(super) fn stored_home(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    here: [f64; 3],
) -> [f64; 3] {
    let nbt = entity.nbt(host).unwrap_or_default();
    if let (Some(x), Some(y), Some(z)) = (
        nbt_int(&nbt, "HomeX"),
        nbt_int(&nbt, "HomeY"),
        nbt_int(&nbt, "HomeZ"),
    ) {
        return [f64::from(x), f64::from(y), f64::from(z)];
    }
    let mut add = Compound::default();
    for (key, value) in ["HomeX", "HomeY", "HomeZ"].iter().zip(here) {
        add.insert((*key).into(), Tag::Int(value.round() as i32));
    }
    entity.merge_nbt(host, add);
    here
}

pub(super) fn bar_id(head: u32) -> String {
    format!("{}boss_{head}", super::creature::PREFIX)
}

pub(super) fn open_bar(host: &mut dyn ServerHost, head: u32, name: &str, max: f32) {
    if host.boss_bar(&bar_id(head)).is_some() {
        return;
    }
    let max = max.round() as i32;
    if let Ok(Some(bar)) = host.create_boss_bar(&bar_id(head), Text::literal(name)) {
        bar.set_max(host, max);
        bar.set_value(host, max);
    }
}

pub(super) fn sync_bar(host: &mut dyn ServerHost, head: u32, health: f32) {
    if let Some(bar) = host.boss_bar(&bar_id(head)) {
        bar.set_value(host, health.round() as i32);
    }
}

pub(super) fn close_bar(host: &mut dyn ServerHost, head: u32) {
    if let Some(bar) = host.boss_bar(&bar_id(head)) {
        bar.remove(host);
    }
}

pub(super) fn sync_viewers(
    host: &mut dyn ServerHost,
    head: u32,
    level: LevelRef,
    centre: [f64; 3],
) {
    let Some(bar) = host.boss_bar(&bar_id(head)) else {
        return;
    };
    for player in level.online_players(host).unwrap_or_default() {
        let near = player
            .entity()
            .position(host)
            .is_some_and(|at| distance_sqr(at, centre) <= VIEW_RANGE * VIEW_RANGE);
        if near {
            bar.add_player(host, player);
        } else {
            bar.remove_player(host, player);
        }
    }
}

pub(super) fn leash_home(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    home: [f64; 3],
    here: [f64; 3],
    half: [f64; 3],
) -> bool {
    let outside = (0..3).any(|axis| (here[axis] - home[axis]).abs() > half[axis]);
    if outside {
        entity.teleport_to(host, home, None);
    }
    outside
}

pub(super) fn follow(
    trail: &std::collections::VecDeque<[f64; 3]>,
    index: usize,
    step: usize,
) -> Option<[f64; 3]> {
    trail.get((index + 1) * step).copied()
}

pub(super) fn distance_sqr(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum()
}

pub(super) fn kind_of(host: &mut dyn ServerHost, entity: EntityRef) -> Option<String> {
    let key = entity.kind(host)?;
    Some(key.id(host))
}

pub(crate) fn drop_chance(kind: &str, chance: &mut f32) {
    minoshroom::drop_chance(kind, chance);
}

pub(super) fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    match event.kind {
        "twilight_forust:naga" => naga::tick(host, event.entity),
        "twilight_forust:naga_segment" => naga::segment_tick(host, event.entity),
        "twilight_forust:lich" => lich::tick(host, event.entity),
        "twilight_forust:lich_minion" => lich::minion_tick(host, event.entity),
        "twilight_forust:lich_bolt" | "twilight_forust:lich_bomb" => {
            lich::shot_tick(host, event.entity)
        }
        "twilight_forust:minoshroom" => minoshroom::tick(host, event.entity),
        "twilight_forust:quest_ram" => ram::tick(host, event.entity),
        "twilight_forust:tower_boss" => tower::tick(host, event.entity),
        "twilight_forust:mini_ghast" => tower::lesser_tick(host, event.entity),
        "twilight_forust:hydra" => hydra::tick(host, event.entity),
        "twilight_forust:hydra_head" => hydra::head_tick(host, event.entity),
        "twilight_forust:hydra_mortar" => hydra::mortar_tick(host, event.entity),
        _ => {}
    }
}

pub(super) fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.kind == "twilight_forust:naga_segment" {
        naga::segment_hurt(event);
    }
    if event.kind == "twilight_forust:tower_boss" {
        tower::hurt(event);
    }
    lich::hurt(event);
    hydra::hurt(event);
}

pub(super) fn attack(host: &mut dyn ServerHost, event: &AttackEntityEvent<'_>) {
    if matches!(
        event.kind,
        "twilight_forust:lich_bolt" | "twilight_forust:lich_bomb"
    ) {
        lich::reflect(host, event.entity as u32, event.pos);
    }
}

pub(super) fn interact(
    host: HostSide,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    ram::interact(host, event)
}

struct Spawner {
    boss: &'static str,
    range: f64,
    delay: fn(u32) -> u32,
}

#[mod_api::horizon_part]
impl BlockPart for Spawner {}

#[mod_api::horizon_part]
impl BlockEntityPart for Spawner {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let nbt = &mut event.entity.nbt;
        let delay = match nbt.get(&DELAY_KEY.into()) {
            Some(Tag::Int(left)) => *left,
            _ => (self.delay)(roll(pos)) as i32,
        };
        if delay > 1 {
            nbt.insert(DELAY_KEY.into(), Tag::Int(delay - 1));
            *event.reply = BlockEntityTickReply::Changed;
            return;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let peaceful = game.level.difficulty(game.host) == Some("peaceful");
        let player_near = game
            .level
            .online_players(game.host)
            .unwrap_or_default()
            .into_iter()
            .any(|player| {
                player.is_creative(game.host) != Some(true)
                    && player.is_spectator(game.host) != Some(true)
                    && player.entity().position(game.host).is_some_and(|at| {
                        distance_sqr(at, pos.map(f64::from)) <= self.range * self.range
                    })
            });
        let kind = format!("{}{}", super::creature::PREFIX, self.boss);
        if peaceful || !player_near || crowded(game.host, game.level, pos, &kind) {
            nbt.insert(DELAY_KEY.into(), Tag::Int((self.delay)(roll(pos)) as i32));
            *event.reply = BlockEntityTickReply::Changed;
            return;
        }
        let dimension = game.level.dimension_id();
        let at = pos.map(|v| f64::from(v) + 0.5);
        game.host.summon(dimension, &kind, at, Compound::default());
        if let Some(air) = game
            .host
            .block_key("minecraft:air")
            .and_then(|key| game.host.block_state_default(key))
        {
            let _ = game.level.set_block(
                game.host,
                pos,
                air,
                BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
            );
        }
    }
}

fn crowded(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], kind: &str) -> bool {
    let centre = pos.map(f64::from);
    let min = [0, 1, 2].map(|axis| centre[axis] - CROWD_HALF[axis]);
    let max = [0, 1, 2].map(|axis| centre[axis] + CROWD_HALF[axis]);
    level
        .entities_in(host, min, max)
        .unwrap_or_default()
        .into_iter()
        .any(|entity| kind_of(host, entity).as_deref() == Some(kind))
}

fn roll(pos: [i32; 3]) -> u32 {
    pos.iter().fold(0u32, |acc, v| {
        acc.wrapping_mul(31).wrapping_add(v.unsigned_abs())
    })
}
