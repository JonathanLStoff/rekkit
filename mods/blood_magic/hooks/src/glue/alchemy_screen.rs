use mod_api::*;
use rekkit_hooks::Game;

use super::screens::{self, CHEMISTRY};

const BLOCK: &str = "blood_magic:alchemic_chemistry_set";

pub fn register(_r: &mut dyn Registrar) {}

pub struct ChemistryBlock;

#[mod_api::horizon_part]
impl BlockPart for ChemistryBlock {

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.native_block(event.click.pos) != BLOCK || game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ChemistryBlock {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(&CHEMISTRY))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(event.draw, event.origin, &CHEMISTRY);
    }
}
