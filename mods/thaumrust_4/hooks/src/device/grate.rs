use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;

const GRATE: &str = "thaumrust_4:item_grate";
const OPEN: &str = "open";
const POWER: &str = "power";

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("item_grate")
        .blocks(&["item_grate"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, GratePart) {
        log::error!("{GRATE}: {error:?}");
    }
}

pub fn dropped(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at_pos)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let pos = at_pos.map(|v| v.floor() as i32);
    let below = [pos[0], pos[1] - 1, pos[2]];
    let mut game = Game::at(host, level);
    if game.native_block(pos) != GRATE
        || game.native_block_property(pos, OPEN).as_deref() != Some("true")
    {
        return;
    }
    if game.level.is_redstone_conductor(&*game.host, below) == Some(true) {
        return;
    }
    let Some(stack) = game.take_from_entity(entity, || true) else {
        return;
    };
    game.pop_resource(below, stack);
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    if game.native_block(pos) != GRATE {
        return;
    }
    let open = game.native_block_property(pos, OPEN).as_deref() == Some("true");
    game.native_set_block_property(pos, OPEN, if open { "false" } else { "true" });
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

struct GratePart;

#[mod_api::horizon_part]
impl BlockPart for GratePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for GratePart {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != GRATE {
            return;
        }
        let powered = game.native_neighbor_signal(pos) > 0;
        let view = &mut *event.entity;
        let last: bool = machine::get(&view.nbt, POWER).unwrap_or(false);
        if powered == last {
            return;
        }
        machine::put(&mut view.nbt, POWER, &powered);
        game.native_set_block_property(pos, OPEN, if powered { "true" } else { "false" });
    }
}
