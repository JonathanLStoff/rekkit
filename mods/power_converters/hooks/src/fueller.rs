use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, game, game::Stack};

const JETPACK: &str = "inrustrialcraft_2:jetpack";
const TANK: &str = "buildrust:tank";
const FUEL: &str = "buildrust:fuel";
const SLOTS: usize = 41;

struct Part;

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key("power_converters:jetpack_fueller");
    r.item_part(key, Part);
}

#[mod_api::horizon_part]
impl ItemPart for Part {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, Some(event.stack));
        fill(&mut game, event.click.pos, event.click.hit.face)?;
        Some(InteractionResult::Success)
    }
}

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

fn fill(game: &mut Game<'_>, pos: [i32; 3], face: [i32; 3]) -> Option<()> {
    if game.native_block(pos) != TANK {
        return None;
    }
    let side = game::face(side_of(face)?);
    let per_mb = crate::options::get().jetpack_fuel_per_mb.max(1) as u32;
    let (slot, jetpack) = (0..SLOTS).find_map(|i| {
        let stack = game.slot(i)?;
        (stack.item == JETPACK).then_some((i, stack))
    })?;
    if jetpack.damage == 0 {
        return None;
    }
    let want = (jetpack.damage / per_mb).max(1);
    let (id, available) = game.drain_fluid(pos, side, want, false)?;
    if id != FUEL || available == 0 {
        return None;
    }
    let (_, taken) = game.drain_fluid(pos, side, available, true)?;
    let damage = jetpack.damage.saturating_sub(taken * per_mb);
    game.set_slot(slot, Some(&Stack { damage, ..jetpack }));
    Some(())
}
