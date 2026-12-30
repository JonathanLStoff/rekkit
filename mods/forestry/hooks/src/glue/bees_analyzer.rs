//! The analyzer on the engine (`TileAnalyzer`, `InventoryAnalyzer`, `ContainerAnalyzer`, `GuiAnalyzer`).

use super::bees::{bee_item, bee_of, slot};
use super::machines::{PipeRules, pipe_items};
use super::power::{ENERGY, Store, energy};
use super::screens::Ledger;
use super::{engine_stack, facing_toward, items as containers};
use fo::bees::Caste;
use fo::machines::{recipes, scaled};
use mod_api::*;
use rekkit_core::fluid::FluidTank;
use rekkit_core::inventory::{Inventory, ItemStack as Held};
use rekkit_hooks::page::Page;
use rekkit_hooks::power::MJ;
use rekkit_hooks::rf::RF;
use rekkit_hooks::{Entity, Game, machine};
use std::ops::Range;

const ID: &str = "forestry:analyzer";
const SPECIMEN: usize = 0;
const CAN: usize = 1;
const INPUTS: Range<usize> = 2..8;
const OUTPUTS: Range<usize> = 8..12;
const SLOTS: usize = 12;
const HONEY: &str = "forestry:fluid_honey";
const TANK: u32 = 10_000;
const HONEY_PER_BEE: u32 = 100;
const CYCLE: i32 = 125;
const ENERGY_PER_CYCLE: i32 = 20320;
const CAPACITY: i32 = 5000;
const MAX_IN: i32 = 800;
const SIZE: f32 = 176.0;
const TANK_PX: u32 = 58;

const NO_SPECIMEN: i32 = 1;
const NO_HONEY: i32 = 2;
const NO_SPACE: i32 = 4;
const NO_POWER: i32 = 8;
const REDSTONE: i32 = 16;

/// The block entity's own count of ticks, the work done, the steps without power, the errors.
type State = (u8, i32, i32, i32);

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("analyzer")
        .blocks(&["analyzer"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, AnalyzerBlock) {
        log::error!("{ID}: {error:?}");
    }
    let block = r.block_key(ID);
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(ID.into()),
            inputs: (CAN..INPUTS.end).collect(),
            outputs: OUTPUTS.collect(),
            faces: std::array::from_fn(|_| (0..SLOTS).collect()),
        },
    );
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![TANK as i32];
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.filters = vec![vec![HONEY.to_string()]];
    r.block_fluids(&block, tanks);
    let store = |at| Store {
        at,
        capacity: CAPACITY,
        max_in: MAX_IN,
    };
    r.block_entity_capability(&MJ, &entity, move |_, at| Some(Box::new(store(at))));
    r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(store(at))));
    r.block_entity_capability_before_game(&ITEMS, &entity, |host, at| pipe_items(Doors, host, at));
    r.menu_part(ID, Slots);
}

// shortcut: only bees are individuals here; saplings and butterflies when those are ported
fn accepts(slot: usize, id: &str) -> bool {
    match slot {
        CAN => recipes::contents(id).is_some_and(|(fluid, _)| fluid.fluid_id == HONEY),
        _ => INPUTS.contains(&slot) && Caste::of(id).is_some(),
    }
}

/// The output slots with all of `stack` in them, if all of it fits.
fn added(slots: &[Option<Held>], stack: &Held) -> Option<Vec<Option<Held>>> {
    let mut out = Inventory {
        slots: slots[OUTPUTS].to_vec(),
    };
    out.insert_item(stack.clone())
        .is_none()
        .then_some(out.slots)
}

