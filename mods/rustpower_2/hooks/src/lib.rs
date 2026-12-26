//! rustpower_2 on the newest Horizon mod API: each machine's block entity ticks the domain
//! logic through the glue in `glue/`.

mod containers;
mod glue;
mod screens;

use rekkit_hooks::game;
pub use rekkit_hooks::{Entity, Game, Stack};
use std::sync::Arc;

use mod_api::{
    BlockEntityEvent, BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityTickEvent, BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockPart,
    BlockSignalEvent, BlockState, CanSurviveEvent, ClientHost, ClientTickPreEvent, Compound,
    ExpDropEvent, Flow, Hand, Host, HostSide, InteractionResult, IsBonemealSuccessEvent,
    IsSignalSourceEvent, IsValidBonemealTargetEvent, ItemInteractMobEvent, ItemPart,
    ItemPickedUpEvent, ItemTooltipEvent, LevelHost, LevelRandomHost, LevelSide, LevelWriteHost,
    LivingDeathEvent, MenuButtonEvent, MenuClosedEvent, MenuContainer, MenuPart, MenuReplace,
    MenuScreenDrawEvent, MenuScreenEvent, MenuSlotPlace, MenuSlotRulesEvent,
    ModContainerViewersEvent, OnDestroyedByPlayerEvent, PerformBonemealEvent,
    PreRemoveSideEffectsEvent, RandomTickEvent, Registrar, RegistrationContext, Screen,
    ScreenCharTypedPreEvent, ScreenClickEvent, ScreenDrawV2Event, ScreenEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenTooltipEvent, ServerHost,
    SetPlacedByEvent, Tag, Text, TickBlockEvent, TriState, UpdateShapeEvent, UseItemEvent,
    UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
};
use rp2::flora::Near;
use rp2::machine::project_table::Plan;

/// The blocks whose block entity ticks.
const TICKING: &[&str] = &[
    "lamp_lit",
    "lamp_inverted",
    "lamp_inverted_lit",
    "lumar_fixture",
    "lumar_fixture_lit",
    "lumar_fixture_inverted",
    "lumar_fixture_inverted_lit",
    "cage_lamp",
    "cage_lamp_lit",
    "cage_lamp_inverted",
    "cage_lamp_inverted_lit",
    "buffer",
    "buffer_chest",
    "project_table",
    "alloy_furnace",
    "rubber_sapling",
    "flax_crop",
    "wire",
    "wire_red_alloy",
    "wire_insulated",
    "wire_bundled",
    "pneumatic_tube",
    "restrictor_tube",
    "magtube",
    "frame_tube",
    "redstone_tube",
    "frame_redstone_tube",
    "wire_jacketed",
    "not_gate",
    "and_gate",
    "logic_gate",
    "or_gate",
    "nand_gate",
    "nor_gate",
    "xor_gate",
    "xnor_gate",
    "buffer_gate",
    "multiplexer",
    "repeater",
    "timer",
    "counter",
    "sequencer",
    "pulse_former",
    "toggle_latch",
    "rs_latch",
    "transparent_latch",
    "state_cell",
    "synchronizer",
    "light_sensor",
    "randomizer",
    "null_cell",
    "invert_cell",
    "non_invert_cell",
    "bus_transceiver",
    "blulectric_furnace",
    "blulectric_alloy_furnace",
    "charging_bench",
    "deployer",
    "block_breaker",
    "transposer",
    "filter",
    "item_detector",
    "sorting_machine",
    "battery_box",
    "frame_motor",
    "retriever",
    "wind_turbine",
    "regulator",
    "thermopile",
    "igniter",
    "assembler",
    "ejector",
    "relay",
    "sortron",
    "manager",
    "solar_panel",
    "pump",
    "accelerator",
    "transformer",
    "wire_blutricity",
    "wire_blutricity_insulated",
    "wire_jacketed_blutricity",
    "blulectric_engine",
    "cpu",
    "display",
    "monitor",
    "disk_drive",
    "io_expander",
    "pipe",
    "grate",
];

/// Blocks that put out a redstone signal.
const SOURCES: &[&str] = &[
    "redstone_tube",
    "frame_redstone_tube",
    "wire",
    "wire_red_alloy",
    "wire_insulated",
    "wire_bundled",
    "wire_jacketed",
    "timer",
    "sequencer",
    "state_cell",
    "rs_latch",
    "nor_gate",
    "or_gate",
    "nand_gate",
    "and_gate",
    "logic_gate",
    "xnor_gate",
    "xor_gate",
    "pulse_former",
    "toggle_latch",
    "not_gate",
    "buffer_gate",
    "multiplexer",
    "repeater",
    "synchronizer",
    "randomizer",
    "transparent_latch",
    "light_sensor",
    "null_cell",
    "invert_cell",
    "non_invert_cell",
    "counter",
    "item_detector",
    "manager",
    "regulator",
];

