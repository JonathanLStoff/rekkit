//! Both guides in the world (`BlockGuide`, `TileEntityGuide`): how they are placed, what they save
//! and whether they have power, which is a block state because clients draw by it.

use mod_api::*;
use ox::base::config::settings;
use ox::guide::block_entity::{Guide, listens};
use ox::guide::block_model::Orientation;
use rekkit_hooks::game::Game;

use super::item::{keep, kept};
use super::{builder_orbit, controls, shape_draw};

pub const GUIDE: &str = "openblocks:guide";
pub const BUILDER: &str = "openblocks:builder_guide";

const FACING: &str = "facing";
const TURN: &str = "turn";
const ACTIVE: &str = "active";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    for (name, builder) in [("guide", false), ("builder_guide", true)] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Standing { builder }) {
            log::error!("openblocks:{name}: {error:?}");
        }
    }
}

struct Standing {
    builder: bool,
}

/// How the guide of this state stands, and whether it has power.
pub fn read_state(states: &dyn BlockMetadata, state: BlockState) -> (Orientation, bool) {
    let of = |key| state.property(states, key).ok().flatten();
    let stands = Orientation::of(of(FACING).unwrap_or("up"), of(TURN).unwrap_or("0"));
    (stands, of(ACTIVE) == Some("true"))
}

fn standing(
    states: &dyn BlockMetadata,
    state: BlockState,
    stands: Orientation,
) -> Option<BlockState> {
    let (facing, turn) = stands.names()?;
    let state = state.with(states, FACING, facing).ok()?;
    state.with(states, TURN, turn).ok()
}

/// Turns the guide at `pos` to stand so.
pub fn turn(game: &mut Game, pos: [i32; 3], stands: Orientation) {
    let Some(state) = game.level.block_state(&*game.host, pos) else {
        return;
    };
    let turned = standing(&game.host.block_states(), state, stands);
    if let Some(state) = turned {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = game.level.set_block(game.host, pos, state, flags);
    }
}

pub fn number(data: &Compound, name: &str) -> Option<i32> {
    match data.get(&name.into())? {
        Tag::Byte(number) => Some((*number).into()),
        Tag::Short(number) => Some((*number).into()),
        Tag::Int(number) => Some(*number),
        _ => None,
    }
}

/// What a block or an item saved, within the limit of today.
pub fn read(data: &Compound) -> Guide {
    Guide::read(|name| number(data, name), settings().guide.max_half_axis)
}

pub fn write(data: &mut Compound, guide: &Guide) {
    for (name, value) in guide.written() {
        data.insert(name.into(), Tag::Int(value));
    }
}

/// Sets `active` to what the redstone around says, unless the setting has guides not look.
fn look_for_power(level: &mut dyn LevelWriteHost, pos: BlockPos, state: BlockState) {
    if !listens(settings().guide.redstone_sensitivity) {
        return;
    }
    let BlockPos { x, y, z } = pos;
    let powered = level.has_neighbor_signal([x, y, z]);
    let states = level.block_states();
    if read_state(&states, state).1 == powered {
        return;
    }
    let value = if powered { "true" } else { "false" };
    if let Ok(state) = state.with(&states, ACTIVE, value) {
        level.set_block([x, y, z], state, BlockUpdateFlags::CLIENTS);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Standing {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let side = match event.context.face {
            Direction::Down => [0, -1, 0],
            Direction::Up => [0, 1, 0],
            Direction::North => [0, 0, -1],
            Direction::South => [0, 0, 1],
            Direction::West => [-1, 0, 0],
            Direction::East => [1, 0, 0],
        };
        let stands = Orientation::placed_on(side);
        Some(standing(&level.block_states(), event.state, stands))
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(data) = event.stack.and_then(kept) else {
            return;
        };
        let guide = read(&data);
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| write(&mut entity.nbt, &guide));
        game.sync(event.pos);
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        look_for_power(level, event.pos, event.state);
        Flow::Continue
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        look_for_power(level, event.pos, event.state);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.click.hand != Hand::Main {
            return None;
        }
        controls::clicked(host, event.click, self.builder);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        controls::clicked(host, event.click, self.builder);
        Some(InteractionResult::Success)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let BlockPos { x, y, z } = event.pos;
        let level = host.level(&event.dimension.key().to_string())?;
        let data = host.block_entity(level, [x, y, z])?.data(host)?;
        let item = host.item_key(&Identifier::parse(event.block).ok()?)?;
        let mut stack = ItemStack::new(item, 1)?;
        keep(&mut stack, &read(&data));
        Some(stack)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Standing {
    fn block_entity(&self, side: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // A client draws nothing until the server's data says what it is.
        if matches!(side, LevelSide::Client(_)) {
            return Some(Compound::default());
        }
        let mut nbt = Compound::default();
        write(&mut nbt, &Guide::default());
        Some(nbt)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, &read(&event.entity.nbt));
        Some(sent)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let (stands, active) = read_state(&host.block_states(), event.state);
        if event.entity.nbt.is_empty() {
            return;
        }
        let guide = read(&event.entity.nbt);
        shape_draw::saw(event.pos, guide, stands, self.builder, active);
        if self.builder {
            builder_orbit::draw(event);
        }
    }

    fn block_entity_view_distance(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = settings().guide.render_distance_sq.max(0.0).sqrt() as _;
    }

    /// The shape reaches this far at most, whichever way the block stands.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        let low = -settings().guide.max_half_axis as f32;
        let high = 1.0 - low;
        *event.bounds = [low, low, low, high, high, high];
    }
}