/// `TilePowered.updateServerSide` with `hasWork` and `workCycle`: one step, every 5 ticks.
fn step(slots: &mut [Option<Held>], tank: &mut FluidTank, stored: &mut i32, state: &mut State) {
    let (_, work, no_power, troubles) = state;
    *troubles &= NO_POWER;
    if slots[SPECIMEN].is_none() {
        let mut inputs = INPUTS;
        let bee = |at: usize| {
            let held = slots[at].as_ref();
            held.is_some_and(|held| Caste::of(&held.item_id).is_some())
        };
        if let Some(at) = inputs.find(|&at| bee(at)) {
            slots[SPECIMEN] = slots[at].take();
            *work = 0;
        }
    }
    let specimen = slots[SPECIMEN].clone();
    let Some((mut specimen, (caste, mut bee))) =
        specimen.and_then(|held| bee_of(&held).map(|bee| (held, bee)))
    else {
        *troubles |= NO_SPECIMEN;
        return;
    };
    let hungry = !bee.analyzed && tank.amount_mb() < HONEY_PER_BEE;
    let full = added(slots, &specimen).is_none();
    if hungry {
        *troubles |= NO_HONEY;
    }
    if full {
        *troubles |= NO_SPACE;
    }
    if hungry || full {
        return;
    }
    let (steps, cost) = match bee.analyzed {
        true => (1, 0),
        false => (CYCLE, scaled(ENERGY_PER_CYCLE)),
    };
    if *work < steps {
        let part = (cost + steps - 1) / steps;
        if *stored >= part {
            *stored -= part;
            *work += 1;
            *no_power = 0;
            *troubles &= !NO_POWER;
        } else {
            *no_power += 1;
            if *no_power > 4 {
                *troubles |= NO_POWER;
            }
        }
    }
    if *work < steps {
        return;
    }
    if !bee.analyzed {
        tank.drain(HONEY_PER_BEE, true);
        bee.analyzed = true;
        specimen = Held {
            count: specimen.count,
            ..bee_item(caste, &bee)
        };
        slots[SPECIMEN] = Some(specimen.clone());
    }
    // The analysed stack may fit nowhere although the unanalysed one did: it waits in its slot.
    if let Some(out) = added(slots, &specimen) {
        slots[OUTPUTS].clone_from_slice(&out);
        slots[SPECIMEN] = None;
        *work = 0;
    }
}

/// `FluidHelper.drainContainers` on the can's slot: all of a container's honey or none of it.
fn pour(slots: &mut [Option<Held>], tank: &mut FluidTank) {
    let Some(held) = &mut slots[CAN] else {
        return;
    };
    let Some((fluid, rest)) = recipes::contents(&held.item_id) else {
        return;
    };
    if fluid.fluid_id != HONEY
        // An empty bucket needs the slot to itself.
        || (rest.is_some() && held.count > 1)
        || tank.fill(fluid.clone(), false) < fluid.amount_mb
    {
        return;
    }
    tank.fill(fluid, true);
    held.count -= 1;
    if held.count == 0 {
        slots[CAN] = rest.map(|empty| Held::new(empty.as_str(), 1));
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state: State = machine::load(&entity.nbt).unwrap_or_default();
    state.0 = (state.0 + 1) % 20;
    let items = entity.items.iter();
    let mut slots: Vec<Option<Held>> = items
        .map(|item| item.as_ref().map(|item| slot(game, item)))
        .collect();
    slots.resize(SLOTS, None);
    let before = slots.clone();
    let mut tank = machine::tank(&entity.nbt, 0, TANK);
    let mut stored = energy(&entity.nbt);
    if state.0.is_multiple_of(5) {
        if game.native_neighbor_signal(pos) > 0 {
            state.3 |= REDSTONE;
        } else {
            step(&mut slots, &mut tank, &mut stored, &mut state);
        }
    }
    if state.0 == 0 {
        pour(&mut slots, &mut tank);
    }
    for (at, (was, now)) in before.iter().zip(&slots).enumerate() {
        if was == now {
            continue;
        }
        let made = now.as_ref().and_then(|now| {
            let made = engine_stack(game, now);
            if made.is_none() {
                log::error!("there is no item {}", now.item_id);
            }
            made
        });
        if let Some(item) = entity.items.get_mut(at) {
            *item = made;
        }
    }
    let specimen = slots[SPECIMEN].as_ref().and_then(bee_of);
    let steps = match specimen {
        Some((_, bee)) if bee.analyzed => 1,
        _ => CYCLE,
    };
    let done = state.1.min(steps);
    entity.data = vec![
        done * 46 / steps,
        done * 100 / steps,
        stored,
        state.3,
        (tank.amount_mb() * TANK_PX / TANK) as i32,
    ];
    machine::set_tanks(&mut entity.nbt, &[&tank]);
    entity.nbt.insert(ENERGY.into(), Tag::Int(stored));
    machine::store(&mut entity.nbt, &state);
}

/// `PowerLedger`, out of the screen's numbers.
fn ledger(data: &[i32]) -> Ledger {
    let stored = format!("{} RF", data.get(2).copied().unwrap_or(0));
    Ledger {
        x: 12.0,
        lines: [
            ("Stored:", stored.clone()),
            ("Maximum Energy:", format!("{CAPACITY} RF")),
            ("Maximum Input:", format!("{MAX_IN} RF")),
        ],
        tooltip: stored,
    }
}

struct AnalyzerBlock;

#[mod_api::horizon_part]
impl BlockPart for AnalyzerBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_toward(event.context.yaw);
        let states = level.block_states();
        Some(Some(event.state.with(&states, "facing", facing).ok()?))
    }

    /// A container fills or empties the honey tank.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let item = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(item));
        let used = !game.is_sneaking()
            && containers::click_tank(&mut game, event.click.pos, event.click.hit.face);
        used.then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

