//! The magic mirror in the game: hanging it up, linking a pair, and the drop that keeps its link.
//!
//! For what sends things through: `valid_link(&mut Worlds(host), &here)` is the partner of the mirror at `here`,
//! and `Mirrors::get` on [`Worlds`] reads a mirror in any dimension. `set` saves one of the host's own dimension
//! only: the engine refuses the others, whose mirrors change by errands. Not from the mirror's own block entity
//! tick, where its entity is out of the world.

use super::magic_mirror_errands::{self as errands, Kind, Trusting};
use super::removed::{self, Removed, Saved};
use crate::glue::tooltip::GREY;
use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, bridge, machine};
use tc::crystal_cluster::{FACING, facing_from_name, facing_name, support};
use tc::magic_mirror::{
    ALREADY_LINKED, BLOCK, Found, LINK_SOUND, LINKED, Mirror, Mirrors, Place, restore, unlink,
    valid_link,
};

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, MirrorBlock);
    r.block_part(block, super::step_sound::MIRROR);
    let item = r.item_key(BLOCK);
    r.item_part(item, MirrorItem);
    let entity = r.block_entity_type("magic_mirror");
    let entity = entity.blocks(&["magic_mirror"]).build();
    if let Err(error) = r.block_entity_part(&entity, MirrorEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// The mirrors of the server's dimensions.
pub struct Worlds<'a>(pub &'a mut dyn ServerHost);

impl Mirrors for Worlds<'_> {
    fn get(&mut self, at: &Place) -> Found {
        let Some(level) = self.0.level(&at.dimension) else {
            return Found::Unreachable;
        };
        if !level.is_loaded(&*self.0, at.pos) && !level.load_chunk(self.0, at.chunk()) {
            return Found::Unreachable;
        }
        let mut game = Game::at(self.0, level);
        if game.native_block(at.pos) != BLOCK {
            return Found::Nothing;
        }
        let mirror = game.native_with_mod_block_entity(at.pos, |entity| {
            machine::load(&entity.nbt).unwrap_or_default()
        });
        mirror.map_or(Found::Nothing, Found::Mirror)
    }

    fn is_loaded(&self, at: &Place) -> bool {
        let level = self.0.level(&at.dimension);
        level.is_some_and(|level| level.is_loaded(&*self.0, at.pos))
    }

    fn set(&mut self, at: &Place, mirror: &Mirror) {
        let own = self.0.dimension();
        write(self.0, own, at, mirror);
    }
}

/// Saves a mirror of the host's `own` dimension. The players see the block's state, which follows the link.
/// Nothing for another dimension: a block entity there cannot be written, and the state would change at the same
/// place in this one.
fn write(host: &mut dyn ServerHost, own: &str, at: &Place, mirror: &Mirror) {
    if at.dimension != own {
        return;
    }
    let Some(level) = host.level(own) else {
        return;
    };
    let mut game = Game::at(host, level);
    game.native_with_mod_block_entity(at.pos, |entity| {
        machine::store(&mut entity.nbt, mirror);
    });
    let linked = if mirror.link.is_some() {
        "true"
    } else {
        "false"
    };
    game.native_set_block_property(at.pos, LINKED, linked);
}

