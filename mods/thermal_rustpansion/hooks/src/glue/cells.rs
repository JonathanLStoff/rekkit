//! The energy cells, one block per tier: RF storage with six side modes. The server pushes each
//! output side's RF into the neighbour there; RF from a neighbour comes in through an input side.

use super::dynamos::ENERGY_BAR;
use super::screens::{self, Choice, Key, Sheet};
use super::tools::charge_bar;
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver};
use rekkit_hooks::{Entity, Game, bridge, game, machine};
use std::collections::HashMap;
use thermal::cell::{Cell, CellItem, CellTier};

/// What a click moves the limit by: the original's 5 for a left click, 1 for a right click.
const STEP: u64 = 5;
const FINE_STEP: u64 = 1;

/// A right click is the same button with `RIGHT` added to its id (the click event has no shift).
const RIGHT: i32 = 16;

/// The buttons: the four limits (receive less and more, then send less and more, the original's order),
/// then one side button per face in `Side::ALL` order (ids 4-9). A side button shows its mode, `data[3 + i]`:
/// 0 off, 1 output, 2 input. Its left click steps forward through the original's order, its right click back.
const CHOICES: &[Choice] = &[
    Choice {
        id: 0,
        rect: [28.0, 56.0, 14.0, 14.0],
        labels: &["-"],
        pick: 0,
    },
    Choice {
        id: 1,
        rect: [44.0, 56.0, 14.0, 14.0],
        labels: &["+"],
        pick: 0,
    },
    Choice {
        id: 2,
        rect: [118.0, 56.0, 14.0, 14.0],
        labels: &["-"],
        pick: 0,
    },
    Choice {
        id: 3,
        rect: [134.0, 56.0, 14.0, 14.0],
        labels: &["+"],
        pick: 0,
    },
    Choice {
        id: 4,
        rect: [154.0, 10.0, 18.0, 12.0],
        labels: &["Off", "Out", "In"],
        pick: 3,
    },
    Choice {
        id: 5,
        rect: [154.0, 22.0, 18.0, 12.0],
        labels: &["Off", "Out", "In"],
        pick: 4,
    },
    Choice {
        id: 6,
        rect: [154.0, 34.0, 18.0, 12.0],
        labels: &["Off", "Out", "In"],
        pick: 5,
    },
    Choice {
        id: 7,
        rect: [154.0, 46.0, 18.0, 12.0],
        labels: &["Off", "Out", "In"],
        pick: 6,
    },
    Choice {
        id: 8,
        rect: [154.0, 58.0, 18.0, 12.0],
        labels: &["Off", "Out", "In"],
        pick: 7,
    },
    Choice {
        id: 9,
        rect: [154.0, 70.0, 18.0, 12.0],
        labels: &["Off", "Out", "In"],
        pick: 8,
    },
];

/// The cell's screen: its energy bar and the four limit buttons. Every tier shares it.
const SHEET: Sheet = Sheet {
    kind: Key::Cell,
    title: "Energy Cell",
    texture: "thermal_rustpansion:gui/energy_cell",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[],
    bars: &[ENERGY_BAR],
    choices: CHOICES,
    inventory_y: 84.0,
};

/// The menu's values (`data_slots` 9): the energy in pixels of 42, the receive and send limits, then
/// each face's mode in `Side::ALL` order.
fn shown(cell: &Cell) -> Vec<i32> {
    let energy = &cell.energy;
    let px = screens::px(energy.stored_rf, energy.capacity_rf, screens::ENERGY_PX);
    let mut values = vec![
        px,
        energy.max_receive_rf as i32,
        energy.max_extract_rf as i32,
    ];
    values.extend(Side::ALL.map(|side| cell.sides[side as usize] as i32));
    values.push(screens::redstone_code(cell.redstone));
    values
}

/// The cell's menu: the buttons move the receive and send limits.
pub struct CellMenu(pub CellTier);