// shortcut: the bee on the pedestal is not drawn in the world, when a block renderer is wanted
#[mod_api::horizon_part]
impl BlockEntityPart for AnalyzerBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let mut places = vec![[73.0, 59.0], [143.0, 24.0]];
        places.extend((0..6).map(|i| [8.0 + (i % 2) as f32 * 18.0, 28.0 + (i / 2) as f32 * 18.0]));
        places
            .extend((0..4).map(|i| [134.0 + (i % 2) as f32 * 18.0, 48.0 + (i / 2) as f32 * 18.0]));
        Some(Screen {
            width: SIZE,
            height: SIZE,
            slots: places.into_iter().map(Some).collect(),
            inventory_x: 8.0,
            inventory_y: 94.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        ledger(event.data).click(event.at, event.right)
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        event.lines.extend(ledger(event.data).tooltip(event.at));
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let number = |at: usize| event.data.get(at).copied().unwrap_or(0);
        let (high, percent) = (number(0) as f32, number(1));
        let (troubles, honey) = (number(3), number(4) as f32);
        let energy = ledger(event.data);
        // `EnumTankLevel`: empty, low, medium, high, maximum.
        let level = [5, 30, 60, 90]
            .iter()
            .filter(|&&from| percent >= from)
            .count();
        let sheet = "forestry:gui/alyzer";
        let mut page = Page::new(event.draw, event.origin, sheet, [SIZE, SIZE]);
        if honey > 0.0 {
            page.fluid(HONEY, [95.0, 24.0 + TANK_PX as f32], honey);
        }
        page.part([95.0, 24.0], [176.0, 0.0], [16.0, 60.0]);
        page.part(
            [64.0, 30.0 + 46.0 - high],
            [176.0 + level as f32 * 4.0, 60.0 + 46.0 - high],
            [4.0, high],
        );
        energy.draw(&mut page);
        page.title("Analyzer", SIZE, 6.0);
        let why = [
            (REDSTONE, "Disabled by Redstone"),
            (NO_SPECIMEN, "Nothing to analyze"),
            (NO_HONEY, "Missing liquid resources"),
            (NO_SPACE, "No inventory space"),
            (NO_POWER, "No Power"),
        ];
        if let Some((_, why)) = why.iter().find(|(bit, _)| troubles & bit != 0) {
            page.text(why, [SIZE + 4.0, 108.0], 0xFF_5555);
        }
    }
}

/// What a player may put in each slot; the specimen being analysed stays where it is.
struct Slots;

#[mod_api::horizon_part]
impl MenuPart for Slots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            let id = event.stack.item().id(host).to_string();
            event.may_place &= accepts(event.slot, &id);
        }
    }

    fn menu_slot_pickup(&self, _: &dyn Host, event: &mut MenuSlotPickupEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            event.may_pickup &= event.slot != SPECIMEN;
        }
    }
}

/// What a pipe may do: cans and bees go in, analysed bees come out.
struct Doors;

impl PipeRules for Doors {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        accepts(slot, &Game::at(host, at.level).item_id(item))
    }

    fn gives(&self, _: &mut dyn ServerHost, _: &BlockSide, slot: usize, _: ItemKey) -> bool {
        OUTPUTS.contains(&slot)
    }
}
