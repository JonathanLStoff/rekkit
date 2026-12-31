use mod_api::*;
use rekkit_hooks::Game;

pub const HORN: &str = "twilight_forust:crumble_horn";
const USE_TICKS: i32 = 72000;
const START_TICK: i32 = 10;
const PERIOD: i32 = 5;
const REACH: f64 = 3.0;
const RADIUS: i32 = 2;
const SOUND: &str = "minecraft:entity.sheep.ambient";
const AIR: &str = "minecraft:air";
const STONE: &str = "minecraft:stone";
const COBBLE: &str = "minecraft:cobblestone";
const STONE_BRICKS: &str = "minecraft:stone_bricks";
const CRACKED_BRICKS: &str = "minecraft:cracked_stone_bricks";
const GRAVEL: &str = "minecraft:gravel";
const DIRT: &str = "minecraft:dirt";
const MAZESTONE: &str = "twilight_forust:mazestone";
const CRACKED_MAZESTONE: &str = "twilight_forust:cracked_mazestone_brick";

pub struct Horn;

#[mod_api::horizon_part]
impl ItemPart for Horn {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        super::hold(host, event)
    }
}

pub fn tick(host: &mut dyn ServerHost, holder: PlayerRef) {
    let player = holder.uuid();
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, None);
    if game.main_hand().is_none_or(|s| s.item != HORN) {
        return;
    }
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let Some(left) = living.item_use_remaining(&*game.host) else {
        return;
    };
    let used = USE_TICKS - left;
    if left <= 0 || left >= USE_TICKS || used < START_TICK || used % PERIOD != 0 {
        return;
    }
    let Some([eye, view]) = game.sight() else {
        return;
    };
    let Some(feet) = game.feet() else {
        return;
    };
    game.play_sound(SOUND, feet, 1.0, 0.8);
    let centre = [0, 1, 2].map(|i| (eye[i] + view[i] * REACH).floor() as i32);
    for dx in -RADIUS..RADIUS {
        for dy in -RADIUS..RADIUS {
            for dz in -RADIUS..RADIUS {
                let pos = [centre[0] + dx, centre[1] + dy, centre[2] + dz];
                crumble_one(&mut game, pos);
            }
        }
    }
}

fn crumble_one(game: &mut Game, pos: [i32; 3]) {
    if game.main_hand().is_none_or(|s| s.item != HORN) {
        return;
    }
    let id = game.native_block(pos);
    let (next, chance) = match id.as_str() {
        STONE => (Some(COBBLE), 5),
        STONE_BRICKS => (Some(CRACKED_BRICKS), 5),
        MAZESTONE => (Some(CRACKED_MAZESTONE), 5),
        COBBLE => (Some(GRAVEL), 5),
        GRAVEL | DIRT => (None, 20),
        _ => return,
    };
    if !free(game, pos) || roll(game, chance) != 0 {
        return;
    }
    match next {
        Some(block) => {
            game.set_block(pos, block);
        }
        None => {
            let drops = game.block_drops(pos);
            game.set_block(pos, AIR);
            for stack in drops {
                game.pop_resource(pos, stack);
            }
        }
    }
    game.damage_held(1);
}

fn roll(game: &mut Game, bound: i32) -> i32 {
    let level = game.level;
    level
        .with_random(&mut *game.host, |random| random.next_int_bound(bound))
        .and_then(Result::ok)
        .unwrap_or(0)
}

fn free(game: &Game, pos: [i32; 3]) -> bool {
    let host: &dyn ServerHost = &*game.host;
    let Some(state) = game.level.block_state(host, pos) else {
        return false;
    };
    let breakable = host
        .block_states()
        .destroy_speed(state)
        .is_some_and(|hardness| hardness >= 0.0);
    breakable && host.block_entity(game.level, pos).is_none()
}
