use super::map_fill;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge::custom_data_text;
use rekkit_hooks::component_text;

pub const MAGIC: &str = "twilight_forust:magic_map";
pub const MAZE: &str = "twilight_forust:maze_map";
pub const ORE: &str = "twilight_forust:maze_ore_map";
const MAP_ID: &str = "minecraft:map_id";
const SIDE: i32 = 128;
const MIDDLE: i32 = SIDE / 2;
const STRIDE: i32 = 16;
const BAND: i32 = 3;
const MAGIC_RADIUS: i32 = 32;
const MAZE_RADIUS: i32 = 16;
const MAGIC_HEIGHT: i32 = 64;
const STONE: &str = "minecraft:stone";

#[derive(Clone, Copy)]
enum Kind {
    Magic,
    Maze,
    Ore,
}

fn kind(item: &str) -> Option<Kind> {
    match item {
        MAGIC => Some(Kind::Magic),
        MAZE => Some(Kind::Maze),
        ORE => Some(Kind::Ore),
        _ => None,
    }
}

fn map_id(extra: &str) -> Option<i32> {
    match component_text::read(extra)?.get(&MAP_ID.into())? {
        Tag::Int(id) => Some(*id),
        _ => None,
    }
}

fn layer_of(extra: &str) -> Option<i32> {
    custom_data_text(Some(extra)).get("layer")?.parse().ok()
}

pub fn tick(host: &mut dyn ServerHost, holder: PlayerRef) {
    let player = holder.uuid();
    let Some(game) = Game::new(host) else {
        return;
    };
    let game = game.with_player(player, None);
    let Some(held) = game.main_hand() else {
        return;
    };
    let Some(kind) = kind(&held.item) else {
        return;
    };
    let Some(extra) = held.extra.as_deref() else {
        return;
    };
    let Some(id) = map_id(extra) else {
        return;
    };
    let Some(feet) = game.feet() else {
        return;
    };
    let Some(state) = game.level.map_data(&*game.host, id) else {
        return;
    };
    if state.colors.len() != (SIDE * SIDE) as usize {
        return;
    }
    let step = 1i32 << state.scale;
    let here = [
        feet[0].floor() as i32,
        feet[1].floor() as i32,
        feet[2].floor() as i32,
    ];
    let (radius, layer_y) = match kind {
        Kind::Magic => (MAGIC_RADIUS, MAGIC_HEIGHT),
        Kind::Maze | Kind::Ore => {
            let Some(y) = layer_of(extra) else {
                return;
            };
            if (here[1] - y).abs() > BAND {
                return;
            }
            (MAZE_RADIUS, y)
        }
    };
    let centre = [
        MIDDLE + (here[0] - state.center[0]).div_euclid(step),
        MIDDLE + (here[2] - state.center[1]).div_euclid(step),
    ];
    let phase = (game.game_time() as i32).rem_euclid(STRIDE);
    let mut colors = state.colors.clone();
    for x in (phase..SIDE).step_by(STRIDE as usize) {
        for z in 0..SIDE {
            let (dx, dz) = (x - centre[0], z - centre[1]);
            if dx * dx + dz * dz > radius * radius {
                continue;
            }
            let wx = state.center[0] + (x - MIDDLE) * step;
            let wz = state.center[1] + (z - MIDDLE) * step;
            let index = match kind {
                Kind::Magic => game
                    .level
                    .biome_at(&*game.host, [wx, layer_y, wz])
                    .map(|biome| map_fill::biome_index(&biome)),
                Kind::Maze | Kind::Ore => {
                    let ore = matches!(kind, Kind::Ore);
                    column_index(&game, [wx, wz], layer_y, ore)
                }
            };
            if let Some(index) = index {
                colors[(z * SIDE + x) as usize] = map_fill::packed(index);
            }
        }
    }
    game.level.set_map_data(&mut *game.host, id, &colors);
}

fn column_index(game: &Game<'_>, [x, z]: [i32; 2], y: i32, ore: bool) -> Option<u8> {
    if !game.is_loaded([x, y, z]) {
        return None;
    }
    let name = game.native_block([x, y, z]);
    if !ore && name.contains("_ore") {
        return Some(map_fill::block_index(STONE));
    }
    if ore && map_fill::is_stone(&name) {
        for dy in -BAND..=BAND {
            let below = game.native_block([x, y + dy, z]);
            if !map_fill::is_stone(&below) && !below.is_empty() {
                return Some(map_fill::block_index(&below));
            }
        }
    }
    Some(map_fill::block_index(&name))
}
