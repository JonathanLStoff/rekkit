//! The village highlighter in the world: it looks for villages around it every ten ticks, and
//! gives redstone while it stands in one itself. The lines are `village_highlighter_draw`'s.

use mod_api::*;
use ox::redstone::village_highlighter::{
    EVERY, Redstone, corner, is_powered, pack, scanned, signal,
};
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
        let states = level.block_states();
        let facing = Side::towards_player(event.context.yaw).name;
        Some(event.state.with(&states, FACING, facing).ok())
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
        let pos = event.pos;
        let due = game.game_time() % EVERY == 0;
        if due {
            let in_village = is_village(&game, pos);
            turn(&mut game, pos, IN_VILLAGE, in_village);
        }
        // What it gives comes back from the block it stands on, so the game's own answer to whether
        // it is powered is no use.
        let gives = game.native_block_property(pos, IN_VILLAGE).as_deref() == Some(truth(true));
        let powered = is_powered(&Around(&game), pos, gives);
        turn(&mut game, pos, POWERED, powered);
        if !due {
            return;
        }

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

struct Around<'a, 'b>(&'a Game<'b>);

fn towards(side: [i32; 3]) -> Direction {
    match side {
        [0, -1, 0] => Direction::Down,
        [0, 1, 0] => Direction::Up,
        [0, 0, -1] => Direction::North,
        [0, 0, 1] => Direction::South,
        [-1, 0, 0] => Direction::West,
        _ => Direction::East,
    }
}

impl Redstone for Around<'_, '_> {
    fn wire(&self, at: [i32; 3]) -> Option<i32> {
        let block = self.0.level.block(&*self.0.host, at)?;
        if block.id(&*self.0.host) != "minecraft:redstone_wire" {
            return None;
        }
        self.0.native_block_property(at, "power")?.parse().ok()
    }

    fn conducts(&self, at: [i32; 3]) -> bool {
        let level = self.0.level;
        level.is_redstone_conductor(&*self.0.host, at) == Some(true)
    }

    fn gives(&self, at: [i32; 3], side: [i32; 3]) -> bool {
        let signal = self.0.level.signal(&*self.0.host, at, towards(side));
        signal.is_some_and(|signal| signal > 0)
    }

    fn gives_strongly(&self, at: [i32; 3], side: [i32; 3]) -> bool {
        let level = self.0.level;
        let signal = level.direct_signal(&*self.0.host, at, towards(side));
        signal.is_some_and(|signal| signal > 0)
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