/// Holds the screens' shared input state.
#[derive(Clone, Default)]
struct Machine(Arc<screens::Input>);

/// Blocks whose front turns to the player who places them.
const FACING: &[&str] = &[
    "accelerator",
    "backplane",
    "basalt",
    "basalt_brick",
    "basalt_chiseled",
    "basalt_cobblestone",
    "basalt_paver",
    "block_breaker",
    "block_green_sapphire",
    "block_marble",
    "block_ruby",
    "block_sapphire",
    "block_silver",
    "block_tin",
    "charging_bench",
    "cpu",
    "disk_drive",
    "display",
    "flax_crop",
    "frame",
    "grate",
    "igniter",
    "indigo_flower",
    "io_expander",
    "keyboard",
    "light_sensor",
    "marble",
    "marble_brick",
    "microblock",
    "monitor",
    "ore_green_sapphire",
    "ore_nikolite",
    "ore_ruby",
    "ore_sapphire",
    "ore_silver",
    "ore_tin",
    "ore_tungsten",
    "project_table",
    "pump",
    "ram_module",
    "rubber_leaves",
    "rubber_log",
    "rubber_sapling",
    "solar_panel",
    "thermopile",
    "transformer",
    "wind_turbine",
];

/// The tools that act on a clicked block.
const TOOLS: &[&str] = &["screwdriver", "sonic_screwdriver", "voltmeter"];

/// Seeds of the mod: they become crops.
const SEEDS: &str = "rustpower_2:flax_seeds";

/// The tubes: what they join, and their paint.
struct Tube;

const TUBES: &[&str] = &[
    "pneumatic_tube",
    "frame_tube",
    "redstone_tube",
    "frame_redstone_tube",
    "restrictor_tube",
    "magtube",
    "pipe",
];

#[mod_api::horizon_part]
impl BlockPart for Tube {
    fn update_shape(
        &self,
        level: &mut dyn mod_api::LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let own = |key: &str| level.state_property(event.state, key).map(String::from);
        let theirs = |key: &str| level.state_property(event.neighbour, key).map(String::from);
        let states = level.block_states();
        let block = mod_api::BlockMetadata::name(&states, event.state.block()).ok()?;
        let other = mod_api::BlockMetadata::name(&states, event.neighbour.block()).ok()?;
        let (side, joined) = if glue::tubes::weight(block).is_some() {
            glue::tubes::shape(block, own, event.direction, other, theirs)?
        } else if block == "rustpower_2:pipe" {
            glue::pipes::shape(event.direction, other, own, theirs)?
        } else {
            let to = glue::tubes::toward(event.direction)?;
            glue::wires::shape(block, own, to, other, theirs)?
        };
        event.state.with(&states, side, joined).ok()
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(mut game) = Game::new(host) {
            glue::tubes::join(&mut game, event.pos);
            glue::pipes::join(&mut game, event.pos);
        }
    }
}

/// Wires that do not join every other wire.
const COLOURED: &[&str] = &[
    "wire_red_alloy",
    "wire_jacketed",
    "wire_insulated",
    "wire_bundled",
    "cable_jacketed",
];

struct Placed;

#[mod_api::horizon_part]
impl BlockPart for Placed {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(player) = event.placer.and_then(|e| e.uuid(&mut *host)) else {
            return;
        };
        if let Some(game) = Game::new(host) {
            glue::tools::orient(&mut game.with_player(player, event.stack), event.pos);
        }
    }
}

/// What a sickle sweeps: crops and leaves.
const SWEPT: &[&str] = &[
    "minecraft:wheat",
    "minecraft:carrots",
    "minecraft:potatoes",
    "minecraft:beetroots",
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:dead_bush",
    "minecraft:oak_leaves",
    "minecraft:spruce_leaves",
    "minecraft:birch_leaves",
    "minecraft:jungle_leaves",
    "minecraft:acacia_leaves",
    "minecraft:dark_oak_leaves",
    "minecraft:mangrove_leaves",
    "minecraft:cherry_leaves",
    "minecraft:pale_oak_leaves",
    "minecraft:azalea_leaves",
    "minecraft:flowering_azalea_leaves",
    "rustpower_2:flax_crop",
    "rustpower_2:indigo_flower",
    "rustpower_2:rubber_leaves",
];