/// The saved copy of [`GONE`], so that a stop before the next tick loses nothing.
static BROKEN: Saved<Option<Place>> = AttachmentType {
    namespace: "thaumrust_3",
    name: "broken_mirrors",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |broken| {
            let bytes = serde_json::to_vec(broken).map_err(|_| AttachmentError::Decode)?;
            Ok([("broken".into(), Tag::ByteArray(bytes))].into())
        },
        decode: |saved| match saved.get(&"broken".into()) {
            Some(Tag::ByteArray(bytes)) => {
                serde_json::from_slice(bytes).map_err(|_| AttachmentError::Decode)
            }
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Every mirror that went, with the link its drop keeps. The hook that hears of it may not change the world, so
/// `tick` drops them.
static GONE: Removed<Option<Place>> = Removed::new();

/// `block_changed_by`.
pub fn changed(level: &dyn LevelHost, event: &BlockChangedByEvent<'_>) {
    GONE.changed(level, event, BLOCK, |nbt| Some(link_of(nbt)));
}

/// `level_load`.
pub fn level_opened(dimension: &str) {
    GONE.level_opened(dimension);
}

/// `server_stopped`.
pub fn stopped() {
    GONE.clear();
    errands::stopped();
}

fn link_of(nbt: &Compound) -> Option<Place> {
    machine::load::<Mirror>(nbt)?.link
}

/// Drops the mirrors broken in this level and unlinks their partners. Call it once per tick of the level.
pub fn tick(host: &mut dyn ServerHost) {
    for (pos, link) in GONE.ready(host, &BROKEN) {
        if let Some(link) = &link {
            unlink(&mut Worlds(host), link);
            if errands::is_away(host, link) {
                let from = Place::new(host.dimension(), pos);
                errands::post(link, Kind::Unlink, from, None);
            }
        }
        let Some(level) = host.level(host.dimension()) else {
            continue;
        };
        let Some(drop) = item(host, link.as_ref()) else {
            continue;
        };
        if let Err(error) = level.pop_resource(host, pos, drop) {
            log::error!("the mirror broken at {pos:?} is lost: {error:?}");
        }
    }
}

/// One mirror, linked to `link`.
fn item(host: &dyn Host, link: Option<&Place>) -> Option<ItemStack> {
    let mut stack = ItemStack::new(host.item_key(&Identifier::parse(BLOCK).ok()?)?, 1)?;
    if let Some(link) = link {
        bridge::set_custom_data(&mut stack, &link.to_item(), None);
    }
    Some(stack)
}

/// `right_click_block`: a mirror takes every click but a sneaking player's with another thing in hand. The
/// client must know, or it would show the block in hand as placed; the server answers in the parts below.
pub fn clicked(host: &HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> bool {
    let HostSide::Client(host) = host else {
        return false;
    };
    let host: &dyn Host = &**host;
    let click = event.click;
    let block = host
        .level(click.dimension.key().id())
        .and_then(|level| level.block(host, click.pos));
    if !block.is_some_and(|block| block.id(host) == BLOCK) {
        return false;
    }
    let sneaking = host
        .player(click.player)
        .and_then(|player| player.is_secondary_use_active(host));
    let mirror = click
        .stack
        .is_some_and(|held| held.item().id(host) == BLOCK);
    // Also with this hand empty: the other one may hold something.
    if sneaking == Some(true) && !mirror {
        return false;
    }
    *event.cancellation_result = InteractionResult::Success;
    true
}

/// A mirror used on a placed one: one of the stack becomes linked to it. None if that is no mirror.
fn link_item(host: &mut dyn ServerHost, stack: &ItemStack, click: &BlockClick<'_>) -> Option<()> {
    let place = Place::new(click.dimension.key().id(), click.pos);
    if !matches!(Worlds(host).get(&place), Found::Mirror(_)) {
        return None;
    }
    let player = host.player(click.player)?;
    if valid_link(&mut Trusting::new(host), &place).is_some() {
        let mut style = TextStyle::default();
        style.color = Some("dark_purple".into());
        style.italic = Some(true);
        if let Err(error) = player.tell(host, Text::literal(ALREADY_LINKED).with_style(style)) {
            log::error!("{ALREADY_LINKED}: {error:?}");
        }
        return Some(());
    }
    // A copy, so that a name given to it stays.
    let mut linked = stack.clone();
    linked.set_count(1).ok()?;
    bridge::set_custom_data(&mut linked, &place.to_item(), None);
    let level = host.level(&place.dimension)?;
    let (sound, volume, pitch) = LINK_SOUND;
    let at = place.pos.map(f64::from);
    level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
    if let Err(error) = player.give_stack(host, linked) {
        log::error!("a linked mirror was not given: {error:?}");
        return Some(());
    }
    if player.is_creative(host) != Some(true) {
        use_one(host, player, click.hand);
    }
    Some(())
}

fn use_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let left = living.equipment(host, slot).and_then(|held| held.shrink(1));
    if let Err(error) = living.set_equipment(host, slot, left) {
        log::error!("a mirror was not used up: {error:?}");
    }
}

struct MirrorItem;

#[mod_api::horizon_part]
impl ItemPart for MirrorItem {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        link_item(host, event.stack, event.click).map(|()| InteractionResult::SuccessServer)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(link) = Place::from_item(&bridge::custom_data(event.stack)) {
            let line = Text::literal(link.tooltip());
            event.lines.push((line, GREY));
        }
    }
}

fn side(direction: Direction) -> Side {
    match direction {
        Direction::Down => Side::Down,
        Direction::Up => Side::Up,
        Direction::North => Side::North,
        Direction::South => Side::South,
        Direction::West => Side::West,
        Direction::East => Side::East,
    }
}

fn block_face(side: Side) -> BlockFace {
    match side {
        Side::Down => BlockFace::Down,
        Side::Up => BlockFace::Up,
        Side::North => BlockFace::North,
        Side::South => BlockFace::South,
        Side::West => BlockFace::West,
        Side::East => BlockFace::East,
    }
}

/// Whether a mirror at `pos` that looks to `facing` has a solid side behind it; `None` where that is not loaded.
fn holds(level: &(impl LevelHost + ?Sized), pos: BlockPos, facing: Side) -> Option<bool> {
    let BlockPos { x, y, z } = pos;
    let behind = support([x, y, z], facing);
    level.face_sturdy(behind, block_face(facing), SupportType::Full)
}

fn facing_of(level: &(impl LevelHost + ?Sized), state: BlockState) -> Option<Side> {
    facing_from_name(level.state_property(state, FACING)?)
}

struct MirrorBlock;

#[mod_api::horizon_part]
impl BlockPart for MirrorBlock {
    /// It hangs on the side that was clicked, or is not placed at all.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = side(event.context.face);
        if holds(level, event.context.pos, facing) != Some(true) {
            return Some(None);
        }
        let states = level.block_states();
        Some(event.state.with(&states, FACING, facing_name(facing)).ok())
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        holds(level, event.pos, facing_of(level, event.state)?)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;
        // Asked before it is in the world too: `can_survive` answers for that.
        let placed = level.block_state([x, y, z])?;
        let facing = facing_of(level, event.state)?;
        if placed.block() != event.state.block() || holds(level, event.pos, facing) != Some(false) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let data = event.stack.map(bridge::custom_data).unwrap_or_default();
        if let Some(link) = Place::from_item(&data) {
            let here = Place::new(host.dimension(), event.pos);
            if errands::is_away(host, &link) {
                errands::post(&link, Kind::Link, here, None);
            } else {
                restore(&mut Trusting::new(host), &here, &link);
            }
        }
    }

    /// A click does nothing, and what is in hand is not placed against it.
    fn use_item_on(
        &self,
        _: &mut dyn ServerHost,
        _: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(InteractionResult::Success)
    }
}

