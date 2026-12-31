//! The sky block in the world. `sky_draw` draws the active one; a block model draws the other.

use std::sync::atomic::{AtomicU32, Ordering};

use mod_api::*;
use ox::decor::sky::{DELAY, Sky, fog_tint};
use rekkit_hooks::game::Game;

pub const SKY: &str = "openblocks:sky";

const INVERTED: &str = "inverted";
const POWERED: &str = "powered";
/// Follows from the other two: a block state chooses its model by one property.
const ACTIVE: &str = "active";
const CUSTOM_DATA: &str = "minecraft:custom_data";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(SKY);
    r.item_part(item, Words);
    let entity = r.block_entity_type("sky").blocks(&["sky"]).build();
    if let Err(error) = r.block_entity_part(&entity, SkyBlock) {
        log::error!("{SKY}: {error:?}");
    }
}

const TINT: &str = "openblocks:fog";
/// The colour of the fog in this window's last picture (`RenderUtils.FogColorUpdater`).
static FOG: AtomicU32 = AtomicU32::new(0xFF00_0000);

pub fn register_item_tint_sources(event: &mut RegisterItemTintSourcesEvent<'_>) {
    event.sources.push(TINT.into());
}

/// The colour as every other mod left it, as the original's listener is the last one asked.
pub fn render_fog(event: &RenderFogEvent<'_>) {
    let [red, green, blue, _] = event.fog.color;
    FOG.store(fog_tint([red, green, blue]), Ordering::Relaxed);
}

/// Both kinds of the item (`ItemSkyBlock.getColorFromItemStack`).
pub fn item_tint_source(event: &mut ItemTintSourceEvent<'_>) {
    if event.source == TINT {
        event.color = FOG.load(Ordering::Relaxed);
    }
}

/// An active one has no outline.
pub fn block_highlight(host: &dyn ClientHost, event: &mut BlockHighlightEvent) -> Flow {
    let state = host.block_state_string(event.state).unwrap_or_default();
    if shows_sky(&state) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// Whether this is an active sky block, by its state as commands write it.
pub fn shows_sky(state: &str) -> bool {
    state.starts_with(SKY) && state.contains("active=true")
}

struct SkyBlock;

fn read(states: &dyn BlockMetadata, state: BlockState) -> Sky {
    let on = |key| state.property(states, key).ok().flatten() == Some("true");
    Sky {
        inverted: on(INVERTED),
        powered: on(POWERED),
    }
}

fn written(states: &dyn BlockMetadata, state: BlockState, sky: Sky) -> Option<BlockState> {
    let flags = [
        (INVERTED, sky.inverted),
        (POWERED, sky.powered),
        (ACTIVE, sky.active()),
    ];
    flags.into_iter().try_fold(state, |state, (key, on)| {
        let on = if on { "true" } else { "false" };
        state.with(states, key, on).ok()
    })
}

#[mod_api::horizon_part]
impl BlockPart for SkyBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if event.stack.is_some_and(is_inverted) {
            let mut game = Game::at(host, event.level);
            game.native_set_block_property(event.pos, INVERTED, "true");
            game.native_set_block_property(event.pos, ACTIVE, "true");
        }
    }

    /// A command may leave out `active`.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let states = level.block_states();
        let right = written(&states, event.state, read(&states, event.state));
        if let Some(right) = right.filter(|right| *right != event.state) {
            let BlockPos { x, y, z } = event.pos;
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block([x, y, z], right, flags);
        }
        Flow::Continue
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let signal = level.has_neighbor_signal([x, y, z]);
        if read(&level.block_states(), event.state).stirs(signal) {
            level.schedule_block_tick([x, y, z], event.state.block(), DELAY);
        }
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let states = level.block_states();
        let sky = read(&states, event.state).ticked(level.has_neighbor_signal([x, y, z]));
        if let Some(state) = written(&states, event.state, sky) {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block([x, y, z], state, flags);
        }
        Flow::Cancel
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let item = host.item_key(&Identifier::parse(event.block).ok()?)?;
        let mut stack = ItemStack::new(item, 1)?;
        if read(&host.block_states(), event.state).inverted {
            let mut data = Compound::default();
            data.insert(INVERTED.into(), Tag::Int(1));
            let mut patch = Compound::default();
            patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
            if let Err(error) = stack.apply_components(&patch) {
                log::error!("an inverted {SKY} could not be picked: {error:?}");
            }
        }
        Some(stack)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SkyBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}

fn is_inverted(stack: &ItemStack) -> bool {
    let Some(components) = stack.components() else {
        return false;
    };
    match components.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => match data.get(&INVERTED.into()) {
            Some(Tag::Int(bit)) => bit & 1 == 1,
            Some(Tag::Byte(bit)) => bit & 1 == 1,
            _ => false,
        },
        _ => false,
    }
}

struct Words;

#[mod_api::horizon_part]
impl ItemPart for Words {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        const GREY: u32 = 0xFFAA_AAAA;
        if is_inverted(event.stack) {
            let line = Text::translate("openblocks.misc.inverted", vec![]);
            event.lines.push((line, GREY));
        }
    }
}