/// A block with a screen: a click opens it, whatever its template does.
struct Clicked;

#[mod_api::horizon_part]
impl BlockPart for Clicked {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let player = host.player(event.click.player)?;
        let game = Game::new(host)?;
        let mut game = game.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        let tool = id.strip_prefix("rustpower_2:");
        if tool.is_some_and(|t| TOOLS.contains(&t)) {
            // On to the tool's own use.
            return Some(InteractionResult::Pass);
        }
        if glue::tools::click(&mut game, event.click.pos) {
            return Some(InteractionResult::Success);
        }
        glue::computer::click(&mut game, event.click.pos, player, Some(held))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?;
        if glue::tools::click(&mut game, event.click.pos) {
            return Some(InteractionResult::Success);
        }
        glue::computer::click(&mut game, event.click.pos, player, None)
    }
}

/// A project table about to break takes back the result it offers.
struct Table;

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        glue::table::viewers(&mut Game::new(host)?, event.pos, 0);
        None
    }
}

struct Swept;

#[mod_api::horizon_part]
impl BlockPart for Swept {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        if let Some(game) = Game::new(host) {
            let mut game = game.with_player(event.player, event.tool);
            glue::tools::harvest(&mut game, event.pos);
        }
        // The broken block itself goes as usual.
        None
    }
}

/// An ore gives its experience; the engine leaves it out for silk touch.
struct Gem(rp2::ores::Ore);

#[mod_api::horizon_part]
impl BlockPart for Gem {
    fn exp_drop(&self, _: &dyn mod_api::LevelHost, event: &mut ExpDropEvent<'_>) -> Option<i32> {
        static BROKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let nth = BROKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let place = [event.pos.x, event.pos.y, event.pos.z];
        let seed = place.iter().fold(nth, |h, &v| {
            h.wrapping_mul(0x9E37_79B9).wrapping_add(v as u64)
        });
        let mut random = rp2::XorShift64::new(seed);
        let mut roll = |n: u32| ((random.next_u64() >> 32) as u32) % n;
        Some(self.0.experience(&mut roll) as i32)
    }
}

/// Template blocks the machine drives itself: vanilla's repeater must not act on the gates,
/// nor its dispenser spit out a machine's contents.
const HELD_BACK: &[&str] = &[
    "not_gate",
    "and_gate",
    "logic_gate",
    "or_gate",
    "nand_gate",
    "nor_gate",
    "xor_gate",
    "xnor_gate",
    "buffer_gate",
    "multiplexer",
    "repeater",
    "timer",
    "counter",
    "sequencer",
    "pulse_former",
    "toggle_latch",
    "rs_latch",
    "transparent_latch",
    "state_cell",
    "synchronizer",
    "light_sensor",
    "randomizer",
    "null_cell",
    "invert_cell",
    "non_invert_cell",
    "bus_transceiver",
    "block_breaker",
    "deployer",
    "ejector",
    "filter",
    "frame_motor",
    "igniter",
    "item_detector",
    "relay",
    "retriever",
    "sortron",
    "transposer",
    "assembler",
    "manager",
    "regulator",
    "sorting_machine",
];

struct HeldBack;

#[mod_api::horizon_part]
impl BlockPart for HeldBack {
    fn tick_block(&self, _: &mut dyn LevelWriteHost, _: &mut TickBlockEvent) -> Flow {
        Flow::Cancel
    }
}

/// The rubber sapling and flax grow from their block entities, not as vanilla's oak and wheat.
struct Sapling;

fn plant_state(level: &dyn mod_api::LevelHost, state: BlockState) -> Near {
    let states = level.block_states();
    let block = mod_api::BlockMetadata::name(&states, state.block()).unwrap_or_default();
    Near::new(block, |key| {
        level.state_property(state, key).map(String::from)
    })
}