#[mod_api::horizon_part]
impl MenuPart for CellMenu {
    fn menu_button_click(&self, _: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let Some(other) = event.entity.as_deref_mut() else {
            return;
        };
        let (id, tier) = (event.context.id, self.0);
        // Ids from REDSTONE_ID up would read as right clicks below, so the redstone button goes first.
        if id == screens::REDSTONE_ID {
            let mut cell = saved(&other.nbt, tier);
            cell.redstone = cell.redstone.next();
            machine::store(&mut other.nbt, &cell);
            return;
        }
        let (id, right) = if id >= RIGHT {
            (id - RIGHT, true)
        } else {
            (id, false)
        };
        let step = if right { FINE_STEP } else { STEP };
        let mut cell = saved(&other.nbt, tier);
        let (send, receive) = (cell.energy.max_extract_rf, cell.energy.max_receive_rf);
        match id {
            0 => cell.set_receive(receive.saturating_sub(step)),
            1 => cell.set_receive(receive.saturating_add(step)),
            2 => cell.set_send(send.saturating_sub(step)),
            3 => cell.set_send(send.saturating_add(step)),
            4..=9 => cell.cycle_side(Side::ALL[(id - 4) as usize], !right),
            _ => return,
        }
        machine::store(&mut other.nbt, &cell);
    }
}

/// The custom data entry a broken cell keeps its `CellItem` under, as JSON.
const CELL: &str = "cell";
const SIGNAL: &str = "signal";

/// The cell blocks, by name, and their tier.
const TIERS: [(&str, CellTier); 5] = [
    ("cell_creative", CellTier::Creative),
    ("cell_basic", CellTier::Basic),
    ("cell_hardened", CellTier::Hardened),
    ("cell_reinforced", CellTier::Reinforced),
    ("cell_resonant", CellTier::Resonant),
];

/// One cell block, of one tier.
pub struct CellBlock {
    name: &'static str,
    tier: CellTier,
}

/// The cell in a block entity, or a new one where none is saved yet.
fn saved(nbt: &Compound, tier: CellTier) -> Cell {
    machine::load::<Cell>(nbt).unwrap_or_else(|| Cell::new(tier))
}

/// The comparator's reading of a cell: 0 when empty, else 1 to 15 as it fills.
fn signal(cell: &Cell) -> i32 {
    let stored = cell.energy.stored_rf;
    if stored == 0 {
        return 0;
    }
    let capacity = cell.energy.capacity_rf.max(1);
    1 + (u128::from(stored.min(capacity)) * 14 / u128::from(capacity)) as i32
}

/// The reading the cell last gave its neighbours (-1 before any), kept so they are told only on a change.
fn last_signal(nbt: &Compound) -> i32 {
    match nbt.get(&SIGNAL.into()) {
        Some(Tag::Int(value)) => *value,
        _ => -1,
    }
}

/// The engine's side as the cell's side.
fn side_of(face: mod_api::Direction) -> Side {
    use mod_api::Direction as Face;
    match face {
        Face::Down => Side::Down,
        Face::Up => Side::Up,
        Face::North => Side::North,
        Face::South => Side::South,
        Face::West => Side::West,
        Face::East => Side::East,
    }
}

