use std::collections::HashMap;

use blood_magic::ritual::routing::{OUTPUTS, focus_of};
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::bridge;
use rekkit_hooks::{Game, game};

const INPUT: &str = "blood_magic:input_routing_focus";

fn side_of(face: [i32; 3]) -> Option<Side> {
    match face {
        [0, -1, 0] => Some(Side::Down),
        [0, 1, 0] => Some(Side::Up),
        [0, 0, -1] => Some(Side::North),
        [0, 0, 1] => Some(Side::South),
        [-1, 0, 0] => Some(Side::West),
        [1, 0, 0] => Some(Side::East),
        _ => None,
    }
}

fn write_focus(
    game: &mut Game<'_>,
    stack: &ItemStack,
    pos: [i32; 3],
    side: Side,
    limit: Option<u32>,
) {
    let mut stack = stack.clone();
    let [x, y, z] = pos;
    let mut entries = HashMap::from([
        ("xCoord".to_owned(), x.to_string()),
        ("yCoord".to_owned(), y.to_string()),
        ("zCoord".to_owned(), z.to_string()),
        ("direction".to_owned(), (side as u8).to_string()),
    ]);
    if let Some(limit) = limit {
        entries.insert("stackLimit".to_owned(), limit.to_string());
    }
    bridge::set_custom_data(&mut stack, &entries, None);
    let held = game.stack(&stack);
    game.set_held(&held);
}

struct InputFocus;

#[mod_api::horizon_part]
impl ItemPart for InputFocus {

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, Some(event.stack));
        if game.item_id(event.stack.item()) != INPUT {
            return None;
        }
        let side = side_of(event.click.hit.face)?;
        if game
            .native_container_slots(event.click.pos, game::face(side))
            .is_some()
        {
            write_focus(&mut game, event.stack, event.click.pos, side, None);
        }
        game.answer()
    }
}

struct OutputFocus;

#[mod_api::horizon_part]
impl ItemPart for OutputFocus {

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, Some(event.stack));
        focus_of(&game.item_id(event.stack.item()))?;
        let side = side_of(event.click.hit.face)?;
        if let Some(slots) = game.native_container_slots(event.click.pos, game::face(side)) {
            let limit = game.is_sneaking().then(|| {
                slots
                    .iter()
                    .filter_map(|slot| slot.stack.as_ref())
                    .map(|stack| stack.count)
                    .sum::<u32>()
            });
            write_focus(&mut game, event.stack, event.click.pos, side, limit);
        }
        game.answer()
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(INPUT);
    r.item_part(key, InputFocus);
    for (id, _) in OUTPUTS {
        let key = r.item_key(id);
        r.item_part(key, OutputFocus);
    }
}