/// The block `up` blocks above `pos`, as a plant looks at it.
fn plant_at(level: &dyn mod_api::LevelHost, pos: mod_api::BlockPos, up: i32) -> Near {
    match level.block_state([pos.x, pos.y + up, pos.z]) {
        Some(state) => plant_state(level, state),
        None => Near::new("", |_| None),
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(&self, _: &mut dyn LevelWriteHost, _: &mut RandomTickEvent) -> Flow {
        Flow::Cancel
    }

    fn can_survive(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut CanSurviveEvent,
    ) -> Option<bool> {
        let stage = plant_state(level, event.state).stage?;
        let (below, above) = (
            plant_at(level, event.pos, -1),
            plant_at(level, event.pos, 1),
        );
        Some(rp2::flora::flax_stands(stage, &below, &above))
    }

    fn is_valid_bonemeal_target(
        &self,
        level: mod_api::LevelSide,
        event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let level: &dyn LevelHost = match &level {
            LevelSide::Server(level) => &**level,
            LevelSide::Client(level) => &**level,
        };
        let plant = plant_state(level, event.state);
        let (below, above) = (
            plant_at(level, event.pos, -1),
            plant_at(level, event.pos, 1),
        );
        rp2::flora::takes_bonemeal(&plant, &below, &above)
    }

    fn is_bonemeal_success(
        &self,
        _: &mut dyn mod_api::LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        event.success = true;
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        // Ripe at once; its block entity puts out the top.
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        level.set_block_property(pos, "age", "7", 3);
    }
}

struct Tool;

#[mod_api::horizon_part]
impl ItemPart for Tool {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(host)?;
        let mut game = game.with_player(event.player, Some(event.stack));
        let stack = game.stack(event.stack);
        if stack.item.ends_with("screwdriver")
            && let Some(player) = game.host.player(event.player)
            && player.is_secondary_use_active(&*game.host) == Some(true)
            && glue::computer::address(&mut game, event.pos, player)
        {
            return Some(InteractionResult::Success);
        }
        let mut claimed = glue::tools::sow(&mut game, &stack, event.pos, event.face)
            || glue::tools::plant(&mut game, &stack, event.pos, event.face);
        glue::tools::use_on(&mut game, &stack, event.pos, &mut claimed);
        claimed.then_some(InteractionResult::Success)
    }
}

/// A can of paint fills a dry brush in the hotbar, a battery tops up
/// a sonic screwdriver.
struct Can;

#[mod_api::horizon_part]
impl ItemPart for Can {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(host)?;
        let mut game = game.with_player(event.player, Some(event.stack));
        let stack = game.stack(event.stack);
        let done = glue::tools::dip(&mut game, &stack) || glue::tools::recharge(&mut game, &stack);
        done.then_some(InteractionResult::Success)
    }
}

/// Indigo dye on a sheep (`ItemDyeIndigo.useItemOnEntity`): an unsheared sheep that is not
/// blue yet turns blue (colour 11), and one dye is used up. Vanilla only takes its own dyes.
struct Indigo;

#[mod_api::horizon_part]
impl ItemPart for Indigo {
    fn item_interact_mob(
        &self,
        host: HostSide,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.kind != "minecraft:sheep" || event.hand != Hand::Main {
            return None;
        }
        let player = host.acting_player()?.uuid();
        let sheep = host.entity(event.entity as u32)?;
        let nbt = sheep.nbt(host)?;
        if nbt.get(&"Sheared".into()) == Some(&Tag::Byte(1))
            || nbt.get(&"Color".into()) == Some(&Tag::Byte(11))
        {
            return None;
        }
        let mut blue = Compound::default();
        blue.insert("Color".into(), Tag::Byte(11));
        if !sheep.merge_nbt(host, blue) {
            return None;
        }
        let mut game = Game::new(host)?.with_player(player, Some(event.stack));
        game.consume_held();
        Some(InteractionResult::Success)
    }
}

/// A cover, panel or half block: one more goes into a space that already holds some.
struct Cover;

#[mod_api::horizon_part]
impl ItemPart for Cover {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(host)?;
        let mut game = game.with_player(event.player, Some(event.stack));
        let stack = game.stack(event.stack);
        let point = event.hit.point;
        match glue::covers::place(&mut game, &stack, event.pos, event.face, point)? {
            glue::covers::Placed::Vanilla => None,
            glue::covers::Placed::Done => Some(InteractionResult::Success),
            glue::covers::Placed::Refused => Some(InteractionResult::Fail),
        }
    }
}

/// The block that holds several covers.
struct Shared;

#[mod_api::horizon_part]
impl BlockPart for Shared {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let mut game = Game::new(host)?.with_player(event.player, event.tool);
        glue::covers::take(&mut game, event.pos).then_some(false)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Shared {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(glue::covers::sent(event.entity))
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(glue::covers::drops(&event.entity.nbt));
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        glue::covers::draw(host, &event.entity.nbt, event.draw);
    }
}

