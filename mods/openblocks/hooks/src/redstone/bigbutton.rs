//! The big button in the world: a press sets its state and the ticks left, its block entity's tick
//! lets it up again. Its one slot is the engine's container (`bigbutton_screen`).

use mod_api::*;
use ox::redstone::bigbutton::{count_down, hold_ticks, signal};
use rekkit_hooks::game::Game;

use super::{Side, fallen, on_wall, truth};

pub const BUTTON: &str = "openblocks:bigbutton";

const FACING: &str = "facing";
const ACTIVE: &str = "active";
/// Saved, where the original forgets it and a loaded button stays pressed.
const TICKS: &str = "tickCounter";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let air = r.block_key("minecraft:air");
    let entity = r
        .block_entity_type("bigbutton")
        .blocks(&["bigbutton"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, BigButton { air }) {
        log::error!("{BUTTON}: {error:?}");
    }
}

struct BigButton {
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for BigButton {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let Some(facing) = Side::of(event.context.face) else {
            return Some(None);
        };
        if !on_wall(level, event.context.pos, facing) {
            return Some(None);
        }
        let states = level.block_states();
        Some(event.state.with(&states, FACING, facing.name).ok())
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let facing = Side::named(level.state_property(event.state, FACING)?)?;
        if event.direction != facing.opposite().side || on_wall(level, event.pos, facing) {
            return None;
        }
        fallen(level, self.air)
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let active = level.state_property(event.state, ACTIVE) == Some("true");
        let facing = level
            .state_property(event.state, FACING)
            .and_then(Side::named);
        let at_wall = facing.is_some_and(|facing| facing.opposite().side == event.face);
        event.signal = signal(active, event.direct, at_wall);
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let mut game = Game::at(host, level).with_player(event.click.player, None);
        if game.is_sneaking() {
            game.open_menu(pos, player);
        } else {
            press(&mut game, pos);
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BigButton {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(Tag::Int(ticks)) = event.entity.nbt.get(&TICKS.into()).cloned() else {
            // The engine gives a new block entity its slot with its first written tick.
            event.entity.nbt.insert(TICKS.into(), Tag::Int(0));
            return;
        };
        let Some(left) = count_down(ticks) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        event.entity.nbt.insert(TICKS.into(), Tag::Int(left));
        if left == 0
            && let Some(mut game) = Game::new(host)
        {
            click(&mut game, event.pos, 0.5);
            stand(&mut game, event.pos, false);
        }
    }
}

fn press(game: &mut Game, pos: [i32; 3]) {
    let count = game.item_slot(pos, 0).map(|stack| stack.count());
    let ticks = hold_ticks(count.and_then(|count| i32::try_from(count).ok()));
    game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(TICKS.into(), Tag::Int(ticks));
    });
    stand(game, pos, true);
    click(game, pos, 0.6);
}

/// Up or down, and told to the neighbours of the button and of the wall it hangs on.
fn stand(game: &mut Game, pos: [i32; 3], active: bool) {
    if !game.native_set_block_property(pos, ACTIVE, truth(active)) {
        return;
    }
    let facing = game
        .native_block_property(pos, FACING)
        .and_then(|name| Side::named(&name));
    if let Some(facing) = facing {
        game.native_update_signal_neighbors(facing.opposite().next(pos));
    }
}

/// `random.click` as it is: the game's button sounds have their own volume and pitch.
fn click(game: &mut Game, pos: [i32; 3], pitch: f32) {
    let middle = pos.map(|v| f64::from(v) + 0.5);
    game.play_sound("minecraft:block.dispenser.dispense", middle, 0.3, pitch);
}
