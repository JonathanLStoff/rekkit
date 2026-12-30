//! The village highlighter in the world: it looks for villages around it every ten ticks, and
//! gives redstone while it stands in one itself. The lines are `village_highlighter_draw`'s.

use mod_api::*;
use ox::redstone::village_highlighter::{EVERY, corner, pack, scanned, signal};
use rekkit_hooks::game::Game;

use super::{Side, truth};

pub const HIGHLIGHTER: &str = "openblocks:village_highlighter";

const FACING: &str = "facing";
/// Whether it is powered: the clients draw the lines then.
pub const POWERED: &str = "powered";
const IN_VILLAGE: &str = "in_village";
/// The marked sections, as offsets from the block's own.
pub const SECTIONS: &str = "sections";

/// How far off it is drawn, in blocks: its lines reach far.
const VIEW: f64 = 256.0;
/// What its lines may reach past the block.
const REACH: f32 = 200.0;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("village_highlighter")
        .blocks(&["village_highlighter"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, VillageHighlighter) {
        log::error!("{HIGHLIGHTER}: {error:?}");
    }
}

struct VillageHighlighter;

#[mod_api::horizon_part]
impl BlockPart for VillageHighlighter {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        let states = level.block_states();
        let facing = Side::towards_player(event.context.yaw).name;
        let powered = truth(level.try_has_neighbor_signal([x, y, z]) == Some(true));
        let state = event.state.with(&states, FACING, facing);
        Some(
            state
                .and_then(|state| state.with(&states, POWERED, powered))
                .ok(),
        )
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let powered = level.has_neighbor_signal([x, y, z]);
        if (level.state_property(event.state, POWERED) == Some("true")) != powered {
            level.set_block_property([x, y, z], POWERED, truth(powered), 3);
        }
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let in_village = level.state_property(event.state, IN_VILLAGE) == Some("true");
        event.signal = signal(in_village).into();
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for VillageHighlighter {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.game_time() % EVERY != 0 {
            return;
        }
        let pos = event.pos;
        // A setblock command gives no placement to read the power at.
        let powered = game.native_neighbor_signal(pos) > 0;
        turn(&mut game, pos, POWERED, powered);
        let in_village = is_village(&game, pos);
        turn(&mut game, pos, IN_VILLAGE, in_village);

        let marked: Vec<_> = scanned()
            .filter(|offset| is_village(&game, corner(pos, *offset)))
            .collect();
        let packed = pack(&marked);
        let sections = Tag::IntArray(packed);
        if event.entity.nbt.get(&SECTIONS.into()) != Some(&sections) {
            event.entity.nbt.insert(SECTIONS.into(), sections);
            game.host.block_entity_sync(pos);
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(sections) = event.entity.nbt.get(&SECTIONS.into()) {
            sent.insert(SECTIONS.into(), sections.clone());
        }
        Some(sent)
    }

    fn block_entity_view_distance(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = VIEW;
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [
            -REACH,
            -REACH,
            -REACH,
            REACH + 1.0,
            REACH + 1.0,
            REACH + 1.0,
        ];
    }
}

/// Sets a flag of the block, which tells its neighbours.
fn turn(game: &mut Game, pos: [i32; 3], flag: &str, on: bool) {
    if game.native_block_property(pos, flag).as_deref() != Some(truth(on)) {
        game.native_set_block_property(pos, flag, truth(on));
    }
}

/// A section that is not loaded, or outside the world, is no village.
fn is_village(game: &Game, pos: [i32; 3]) -> bool {
    game.level.is_village(&*game.host, pos).unwrap_or(false)
}