/// The canvas bag: a right-click opens the 27 slots it carries, and no bag goes into a bag.
struct Bag {
    id: &'static str,
    title: &'static str,
    slots: usize,
    /// Opened by a sneaking player only: the seed bag plants otherwise.
    sneaking: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Bag {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let game = Game::new(host)?;
        let mut game = game.with_player(event.player, Some(event.stack));
        if game.is_sneaking() != self.sneaking {
            return None;
        }
        if event.hand == Hand::Main {
            let stack = game.stack(event.stack);
            glue::tools::settle(&mut game, &stack);
        }
        let mut menus = host.menu_keys().into_iter();
        let menu = menus.find(|&key| key.id(host) == self.id)?;
        let title = Text::literal(self.title);
        let first = MenuReplace::CloseFirst;
        let window = player.open_mod_menu(host, menu, title, Vec::new(), None, first);
        let window = window.ok().flatten()?;
        let hand = event.hand;
        let places = (0..self.slots).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
        if let Err(error) = player.back_mod_menu_slots(host, window, places.collect()) {
            log::error!("rustpower_2: {} did not open: {error:?}", self.id);
            host.close_menu(event.player);
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl MenuPart for Bag {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let item = event.stack.item();
        event.may_place &= if self.id == screens::CANVAS_BAG {
            item.id(host) != self.id
        } else {
            // One kind of seed to a bag.
            let mut held = (0..self.slots).filter_map(|at| event.context.slot(event.container, at));
            rp2::items::seed_bag::crop(&item.id(host)).is_some() && held.all(|s| s.item() == item)
        };
    }

    fn menu_screen(&self, _: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        screens::screen(event.menu)
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        screens::draw(event.draw, event.menu, event.data, event.origin, 0);
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let id = entity.id().to_string();
    match id.as_str() {
        "rustpower_2:alloy_furnace" => glue::power::alloy_furnace(game, pos, entity),
        "rustpower_2:wire_blutricity"
        | "rustpower_2:wire_blutricity_insulated"
        | "rustpower_2:wire_jacketed_blutricity"
        | "rustpower_2:solar_panel"
        | "rustpower_2:thermopile"
        | "rustpower_2:wind_turbine"
        | "rustpower_2:battery_box"
        | "rustpower_2:blulectric_furnace"
        | "rustpower_2:blulectric_alloy_furnace"
        | "rustpower_2:pump"
        | "rustpower_2:blulectric_engine"
        | "rustpower_2:charging_bench"
        | "rustpower_2:transformer" => glue::power::tick(game, pos, entity),
        "rustpower_2:not_gate"
        | "rustpower_2:and_gate"
        | "rustpower_2:logic_gate"
        | "rustpower_2:or_gate"
        | "rustpower_2:nand_gate"
        | "rustpower_2:nor_gate"
        | "rustpower_2:xor_gate"
        | "rustpower_2:xnor_gate"
        | "rustpower_2:buffer_gate"
        | "rustpower_2:multiplexer"
        | "rustpower_2:repeater"
        | "rustpower_2:timer"
        | "rustpower_2:counter"
        | "rustpower_2:sequencer"
        | "rustpower_2:pulse_former"
        | "rustpower_2:toggle_latch"
        | "rustpower_2:rs_latch"
        | "rustpower_2:transparent_latch"
        | "rustpower_2:state_cell"
        | "rustpower_2:synchronizer"
        | "rustpower_2:light_sensor"
        | "rustpower_2:randomizer"
        | "rustpower_2:null_cell"
        | "rustpower_2:invert_cell"
        | "rustpower_2:non_invert_cell"
        | "rustpower_2:bus_transceiver" => glue::gates::tick(game, pos, entity),
        "rustpower_2:block_breaker" => glue::world::breaker(game, pos, entity),
        "rustpower_2:igniter" => glue::world::igniter(game, pos, entity),
        "rustpower_2:deployer" => glue::world::deployer(game, pos, entity),
        "rustpower_2:ejector" => glue::movers::ejector(game, pos, entity),
        "rustpower_2:relay" => glue::movers::relay(game, pos, entity),
        "rustpower_2:filter" => glue::movers::filter(game, pos, entity),
        "rustpower_2:transposer" => glue::movers::transposer(game, pos, entity),
        "rustpower_2:item_detector" => glue::movers::detector(game, pos, entity),
        "rustpower_2:sorting_machine" => glue::logistics::sorting_machine(game, pos, entity),
        "rustpower_2:retriever" => glue::logistics::retriever(game, pos, entity),
        "rustpower_2:regulator" => glue::logistics::regulator(game, pos, entity),
        "rustpower_2:frame_motor" => glue::frames::motor(game, pos, entity),
        "rustpower_2:manager" => glue::machines::manager(game, pos, entity),
        "rustpower_2:assembler" => glue::machines::assembler(game, pos, entity),
        "rustpower_2:accelerator" => glue::machines::accelerator(game, pos, entity),
        "rustpower_2:sortron" => glue::machines::sortron(game, pos, entity),
        "rustpower_2:wire"
        | "rustpower_2:wire_red_alloy"
        | "rustpower_2:wire_insulated"
        | "rustpower_2:wire_bundled"
        | "rustpower_2:wire_jacketed" => glue::wires::tick(game, pos),
        "rustpower_2:redstone_tube" | "rustpower_2:frame_redstone_tube" => {
            glue::wires::tick(game, pos);
            glue::tubes::tick(game, pos, entity, None);
        }
        "rustpower_2:pneumatic_tube"
        | "rustpower_2:restrictor_tube"
        | "rustpower_2:magtube"
        | "rustpower_2:frame_tube" => glue::tubes::tick(game, pos, entity, None),
        "rustpower_2:lamp_lit"
        | "rustpower_2:lamp_inverted"
        | "rustpower_2:lamp_inverted_lit"
        | "rustpower_2:lumar_fixture"
        | "rustpower_2:lumar_fixture_lit"
        | "rustpower_2:lumar_fixture_inverted"
        | "rustpower_2:lumar_fixture_inverted_lit"
        | "rustpower_2:cage_lamp"
        | "rustpower_2:cage_lamp_lit"
        | "rustpower_2:cage_lamp_inverted"
        | "rustpower_2:cage_lamp_inverted_lit" => glue::world::lamp(game, pos),
        "rustpower_2:project_table" => glue::table::tick(game, pos, entity),
        "rustpower_2:cpu" => glue::computer::cpu(game, pos, entity),
        "rustpower_2:display"
        | "rustpower_2:monitor"
        | "rustpower_2:disk_drive"
        | "rustpower_2:io_expander" => glue::computer::device(game, pos, entity),
        "rustpower_2:flax_crop" => glue::flora::flax(game, pos, entity),
        "rustpower_2:grate" => glue::liquids::grate(game, pos, entity),
        "rustpower_2:pipe" => glue::pipes::pipe(game, pos, entity),
        "rustpower_2:rubber_sapling" => glue::flora::sapling(game, pos, entity),
        _ => {}
    }
}

#[mod_api::horizon_part]
impl BlockPart for Machine {}

/// The `facing` of a block's state on the client.
fn facing(host: &dyn ClientHost, state: BlockState) -> Option<String> {
    let state = host.block_state_string(state)?;
    let (_, rest) = state.split_once("facing=")?;
    rest.split([',', ']']).next().map(String::from)
}

#[mod_api::horizon_part]
impl BlockEntityPart for Machine {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        nbt.insert("facing".into(), Tag::String("2".into()));
        for (key, value) in [
            ("charge", 0),
            ("voltage", 0),
            ("interval", 40),
            ("count", 0),
            ("max_count", 10),
        ] {
            nbt.insert(key.into(), Tag::Int(value));
        }
        Some(nbt)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        glue::drawing::sent(event.entity)
    }

    fn block_entity_render_bounding_box(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        let front = facing(host, event.state);
        let front = front.as_deref().unwrap_or("up");
        if let Some(reach) = glue::pipes::reach(event.entity, front) {
            *event.bounds = reach;
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if glue::drawing::on_gate(event.entity)
            || [glue::pipes::PUMP, glue::pipes::TURBINE, glue::pipes::ENGINE]
                .contains(&event.entity.id())
        {
            let back = facing(host, event.state);
            let back = back.as_deref().unwrap_or("south");
            glue::drawing::gate(event.entity, back, event.draw);
            glue::pipes::draw(event.entity, back, event.draw);
        } else {
            glue::pipes::draw(event.entity, "north", event.draw);
        }
        glue::drawing::load(host, event.entity, event.draw);
    }

    fn screen(&self, _: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        screens::screen(event.block)
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        rp2::gui::click(event.block, event.data, event.at, event.right)
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let mut nbt = glue::bridge::nbt(&event.entity.nbt);
        for item in rp2::machines::take_buffered(&mut nbt) {
            let stack = glue::bridge::engine_stack(&item);
            let key = game::known_key(&stack.item);
            event
                .drops
                .extend(key.and_then(|key| game::build(key, &stack)));
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        self.0.drawn(event.pos, event.block, event.data);
        let time = host.clock().map_or(0, |c| c.game_time);
        let mut data = event.data.to_vec();
        let text = glue::computer::text(host, event.pos);
        if !text.is_empty() {
            // The menu's numbers come padded; the characters follow the terminal's own.
            data.resize(rp2::control::panel::DISPLAY_HEAD, 0);
            data.extend(text);
        }
        screens::draw(event.draw, event.block, &data, event.origin, time);
        if event.block == rp2::machine::project_table::BLOCK_ID {
            screens::ghosts(host, event.draw, event.origin);
        }
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        screens::hover(event.block, event.data, event.at, event.lines);
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        use rp2::machine::project_table;
        let id = event.entity.id().to_string();
        if id == project_table::BLOCK_ID && event.context.id == project_table::EVENT_CRAFT_MANY {
            let Some(game) = Game::new(host) else {
                return;
            };
            let mut game = game.with_player(event.context.player, None);
            let mut entity = Entity::new(id, (*event.entity).clone());
            glue::table::craft_many(&mut game, event.context.pos, &mut entity);
            *event.entity = (*entity).clone();
            return;
        }
        screens::button(&mut event.entity, event.context.id);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let id = event.entity.id().to_string();
        let mut entity = Entity::new(id, (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity);
        screens::sync(&mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }
}

/// The redstone side of a block that signals.
struct Source;

#[mod_api::horizon_part]
impl BlockPart for Source {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let states = level.block_states();
        let Ok(block) = mod_api::BlockMetadata::name(&states, event.state.block()) else {
            return;
        };
        // Wires only power what is beside them: strong power would come back through a block.
        if event.direct && rp2::logic::is_wire(block) {
            return;
        }
        let prop = |key: &str| level.state_property(event.state, key).map(String::from);
        if glue::world::signal(block, prop, event.face) {
            event.signal = 15;
        }
    }
}

#[derive(Default)]
pub struct RedPower {
    input: Arc<screens::Input>,
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for RedPower {
    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut mod_api::LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        glue::vorpal::blow(event);
        let athame = game::known_key("rustpower_2:athame");
        if athame.is_some()
            && event.weapon.map(|w| w.item()) == athame
            && event.source.damage_type == "minecraft:player_attack"
        {
            let disjunction = event.weapon.map_or(0, |w| {
                w.enchantments()
                    .iter()
                    .find(|(id, _)| id == rp2::items::enchantments::DISJUNCTION_ID)
                    .map_or(0, |(_, level)| *level)
            });
            let amount = rp2::items::athame::against(event.kind, event.container.new_damage())
                + rp2::items::enchantments::disjunction_bonus_damage(disjunction, event.kind)
                    as f32;
            event.container.set_new_damage(amount);
        }
        Flow::Continue
    }

    fn attack_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::AttackEntityEvent<'_>,
    ) -> Flow {
        glue::vorpal::attacked(host, event);
        Flow::Continue
    }

    fn living_damage_post(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut mod_api::LivingDamagePostEvent<'_>,
    ) {
        glue::vorpal::hit(event);
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        glue::vorpal::died(host, event);
        Flow::Continue
    }

    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        // It is asked at every touch, also while the item cannot be taken yet.
        let ready = event.item.pickup_delay(host) == Some(0);
        let Some(lying) = event.item.stack(host).filter(|_| ready) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(event.player, None);
        let lying = game.stack(&lying);
        if glue::tools::picked_up(&mut game, &lying) {
            event.item.entity().discard(host);
            *event.can_pickup = TriState::False;
        }
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        if let Some(game) = Game::new(host) {
            glue::tools::weigh(&mut game.with_player(event.uuid, None));
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        if id.starts_with("rustpower_2:") {
            screens::item_lines(&id, event.lines);
            if id == rp2::machine::project_table::FULL_PLAN
                && let Some(text) = glue::bridge::custom_data(event.stack).get("plan")
                && let Some(plan) = Plan::decode(text)
            {
                let lines = plan.lines().into_iter().map(Text::literal);
                event.lines.extend(lines.map(|line| (line, 0xAA_AAAA)));
            }
        }
    }

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        if let Some(level) = host.level(event.dimension) {
            glue::table::viewers(&mut Game::at(host, level), event.pos, event.viewers);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let (rect, mouse) = (event.screen.rect, event.screen.mouse);
        let shift = event.modifiers & 1 != 0;
        self.input.mouse(host, rect, mouse, event.button, shift)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        self.input.key(host, event.key, event.modifiers)
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        self.input.typed(host, event.c, event.modifiers)
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        self.input.send(host);
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // The alloy furnace reads its own recipe table (core/foundation.rs); this only lets the JSON load.
        r.register_recipe_type("rustpower_2:alloy_furnace");
        r.register_raw_recipe_serializer("rustpower_2:alloy_furnace", "rustpower_2:alloy_furnace");
        let _ = game::DUST.set(r.particle_key("minecraft:dust"));
        for name in TICKING {
            let id = format!("rustpower_2:{name}");
            let kind = r.block_entity_type(name).blocks(&[name]).build();
            if let Err(error) = r.block_entity_part(&kind, Machine(self.input.clone())) {
                log::error!("{id}: {error:?}");
            }
            if glue::tubes::weight(&id).is_some() && *name != "accelerator" {
                glue::tubes::opens(r, &kind);
            }
            if *name == "pipe" {
                glue::liquids::opens(r, &kind);
            }
            if let Some(container) = containers::container(&id) {
                let block = r.block_key(&id);
                if container.menu.is_some() {
                    r.block_part(block, Clicked);
                }
                r.block_container(&block, container);
            }
        }
        for name in ["repeater", "toggle_latch"] {
            if containers::container(&format!("rustpower_2:{name}"))
                .is_none_or(|c| c.menu.is_none())
            {
                let block = r.block_key(&format!("rustpower_2:{name}"));
                r.block_part(block, Clicked);
            }
        }
        for name in FACING {
            let block = r.block_key(&format!("rustpower_2:{name}"));
            r.block_part(block, Placed);
        }
        let table = r.block_key("rustpower_2:project_table");
        r.block_part(table, Table);
        for name in TUBES {
            let block = r.block_key(&format!("rustpower_2:{name}"));
            r.block_part(block, Tube);
        }
        for name in COLOURED {
            let block = r.block_key(&format!("rustpower_2:{name}"));
            r.block_part(block, Tube);
        }
        for ore in rp2::ores::ALL_ORES {
            if ore.xp_range().1 > 0 {
                let block = r.block_key(ore.block_id());
                r.block_part(block, Gem(ore));
            }
        }
        for name in SWEPT {
            let block = r.block_key(name);
            r.block_part(block, Swept);
        }
        game::remember("rustpower_2:athame", r.item_key("rustpower_2:athame"));
        for name in TOOLS {
            let item = r.item_key(&format!("rustpower_2:{name}"));
            r.item_part(item, Tool);
        }
        let seeds = r.item_key(SEEDS);
        r.item_part(seeds, Tool);
        let bag = r.item_key(rp2::items::seed_bag::SEED_BAG_ID);
        r.item_part(bag, Tool);
        r.item_container(&bag, |_: &dyn Host| Some(9));
        let open = || Bag {
            id: rp2::items::seed_bag::SEED_BAG_ID,
            title: "Seed Bag",
            slots: 9,
            sneaking: true,
        };
        r.item_part(bag, open());
        r.menu_part(rp2::items::seed_bag::SEED_BAG_ID, open());
        let kind = r
            .block_entity_type("microblock")
            .blocks(&["microblock"])
            .build();
        if let Err(error) = r.block_entity_part(&kind, Shared) {
            log::error!("{}: {error:?}", glue::covers::SHARED);
        }
        for id in rp2::core::covers::ids() {
            let cover = r.item_key(&id);
            game::remember(&id, cover);
            r.item_part(cover, Cover);
        }
        let canvas = r.item_key(screens::CANVAS_BAG);
        r.item_container(&canvas, |_: &dyn Host| Some(27));
        let open = || Bag {
            id: screens::CANVAS_BAG,
            title: "Canvas Bag",
            slots: 27,
            sneaking: false,
        };
        r.item_part(canvas, open());
        r.menu_part(screens::CANVAS_BAG, open());
        let item = r.item_key("rustpower_2:indigo_dye");
        r.item_part(item, Indigo);
        let item = r.item_key("rustpower_2:battery_powered");
        r.item_part(item, Can);
        for color in rp2::tubes::joins::PAINTS {
            let brush = r.item_key(&rp2::items::paint::brush_id(color));
            r.item_part(brush, Tool);
            let can = r.item_key(&rp2::items::paint::can_id(color));
            r.item_part(can, Can);
        }
        for name in HELD_BACK {
            let block = r.block_key(&format!("rustpower_2:{name}"));
            r.block_part(block, HeldBack);
        }
        for name in ["rustpower_2:rubber_sapling", rp2::flora::FLAX_CROP_ID] {
            let plant = r.block_key(name);
            r.block_part(plant, Sapling);
        }
        for name in SOURCES {
            let block = r.block_key(&format!("rustpower_2:{name}"));
            r.block_part(block, Source);
        }
    }
}
