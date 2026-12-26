//! The rock crusher and the rolling machine. Both take MJ into their own buffer, keep their slots as
//! the rules in `rail::factory` keep them, and show them through the one screen table.

use super::owner;
use super::{machines, screens, structures};
use mod_api::*;
use rail::factory::{RockCrusher, RollingMachine, Slot};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game::face;
use rekkit_hooks::power::{MJ, MjReceiver, MjStore};
use rekkit_hooks::{Entity, Game, machine};

pub(super) const POWER: &str = "mj";
/// The rock crusher's buffer, in MJ.
const CRUSHER_CAPACITY: f32 = 1_600.0;
/// The rolling machine's buffer, in MJ.
const ROLLING_CAPACITY: f32 = 500.0;
/// The most one push brings. shortcut: the crusher's own limit is not read; the rolling machine's 100 is used for both.
const MAX_IN: f64 = 100.0;
/// The crusher's sound is the original's `mob.irongolem.death`, renamed in the game to this.
const CRUSH_SOUND: &str = "minecraft:entity.iron_golem.death";

/// A machine's MJ at its own block, or the master's MJ reached through another block of its structure.
struct Power {
    level: LevelRef,
    pos: [i32; 3],
    capacity: f32,
}

/// Forwards to the master's MJ from another block of the structure.
struct Relay(Capability<dyn MjReceiver>);

impl MjReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let stored = Game::at(host, self.level)
            .native_with_mod_block_entity(self.pos, |other| {
                machine::get::<f32>(&other.nbt, POWER).unwrap_or(0.0)
            })
            .unwrap_or(0.0);
        MjStore {
            stored: stored.into(),
            capacity: self.capacity.into(),
            min_in: 0.0,
            max_in: MAX_IN,
        }
    }

    /// What does not fit is lost, as in the original.
    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        Game::at(host, self.level).native_with_mod_block_entity(self.pos, |other| {
            let stored = machine::get::<f32>(&other.nbt, POWER).unwrap_or(0.0);
            let room = (self.capacity - stored).max(0.0);
            let add = (mj as f32).clamp(0.0, room);
            machine::put(&mut other.nbt, POWER, &(stored + add));
        });
    }
}

impl MjReceiver for Relay {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        self.0.store(host)
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        self.0.receive(host, mj);
    }
}

/// The MJ receiver of the block at `at`: its own, when it is the master or stands alone, else the master's.
fn power_at(
    host: &mut dyn ServerHost,
    at: &BlockSide,
    capacity: f32,
) -> Option<Box<dyn MjReceiver>> {
    let mut game = Game::at(host, at.level);
    let master = structures::master(&mut game, at.pos).map(|held| held.master);
    match master {
        Some(master) if master != at.pos => {
            let own = at.level.capability(host, &MJ, master, at.side)?;
            Some(Box::new(Relay(own)))
        }
        _ => Some(Box::new(Power {
            level: at.level,
            pos: at.pos,
            capacity,
        })),
    }
}

/// The rock crusher's slots: 0-8 input (from above only), 9-17 output (from the other sides).
const CRUSHER_IN: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8];
const CRUSHER_OUT: &[usize] = &[9, 10, 11, 12, 13, 14, 15, 16, 17];

fn crusher_slots(side: Option<Direction>) -> &'static [usize] {
    match side {
        Some(Direction::Up) => CRUSHER_IN,
        Some(_) => CRUSHER_OUT,
        None => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
    }
}

/// The rolling machine's slots: 0 result, 1-4 buffer, 5-13 grid. Only the result comes out.
const ROLLING_SLOTS: usize = 14;

/// Whether the crusher's input or output take `slot` from the player or a hopper.
fn crusher_output(slot: usize) -> bool {
    slot >= 9
}

pub struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        let (MenuContainer::Main, Some(pos)) = (event.container, event.context.pos) else {
            return;
        };
        let player = event.context.player.and_then(|id| host.player(id));
        let level = player.and_then(|player| player.level(host));
        let block = level
            .and_then(|level| level.block(host, pos))
            .map(|key| key.id(host));
        let slot = event.slot;
        match block.as_deref() {
            Some("railcraft:rock_crusher") => event.may_place &= !crusher_output(slot),
            Some("railcraft:rolling_machine") => event.may_place &= slot != 0,
            _ => {}
        }
    }
}

/// The block's container: which slots a hopper or a face may put in and take out.
fn container(
    r: &mut dyn Registrar,
    name: &str,
    slots: usize,
    inputs: &[usize],
    outputs: &[usize],
    sides: [&[usize]; 3],
) {
    let block = r.block_key(&super::id(name));
    let [below, above, around] = sides.map(<[usize]>::to_vec);
    let around = std::array::from_fn::<_, 4, _>(|_| around.clone());
    let [north, south, west, east] = around;
    r.block_container(
        &block,
        ModContainer {
            slots,
            menu: Some(format!("railcraft:slots_{slots}").as_str().into()),
            inputs: inputs.to_vec(),
            outputs: outputs.to_vec(),
            faces: [below, above, north, south, west, east],
        },
    );
}