/// The front of the block faces the placer (the same yaw rule as the machines).
fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// One server tick of a cell: each output side pushes what its neighbour takes.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, tier: CellTier) {
    let mut cell = saved(&entity.nbt, tier);
    let runs = cell.redstone.allows(game.native_neighbor_signal(pos) > 0);
    for side in Side::ALL {
        let offer = if runs { cell.offer(side) } else { 0 };
        if offer == 0 {
            continue;
        }
        let Some(cap) = receiver(game, pos, side) else {
            continue;
        };
        let accepted = cap.receive_rf(game.host, offer, false);
        cell.sent(accepted);
    }
    let level = cell.charge_level().to_string();
    if game.native_block_property(pos, "level").as_deref() != Some(level.as_str()) {
        game.native_set_block_property(pos, "level", &level);
    }
    entity.data = shown(&cell);
    machine::store(&mut entity.nbt, &cell);
    let reading = signal(&cell);
    if last_signal(&entity.nbt) != reading {
        entity.nbt.insert(SIGNAL.into(), Tag::Int(reading));
        if let Some(state) = game.level.block_state(&*game.host, pos) {
            let _ =
                game.level
                    .update_neighbors(game.host, pos, state, NeighbourUpdate::OutputSignal);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for CellBlock {
    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        event.output = signal(&saved(&nbt, self.tier));
    }

    /// `ItemBlockCell` placement: the item's energy and settings become the new cell's.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let Some(item) = bridge::custom_data(stack)
            .get(CELL)
            .and_then(|text| ::serde_json::from_str::<CellItem>(text).ok())
        else {
            return;
        };
        let tier = self.tier;
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                machine::store(&mut entity.nbt, &Cell::from_item(tier, item));
            });
        }
    }

    /// A wrench turns the cell (or takes it down); anything else reaches the screen.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        super::tools::tool_click(host, event.click)
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        screens::open_on_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CellBlock {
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
        tick(&mut game, event.pos, &mut entity, self.tier);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(&SHEET))
    }

    /// The engine gives a press on a block's own screen to the block, and the button to the menu.
    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if let Some(choice) = CHOICES
            .iter()
            .find(|choice| screens::inside(choice.rect, event.at))
        {
            return Some(choice.id + if event.right { RIGHT } else { 0 });
        }
        if event.right {
            None
        } else {
            screens::redstone_click(event.at)
        }
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(&SHEET, event);
    }

    /// `ItemBlockCell`: the broken cell drops one item holding its `CellItem`; the block's loot table is empty.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let id = format!("thermal_rustpansion:{}", self.name);
        let Some(key) = game::known_key(&id) else {
            return;
        };
        let item = game::Stack {
            item: id,
            count: 1,
            damage: 0,
            extra: None,
        };
        let Some(mut stack) = game::build(key, &item) else {
            return;
        };
        let cell = saved(&event.entity.nbt, self.tier).to_item();
        let Ok(text) = ::serde_json::to_string(&cell) else {
            return;
        };
        bridge::set_custom_data(&mut stack, &HashMap::from([(CELL.to_string(), text)]), None);
        event.drops.push(stack);
    }
}

/// A cell's RF from one side: a neighbour pushes in through the cell's face it touches.
struct Port {
    tier: CellTier,
    at: BlockSide,
}

impl RfReceiver for Port {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let tier = self.tier;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let energy = saved(&other.nbt, tier).energy;
                RfStore {
                    stored: energy.stored_rf,
                    capacity: energy.capacity_rf,
                    max_receive: energy.max_receive_rf,
                    max_extract: energy.max_extract_rf,
                }
            })
            .unwrap_or_default()
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let Some(side) = self.at.side.map(side_of) else {
            return 0;
        };
        let tier = self.tier;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut cell = saved(&other.nbt, tier);
                let taken = cell.receive_from(side, rf, simulate);
                if !simulate && taken > 0 {
                    machine::store(&mut other.nbt, &cell);
                }
                taken
            })
            .unwrap_or(0)
    }

    /// An output side gives up to its send setting, as it does when the cell pushes by itself.
    fn extract_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let Some(side) = self.at.side.map(side_of) else {
            return 0;
        };
        let tier = self.tier;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut cell = saved(&other.nbt, tier);
                let given = cell.offer(side).min(rf);
                if !simulate && given > 0 {
                    cell.sent(given);
                    machine::store(&mut other.nbt, &cell);
                }
                given
            })
            .unwrap_or(0)
    }
}

/// An energy cell item's bar: the RF its custom data keeps, of its tier's capacity. Creative has none.
struct CellItemBar(CellTier);

#[mod_api::horizon_part]
impl ItemPart for CellItemBar {
    fn item_bar(&self, _: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        if matches!(self.0, CellTier::Creative) {
            return;
        }
        let Some(item) = bridge::custom_data(event.stack)
            .get(CELL)
            .and_then(|text| ::serde_json::from_str::<CellItem>(text).ok())
        else {
            return;
        };
        *event.bar = Some(charge_bar(item.energy as f32 / self.0.capacity() as f32));
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, tier) in TIERS {
        let id = format!("thermal_rustpansion:{name}");
        let key = r.item_key(&id);
        game::remember(&id, key);
        r.item_part(key, CellItemBar(tier));
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, CellBlock { name, tier }) {
            log::error!("thermal_rustpansion:{name}: {error:?}");
        }
        let block = r.block_key(&format!("thermal_rustpansion:{name}"));
        let menu = format!("thermal_rustpansion:{name}");
        r.block_container(
            &block,
            ModContainer {
                slots: 2,
                menu: Some(menu.as_str().into()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                faces: std::array::from_fn(|_| Vec::new()),
            },
        );
        r.menu_part(&menu, CellMenu(tier));
        r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(Port { tier, at })));
    }
}
