use mod_api::*;
use rekkit_hooks::Game;

const WOODS: [&str; 4] = ["oak", "spruce", "birch", "jungle"];
const MAX_PLANKS: u32 = 4;

pub struct Barricade;

#[mod_api::horizon_part]
impl BlockPart for Barricade {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
        let facing = if quarter % 2 == 0 { "north" } else { "east" };
        event.state.with(&states, "facing", facing).ok().map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.is_sneaking() {
            return None;
        }
        let pos = event.click.pos;
        let wood = wood_of(&game.native_block(pos))?;
        let id = game.item_id(held.item());
        let adds =
            id == format!("minecraft:{wood}_planks") || id.starts_with("tconstruct:barricade_");
        if !adds {
            return None;
        }
        let planks = planks_at(&game, pos);
        if planks >= MAX_PLANKS {
            return None;
        }
        if !game.consume_held() {
            return None;
        }
        game.native_set_block_property(pos, "planks", &(planks + 1).to_string());
        game.play_sound("minecraft:block.wood.place", center(pos), 1.0, 1.0);
        Some(InteractionResult::Success)
    }
}

pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    let pos = event.pos;
    let Some(mut game) = Game::new(host) else {
        return Flow::Continue;
    };
    let Some(wood) = wood_of(&game.native_block(pos)) else {
        return Flow::Continue;
    };
    let planks = planks_at(&game, pos);
    if planks <= 1 {
        return Flow::Continue;
    }
    event.cancelled = true;
    game.native_set_block_property(pos, "planks", &(planks - 1).to_string());
    if let Some(key) = game.key(&format!("tconstruct:barricade_{wood}")) {
        let drop = game.stack(&ItemStack::of(key));
        game.pop_resource(pos, drop);
    }
    Flow::Cancel
}

fn wood_of(block: &str) -> Option<&'static str> {
    WOODS
        .into_iter()
        .find(|wood| block == format!("tconstruct:barricade_{wood}"))
}

fn planks_at(game: &Game<'_>, pos: [i32; 3]) -> u32 {
    game.native_block_property(pos, "planks")
        .and_then(|value| value.parse().ok())
        .unwrap_or(1)
}

fn center(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|c| f64::from(c) + 0.5)
}

pub fn register(r: &mut dyn Registrar) {
    for wood in WOODS {
        let block = r.block_key(&format!("tconstruct:barricade_{wood}"));
        r.block_part(block, Barricade);
    }
}