/// Ticks the crusher on the master only, with its MJ.
fn tick_crusher(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    if structures::own(&entity.nbt).is_none_or(|link| link.master != pos) {
        return;
    }
    let mut state = machine::load::<RockCrusher>(&entity.nbt).unwrap_or_default();
    let mut slots = machines::piles(game, &entity.items);
    let before = slots.clone();
    let mut energy = machine::get::<f32>(&entity.nbt, POWER).unwrap_or(0.0);
    let out = {
        let mut world = machines::Asked(&mut *game);
        state.tick(&mut slots, &mut energy, &mut world)
    };
    machines::write_back(game, &before, &slots, &mut entity.items);
    if out.sound.is_some() {
        // `TileRockCrusher#g`: volume 1.5, pitch 0.7 to 0.95 (random in the original; by the clock here).
        let pitch = 0.7 + 0.25 * (game.game_time() % 100) as f32 / 100.0;
        let at = pos.map(|v| f64::from(v) + 0.5);
        game.play_sound(CRUSH_SOUND, at, 1.5, pitch);
    }
    machine::put(&mut entity.nbt, POWER, &energy);
    entity.data = vec![
        machines::height(energy, CRUSHER_CAPACITY as u32, 48.0),
        state.scaled(29) as i32,
    ];
    machine::store(&mut entity.nbt, &state);
}

/// `TileRollingMachine#g`: the first grid slot holding exactly one stackable item takes one more of
/// the same from a chest beside the machine, once a tick.
fn pull_from_chests(game: &mut Game, pos: [i32; 3], grid: &mut [Slot]) {
    let index = grid.iter().position(|slot| {
        slot.as_ref()
            .is_some_and(|pile| pile.count == 1 && machines::stack_size(&*game, &pile.id) > 1)
    });
    let Some(pile) = index.and_then(|i| grid[i].as_mut()) else {
        return;
    };
    for side in [
        Side::Down,
        Side::Up,
        Side::North,
        Side::South,
        Side::West,
        Side::East,
    ] {
        let [x, y, z] = pos;
        let [dx, dy, dz] = side.offset();
        let chest = [x + dx, y + dy, z + dz];
        if game.native_block(chest) != "minecraft:chest" {
            continue;
        }
        let from = face(side.opposite());
        let Some(views) = game.native_container_slots(chest, from) else {
            continue;
        };
        let found = views.iter().find(|view| {
            view.stack
                .as_ref()
                .is_some_and(|stack| stack.item == pile.id && stack.extra == pile.extra)
        });
        let Some(view) = found else {
            continue;
        };
        if game.native_extract_item(chest, from, view.slot, 1) > 0 {
            pile.count += 1;
            return;
        }
    }
}

/// Ticks the rolling machine, which is one block with its own MJ.
fn tick_rolling(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<RollingMachine>(&entity.nbt).unwrap_or_default();
    let mut all = machines::piles(game, &entity.items);
    let before = all.clone();
    let mut energy = machine::get::<f32>(&entity.nbt, POWER).unwrap_or(0.0);
    let out = {
        let (front, grid) = all.split_at_mut(5);
        pull_from_chests(game, pos, grid);
        let mut world = machines::Asked(&mut *game);
        state.tick(grid, front, &mut energy, &mut world)
    };
    machines::write_back(game, &before, &all, &mut entity.items);
    machines::eject(game, pos, &out);
    machine::put(&mut entity.nbt, POWER, &energy);
    entity.data = vec![
        machines::height(energy, ROLLING_CAPACITY as u32, 48.0),
        state.scaled(23) as i32,
    ];
    machine::store(&mut entity.nbt, &state);
}

/// The rock crusher's block: a multiblock, so every block of it keeps the entity.
#[derive(Clone, Copy)]
struct CrusherBlock;

#[mod_api::horizon_part]
impl BlockPart for CrusherBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
        Flow::Continue
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::click(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::open_empty(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CrusherBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        machines::ticked(host, event, tick_crusher);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::sheet("rock_crusher")?))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Some(sheet) = screens::sheet("rock_crusher") {
            screens::draw(sheet, event);
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        crusher_output(event.slot as usize).then_some(false)
    }
}

/// The rolling machine's block: one block, its own entity.
#[derive(Clone, Copy)]
struct RollingBlock;

#[mod_api::horizon_part]
impl BlockPart for RollingBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RollingBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        machines::ticked(host, event, tick_rolling);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::sheet("rolling_machine")?))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Some(sheet) = screens::sheet("rolling_machine") {
            screens::draw(sheet, event);
        }
    }

    /// Only the result comes out; the buffer and the grid stay in until the craft uses them.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        (event.slot == 0).then_some(false)
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part("railcraft:slots_14", SlotRules);
    r.menu_part("railcraft:slots_18", SlotRules);

    let crusher = r
        .block_entity_type("rock_crusher")
        .blocks(&["rock_crusher"])
        .build();
    if let Err(error) = r.block_entity_part(&crusher, CrusherBlock) {
        log::error!("railcraft:rock_crusher: {error:?}");
    }
    r.block_entity_capability(&MJ, &crusher, |host, at| {
        power_at(host, &at, CRUSHER_CAPACITY)
    });
    container(
        r,
        "rock_crusher",
        18,
        CRUSHER_IN,
        CRUSHER_OUT,
        [CRUSHER_OUT, CRUSHER_IN, CRUSHER_OUT],
    );
    structures::offer_items(r, &crusher, crusher_slots);

    let rolling = r
        .block_entity_type("rolling_machine")
        .blocks(&["rolling_machine"])
        .build();
    if let Err(error) = r.block_entity_part(&rolling, RollingBlock) {
        log::error!("railcraft:rolling_machine: {error:?}");
    }
    r.block_entity_capability(&MJ, &rolling, |host, at| {
        power_at(host, &at, ROLLING_CAPACITY)
    });
    // The buffer and the grid take in from any side; only the result comes out.
    container(
        r,
        "rolling_machine",
        ROLLING_SLOTS,
        &(1..ROLLING_SLOTS).collect::<Vec<_>>(),
        &[0],
        [&[0], &[1, 2, 3, 4], &[0]],
    );
}
