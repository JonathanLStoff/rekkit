use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::Game;
use tc::arcane_bore::{TURN_SOUND, TURN_VOLUME, toward, turn_pitch};
use tc::arcane_bore_base::{BLOCK, FACING, turns};
use tc::crystal_cluster::facing_name;
use tc::items::wand_vis::CastingWand;

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Base);
    for wand in CastingWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, OnBase);
    }
}

pub fn clicked(click: &BlockClick<'_>) -> Option<Side> {
    let mut sides = Side::ALL.into_iter();
    sides.find(|side| side.offset() == click.hit.face)
}

pub fn turn(game: &mut Game, pos: [i32; 3], property: &str, to: Side, player: u128) {
    game.native_set_block_property(pos, property, facing_name(to));
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_float());
    ring(game.host, player, turn_pitch(roll.unwrap_or(0.5)));
}

fn ring(host: &mut dyn ServerHost, player: u128, pitch: f32) {
    if let Some(player) = host.player(player) {
        player.play_sound(host, TURN_SOUND, SoundSource::Blocks, TURN_VOLUME, pitch);
    }
}

struct Base;

#[mod_api::horizon_part]
impl BlockPart for Base {
    fn should_redstone_wire_connect_to(
        &self,
        _: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        event.connected = event.direction.is_some();
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let side = facing_name(toward(event.context.yaw));
        Some(event.state.with(&states, FACING, side).ok())
    }
}

struct OnBase;

#[mod_api::horizon_part]
impl ItemPart for OnBase {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(click.dimension.key().id())?;
        let mut game = Game::at(host, level);
        let side = clicked(click).filter(|side| turns(*side))?;
        if game.native_block(click.pos) != BLOCK {
            return None;
        }
        turn(&mut game, click.pos, FACING, side, click.player);
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::{ModPhase, PhaseOwner};
    use mod_api::testing::{FakeHost, with_mods};

    #[test]
    #[should_panic(expected = "player_play_sound")]
    fn only_the_player_who_clicked_hears_the_turn() {
        with_mods(Vec::<ModEntry>::new().into(), || {
            let mut fake = FakeHost::new();
            fake.join(1, 10);
            let _world = PhaseOwner::scope(ModPhase::World);
            ring(&mut fake, 1, 1.0);
        });
    }
}
