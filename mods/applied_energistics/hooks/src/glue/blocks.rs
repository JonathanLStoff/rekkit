//! The blocks: how they are placed and turned, which sides are joined, and the tick that drives them.

use super::devices::{self, takes};
use super::net::{self, SCREENS, node};
use super::power::{self, STORED};
use super::{NAMES, SIDES, id, name_of, set_property, side_at};
use super::{clicks, grind, looks};
use ae::network::{COLORS, Pos, beside, joined};
use mod_api::*;
use rekkit_hooks::{Game, machine};
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

/// Blocks with an item container: their slots, those that take items by a face (below, above, around), and those
/// that give.
type Slots = (&'static str, usize, [&'static [usize]; 3], &'static [usize]);

const DRIVE: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
const STOCK: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7];
const CONTAINERS: [Slots; 11] = [
    ("controller", 2, [&[], &[], &[]], &[]),
    ("drive", 10, [DRIVE, DRIVE, DRIVE], DRIVE),
    ("chest", 2, [&[1], &[1], &[1]], &[]),
    ("pattern_provider", 54, [&[], &[], &[]], &[]),
    ("interface", 17, [STOCK, STOCK, STOCK], STOCK),
    (
        "io_port",
        12,
        [
            &[0, 1, 2, 3, 4, 5],
            &[0, 1, 2, 3, 4, 5],
            &[6, 7, 8, 9, 10, 11],
        ],
        &[6, 7, 8, 9, 10, 11],
    ),
    ("wireless_access_point", 1, [&[], &[], &[]], &[]),
    ("crafting_terminal", 9, [&[], &[], &[]], &[]),
    ("pattern_encoder", 1, [&[], &[], &[]], &[]),
    ("preformatter", 1, [&[], &[], &[]], &[]),
    (
        "quartz_grindstone",
        7,
        [&[0, 1, 2], &[], &[3, 4, 5]],
        &[3, 4, 5],
    ),
];
const OTHERS: [&str; 14] = [
    "import_bus",
    "export_bus",
    "storage_bus",
    "level_emitter",
    "cable",
    "dark_cable",
    "access_terminal",
    "crafting_monitor",
    "storage_monitor",
    "crafting_cpu",
    "heat_vent",
    "containment_wall",
    "crank_top",
    "quartz_ore",
];
/// Whether a block has worked its sides out since it was placed.
const JOINED: &str = "joined";
const HEARTBEAT: i64 = 20;

/// Blocks beside which something changed, to be looked at in their own tick. Two dimensions share a place, which
/// costs one needless look.
static STALE: Mutex<Option<HashSet<Pos>>> = Mutex::new(None);
/// The items a slot can be asked about, by their name in the mod.
static OWN: OnceLock<Vec<(ItemKey, &str)>> = OnceLock::new();
/// The blocks with slots; they share one block entity type, so only the block tells them apart.
static HOLDERS: OnceLock<Vec<(BlockKey, &str)>> = OnceLock::new();

const ASKED: [&str; 8] = [
    "storage_cell_1k",
    "storage_cell_4k",
    "storage_cell_16k",
    "storage_cell_64k",
    "encoded_pattern",
    "blank_pattern",
    "wireless_booster",
    "wireless_access_terminal",
];

fn stale<R>(f: impl FnOnce(&mut HashSet<Pos>) -> R) -> R {
    let mut stale = STALE.lock().unwrap_or_else(PoisonError::into_inner);
    f(stale.get_or_insert_default())
}

pub fn register(r: &mut dyn Registrar) {
    let own = ASKED.map(|name| (r.item_key(&id(name)), name));
    let _ = OWN.set(own.into());
    let cables = COLORS.map(|color| format!("{color}_cable"));
    let mut names: Vec<&str> = CONTAINERS.iter().map(|c| c.0).collect();
    names.extend(OTHERS.iter().filter(|name| **name != "quartz_ore"));
    names.extend(cables.iter().map(String::as_str));
    let kind = r.block_entity_type("device").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&kind, Block) {
        log::error!("applied_energistics:device: {error:?}");
    }
    power::register(r, &kind);
    let holders = CONTAINERS.map(|c| (r.block_key(&id(c.0)), c.0));
    let _ = HOLDERS.set(holders.to_vec());
    for (name, slots, [below, above, around], outputs) in CONTAINERS {
        let block = r.block_key(&id(name));
        let around = || around.to_vec();
        let container = ModContainer {
            slots,
            menu: None,
            inputs: (0..slots).collect(),
            outputs: outputs.to_vec(),
            faces: [
                below.to_vec(),
                above.to_vec(),
                around(),
                around(),
                around(),
                around(),
            ],
        };
        r.block_container(&block, container);
    }
}

/// Whether the sides of this block are drawn joined or not.
fn has_arms(name: &str) -> bool {
    name.ends_with("cable")
        || matches!(
            name,
            "import_bus" | "export_bus" | "storage_bus" | "level_emitter"
        )
}

/// Works out which sides of the block at `pos` are joined.
fn look(game: &mut Game, pos: Pos, name: &str) {
    if name == "dark_cable" {
        let lit = game.native_neighbor_signal(pos) > 0;
        if set_property(game, pos, "lit", &lit.to_string()) {
            net::changed(game.level.dimension_id(), pos);
        }
    }
    if has_arms(name) {
        let Some(own) = node(game, pos, true) else {
            return;
        };
        for (side, property) in NAMES.iter().enumerate() {
            let next = node(game, beside(pos, side), true);
            let joined = next.is_some_and(|next| joined(&own, &next, side));
            set_property(game, pos, property, &joined.to_string());
        }
    }
}

