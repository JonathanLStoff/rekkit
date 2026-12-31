use mod_api::*;
use rekkit_hooks::eu_machine::wrench::{REMOVE, is_wrench, wear};
use rekkit_hooks::{Game, Stack};

pub fn used(host: &mut dyn ServerHost, event: &UseItemOnEvent<'_>) -> Option<InteractionResult> {
    let held = event.click.stack?;
    let game = Game::new(host)?;
    let id = game.item_id(held.item());
    if !is_wrench(&id) {
        return None;
    }
    let pos = event.click.pos;
    let block = game.native_block(pos);
    compact_solrust::array(&block)?;
    let mut game = game.with_player(event.click.player, Some(held));
    if wear(&mut game, &id, REMOVE) {
        game.set_block(pos, "minecraft:air");
        game.pop_resource(
            pos,
            Stack {
                item: block,
                count: 1,
                damage: 0,
                extra: None,
            },
        );
        let center = pos.map(|c| f64::from(c) + 0.5);
        game.play_sound("inrustrialcraft_2:tools.wrench", center, 1.0, 1.0);
    }
    Some(InteractionResult::Success)
}
