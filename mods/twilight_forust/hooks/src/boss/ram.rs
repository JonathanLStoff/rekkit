use super::{KIND, distance_sqr, leash_home, nbt_int, stored_home};
use mod_api::*;
use rekkit_hooks::Game;

const COLOURS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];
const RGB: [[f32; 3]; 16] = [
    [0.976, 1.0, 0.996],
    [0.976, 0.502, 0.114],
    [0.780, 0.306, 0.741],
    [0.227, 0.702, 0.855],
    [0.996, 0.847, 0.239],
    [0.502, 0.780, 0.122],
    [0.953, 0.545, 0.667],
    [0.278, 0.310, 0.322],
    [0.616, 0.616, 0.592],
    [0.086, 0.612, 0.612],
    [0.537, 0.196, 0.722],
    [0.235, 0.267, 0.667],
    [0.514, 0.329, 0.196],
    [0.369, 0.486, 0.086],
    [0.690, 0.180, 0.149],
    [0.114, 0.114, 0.129],
];
const FLAGS: &str = "ColorFlags";
const REWARDED: &str = "Rewarded";
const REWARD: &str = "twilight_forust:crumble_horn";
const BLOCKS: [&str; 5] = [
    "minecraft:diamond_block",
    "minecraft:iron_block",
    "minecraft:emerald_block",
    "minecraft:gold_block",
    "minecraft:lapis_block",
];
const FULL: i32 = 0xFFFF;
const LEASH: [f64; 3] = [13.0, 13.0, 13.0];
const NEAR: f64 = 2.0;
const TEMPT_SQR: f64 = 100.0;
const TEMPT_SPEED: f64 = 0.25;
const SHEEP: &str = "minecraft:entity.sheep.ambient";

fn colour_bit(item: &str) -> Option<i32> {
    let name = item.strip_prefix("minecraft:")?.strip_suffix("_wool")?;
    COLOURS
        .iter()
        .position(|colour| *colour == name)
        .map(|index| 1 << index)
}

static PARTICLE: std::sync::OnceLock<ParticleKey> = std::sync::OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = PARTICLE.set(r.particle_key("minecraft:entity_effect"));
}

pub(super) fn tick(host: &mut dyn ServerHost, id: u32) {
    let _ = step(host, id);
}

fn step(host: &mut dyn ServerHost, id: u32) -> Option<()> {
    let entity = host.entity(id)?;
    let here = entity.position(host)?;
    let home = stored_home(host, entity, here);
    let period = 70 + i64::from(id) % 50;
    if Game::new(host)?.game_time().rem_euclid(period) == 0 {
        leash_home(host, entity, home, here, LEASH);
    }
    let level = entity.level(host)?;
    let mut game = Game::new(host)?;
    let found = level
        .entities_in(&*game.host, here.map(|v| v - NEAR), here.map(|v| v + NEAR))
        .unwrap_or_default();
    for item in found {
        let Some(entry) = game.host.item_entity(item) else {
            continue;
        };
        let Some(stack) = entry.stack(&*game.host) else {
            continue;
        };
        let Some(bit) = colour_bit(&game.item_id(stack.item())) else {
            continue;
        };
        if feed(&mut game, entity, bit).is_some() {
            item.discard(&mut *game.host);
        }
    }
    let nbt = entity.nbt(&mut *game.host).unwrap_or_default();
    let _ = tempt(
        &mut *game.host,
        level,
        entity,
        here,
        nbt_int(&nbt, FLAGS).unwrap_or(0),
    );
    if nbt_int(&nbt, FLAGS) == Some(FULL) && nbt_int(&nbt, REWARDED).unwrap_or(0) == 0 {
        let colour = RGB[game.game_time().rem_euclid(16) as usize];
        sparkle(&mut game, entity, colour, 5);
    }
    Some(())
}

fn tempt(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    here: [f64; 3],
    flags: i32,
) -> Option<()> {
    let target = level
        .online_players(&*host)?
        .into_iter()
        .filter_map(|player| {
            let body = player.entity();
            let at = body.position(&*host)?;
            let held = host
                .living(body)?
                .equipment(&*host, EquipmentSlot::MainHand)?;
            let bit = colour_bit(&held.item().id(&*host))?;
            (flags & bit == 0 && distance_sqr(at, here) <= TEMPT_SQR).then_some(at)
        })
        .min_by(|a, b| distance_sqr(*a, here).total_cmp(&distance_sqr(*b, here)))?;
    let offset = [target[0] - here[0], 0.0, target[2] - here[2]];
    let length = (offset[0] * offset[0] + offset[2] * offset[2]).sqrt();
    if length <= NEAR {
        entity.set_velocity(host, [0.0; 3]);
    } else {
        entity.set_velocity(host, offset.map(|v| v / length * TEMPT_SPEED));
    }
    Some(())
}

fn feed(game: &mut Game<'_>, entity: EntityRef, bit: i32) -> Option<()> {
    let nbt = entity.nbt(&mut *game.host).unwrap_or_default();
    let flags = nbt_int(&nbt, FLAGS).unwrap_or(0);
    if flags & bit != 0 {
        return None;
    }
    let now = flags | bit;
    let mut add = Compound::default();
    add.insert(FLAGS.into(), Tag::Int(now));
    if now == FULL && nbt_int(&nbt, REWARDED).unwrap_or(0) == 0 {
        add.insert(REWARDED.into(), Tag::Int(1));
        drop_reward(game, entity);
    }
    entity.merge_nbt(&mut *game.host, add);
    let pos = entity.position(&*game.host)?;
    let colour = RGB[bit.trailing_zeros() as usize];
    sparkle(game, entity, colour, 50);
    game.play_sound(SHEEP, pos, 5.0, 0.7);
    Some(())
}

fn sparkle(game: &mut Game<'_>, entity: EntityRef, colour: [f32; 3], count: i32) -> Option<()> {
    let pos = entity.position(&*game.host)?;
    let level = entity.level(&*game.host)?;
    let key = *PARTICLE.get()?;
    let options = ParticleOptions::colored(key, [colour[0], colour[1], colour[2], 1.0]);
    level.send_particles(&mut *game.host, &options, None, pos, [0.5; 3], 0.0, count);
    Some(())
}

fn drop_reward(game: &mut Game<'_>, entity: EntityRef) -> Option<()> {
    let pos = entity.position(&*game.host)?;
    let level = entity.level(&*game.host)?;
    for id in std::iter::once(REWARD).chain(BLOCKS) {
        let Some(key) = game.key(id) else {
            continue;
        };
        let Some(stack) = ItemStack::new(key, 1) else {
            continue;
        };
        let _ = level.spawn_item(&mut *game.host, pos[0], pos[1] + 0.5, pos[2], stack, 10);
    }
    Some(())
}

pub(super) fn interact(
    host: HostSide,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    if event.kind != KIND {
        return None;
    }
    let stack = event.stack?;
    let id = event.entity as u32;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    let bit = colour_bit(&game.item_id(stack.item()))?;
    let entity = game.host.entity(id)?;
    if !game.consume_held() {
        return None;
    }
    feed(&mut game, entity, bit)?;
    Some(InteractionResult::Success)
}