struct MirrorEntity;

#[mod_api::horizon_part]
impl BlockPart for MirrorEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for MirrorEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// However it goes, it drops itself: its loot table is empty.
    fn pre_remove_side_effects(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let BlockPos { x, y, z } = event.pos;
        removed::save(level, &BROKEN, [x, y, z], link_of(&event.entity.nbt));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::{ModPhase, PhaseOwner};
    use mod_api::testing::{FakeHost, FakeLevel};

    #[test]
    fn a_mirror_in_another_dimension_is_never_written() {
        let nether = Place::new("minecraft:the_nether", [7, 8, -9]);
        let _world = PhaseOwner::scope(ModPhase::World);
        let mut host = FakeHost::new();
        host.level = FakeLevel::new("minecraft:the_nether");
        host.level.set_block(nether.pos, BLOCK);
        let before = Mirror::default();
        machine::store(&mut host.level.block_entity(nether.pos).data, &before);
        let after = Mirror {
            link: Some(Place::new("minecraft:overworld", [7, 8, -9])),
            item_count: 3,
        };
        write(&mut host, "minecraft:overworld", &nether, &after);
        let entity = host.level.block_entity_at(nether.pos).unwrap();
        assert_eq!(machine::load::<Mirror>(&entity.data), Some(before));
    }

    #[test]
    fn broken_mirrors_drop_once_also_after_a_reload() {
        let nether = Place::new("minecraft:the_nether", [7, 8, -9]);
        removed::tests::saved_until_its_part_ticks(&BROKEN, None, Some(nether));
    }
}
