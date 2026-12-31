use crate::quarter::{NAMES, NAMESPACE};
use mod_api::*;
use rekkit_hooks::Game;
use xl::quarter::{Axis, Corner, next_axis, turn};

pub const ITEM: &str = "rustybiomes_xl:log_turner";
const CUSTOM: [&str; 2] = ["fir_log", "acacia_log"];
const SOUND: &str = "minecraft:block.wood.place";
const PITCH: f32 = 1.55;

pub fn is_turnable(name: &str) -> bool {
    CUSTOM.contains(&name) || NAMES.contains(&name)
}

pub fn turned_props(
    name: &str,
    axis: Axis,
    corner: Option<Corner>,
) -> Vec<(&'static str, &'static str)> {
    match corner {
        Some(corner) if NAMES.contains(&name) => {
            let (made, corner) = turn(axis, corner);
            vec![("axis", made.name()), ("corner", corner.name())]
        }
        _ => vec![("axis", next_axis(axis).name())],
    }
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ]
}

pub struct Turner;

#[mod_api::horizon_part]
impl ItemPart for Turner {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?;
        let id = game.native_block(event.pos);
        let name = id.strip_prefix(NAMESPACE)?;
        if !is_turnable(name) {
            return None;
        }
        let axis = game
            .native_block_property(event.pos, "axis")
            .as_deref()
            .and_then(Axis::parse)?;
        let corner = game
            .native_block_property(event.pos, "corner")
            .as_deref()
            .and_then(Corner::parse);
        for (key, value) in turned_props(name, axis, corner) {
            game.native_set_block_property(event.pos, key, value);
        }
        game.play_sound(SOUND, centre(event.pos), 1.0, PITCH);
        Some(InteractionResult::Success)
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let item = registrar.item_key(ITEM);
    registrar.item_part(item, Turner);
}