/// Turns the block at `pos` to its next side, as the quartz wrench does.
pub fn turn(game: &mut Game, pos: Pos) -> bool {
    let Some(side) = side_at(game, pos) else {
        return false;
    };
    let id = game.native_block(pos);
    let next = match name_of(&id) {
        Some("import_bus" | "export_bus" | "storage_bus" | "level_emitter") => (side + 1) % 6,
        // North, east, south, west.
        Some("drive" | "chest" | "controller" | "quartz_grindstone") => match side {
            2 => 5,
            5 => 3,
            3 => 4,
            _ => 2,
        },
        _ => return false,
    };
    game.native_set_block_property(pos, "facing", NAMES[next]);
    touch(game, pos);
    true
}

/// The block at `pos` and those beside it look at each other again.
pub fn touch(game: &Game, pos: Pos) {
    stale(|stale| {
        stale.insert(pos);
        stale.extend((0..SIDES.len()).map(|side| beside(pos, side)));
    });
    net::changed(game.level.dimension_id(), pos);
}

#[derive(Clone, Copy)]
struct Block;

#[mod_api::horizon_part]
impl BlockPart for Block {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let name = BlockMetadata::name(&states, event.state.block()).ok()?;
        let name = name_of(name)?;
        let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
        let toward = ["north", "east", "south", "west"][quarter as usize];
        let facing = if matches!(
            name,
            "import_bus" | "export_bus" | "storage_bus" | "level_emitter"
        ) {
            let side = SIDES.iter().position(|s| *s == event.context.face)?;
            NAMES[side]
        } else if SCREENS.contains(&name) && event.context.pitch > 65.0 {
            "up"
        } else if SCREENS.contains(&name) && event.context.pitch < -65.0 {
            "down"
        } else {
            toward
        };
        // A block that has no such property stays as it is.
        event.state.with(&states, "facing", facing).ok().map(Some)
    }

    /// It takes the colour of the cable it is put on; a sneaking player puts a bus the other way round.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let player = event.placer.and_then(|placer| placer.uuid(host));
        let pos = event.pos;
        let mut game = Game::at(host, event.level);
        if let Some(player) = player {
            game = game.with_player(player, None);
        }
        let id = game.native_block(pos);
        let Some(name) = name_of(&id) else { return };
        let bus = has_arms(name) && !name.ends_with("cable");
        if let Some(side) = side_at(&game, pos).filter(|_| bus && game.is_sneaking()) {
            game.native_set_block_property(pos, "facing", NAMES[side ^ 1]);
        }
        let behind = if bus {
            side_at(&game, pos).map(|side| vec![side ^ 1])
        } else {
            Some((0..6).collect())
        };
        let colors = behind.into_iter().flatten();
        let color = colors
            .filter_map(|side| node(&game, beside(pos, side), true)?.color)
            .next();
        if let Some(color) = color.filter(|_| bus || SCREENS.contains(&name)) {
            set_property(&mut game, pos, "color", COLORS[color]);
        }
        touch(&game, pos);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        // The client clicks with the other hand too, as it does not know that the first did something.
        if click.hand != Hand::Main {
            return None;
        }
        clicks::block(host, click.player, click.pos, click.stack)
            .then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        clicks::block(host, click.player, click.pos, None).then_some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        stale(|stale| stale.insert([x, y, z]));
    }

    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        let states = level.block_states();
        let name = BlockMetadata::name(&states, event.state.block());
        event.source |= name.is_ok_and(|name| name == "applied_energistics:level_emitter");
    }

    /// The emitter gives its signal to the block its torch points at.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let states = level.block_states();
        let name = BlockMetadata::name(&states, event.state.block());
        if name.is_ok_and(|name| name == "applied_energistics:level_emitter")
            && level.state_property(event.state, "lit") == Some("true")
        {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Block {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        looks::sent(event.entity)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        looks::draw(host, event);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let nbt = &mut event.entity.nbt;
        let fresh = !nbt.contains_key(&JOINED.into());
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let id = game.native_block(pos);
        let Some(name) = name_of(&id) else { return };
        if stale(|stale| stale.remove(&pos)) || fresh {
            nbt.insert(JOINED.into(), Tag::Byte(1));
            look(&mut game, pos, name);
            net::changed(game.level.dimension_id(), pos);
        }
        if name == "controller" {
            let stored = machine::get::<f32>(nbt, STORED).unwrap_or(0.0);
            let stored = net::run(&mut game, pos, stored);
            machine::put(nbt, STORED, &stored);
            let level = net::level(&game, pos);
            set_property(&mut game, pos, "level", &level.to_string());
            return;
        }
        if name == "crank_top" {
            grind::tick(&mut game, pos, nbt);
            return;
        }
        if name == "chest" {
            let cell = event.entity.items.first().is_some_and(Option::is_some);
            if set_property(&mut game, pos, "cell", &cell.to_string()) {
                net::changed(game.level.dimension_id(), pos);
            }
        }
        // Without its controller a block goes dark by itself.
        let beat = (game.game_time() + i64::from(pos[0] ^ pos[2])).rem_euclid(HEARTBEAT) == 0;
        if beat && !net::is_on(&game, pos) {
            if SCREENS.contains(&name) {
                set_property(&mut game, pos, "powered", "false");
            }
            if name == "level_emitter" {
                devices::signal(&mut game, pos, false);
            }
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let item = event.stack.item();
        let own = OWN.get()?.iter().find(|(key, _)| *key == item);
        let block = event.state.block();
        let (_, name) = HOLDERS.get()?.iter().find(|(key, _)| *key == block)?;
        Some(takes(name, event.slot as usize, own.map(|(_, name)| *name)))
    }
}
