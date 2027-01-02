use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;

pub const BLANKS: [&str; 3] = [
    "twilight_forust:blank_magic_map",
    "twilight_forust:blank_maze_map",
    "twilight_forust:blank_maze_ore_map",
];
const MAP_ID: &str = "minecraft:map_id";
const PICTURE: usize = 128 * 128;

struct Kind {
    filled: &'static str,
    scale: u8,
    grid: f64,
    offset: f64,
}

const KINDS: [Kind; 3] = [
    Kind {
        filled: "twilight_forust:magic_map",
        scale: 4,
        grid: 2048.0,
        offset: 0.0,
    },
    Kind {
        filled: "twilight_forust:maze_map",
        scale: 0,
        grid: 128.0,
        offset: 10.0,
    },
    Kind {
        filled: "twilight_forust:maze_ore_map",
        scale: 0,
        grid: 128.0,
        offset: 10.0,
    },
];

pub struct Blank(pub usize);

#[mod_api::horizon_part]
impl ItemPart for Blank {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        make(host, event, self.0)
    }
}

fn make(
    host: &mut dyn ServerHost,
    event: &UseItemEvent<'_>,
    index: usize,
) -> Option<InteractionResult> {
    let kind = &KINDS[index];
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    if game.stack(event.stack).item != BLANKS[index] {
        return None;
    }
    let feet = game.feet()?;
    let center =
        [feet[0], feet[2]].map(|v| ((v / kind.grid).round() * kind.grid + kind.offset) as i32);
    let id = game
        .level
        .new_map(&mut *game.host, center, kind.scale, &vec![0u8; PICTURE])?;
    let layer = feet[1].floor() as i32;
    let extra = ::serde_json::json!([
        [MAP_ID, [3, id]],
        ["minecraft:custom_data", [10, [["layer", [3, layer]]]]]
    ])
    .to_string();
    let filled = Stack {
        item: kind.filled.into(),
        count: 1,
        damage: 0,
        extra: Some(extra),
    };
    game.consume_held();
    if !game.give_whole(&filled) {
        game.pop_resource(feet.map(|v| v.floor() as i32), filled);
    }
    Some(InteractionResult::Success)
}
