//! The miner and the pump (`TileEntityMiner`, `TileEntityPump`): their slots are the game's items,
//! their state and charge are saved with them, and the rules are in `ic2::field::miner`.

use super::fields::{self, FieldWorld};
use super::{eu, kit};
use ic2::Stack as Item;
use ic2::energy::Buffer;
use ic2::field::miner::{self as field, Charged, Miner, Pump};
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, machine};

/// The miner's slots (`ContainerMiner`): discharge, scanner, pipes, drill.
const DISCHARGE: usize = 0;
const SCANNER: usize = 1;
const PIPES: usize = 2;
const DRILL: usize = 3;
/// The pump's slots (`ContainerPump`): cell, discharge.
const CELL: usize = 0;
const PUMP_DISCHARGE: usize = 1;
/// The Java's `pumpCharge * 41 / 200`: the charge the pump's level is drawn at.
const PUMP_CHARGE_SCALE: i32 = 200;

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in [("miner", Kind::Miner), ("pump", Kind::Pump)] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MachineBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        eu::joins(r, &entity, eu::everywhere);
        let slots = kind.slots();
        kit::container(
            r,
            name,
            slots,
            [
                &[0, 1, 2, 3][..slots],
                &[0, 1, 2, 3][..slots],
                &[0, 1, 2, 3][..slots],
            ],
        );
    }
}

/// Whether slot `slot` of the miner or the pump takes the item from a player.
pub fn takes(name: &str, slot: usize, id: &str) -> bool {
    match (name, slot) {
        ("miner", DISCHARGE) => kit::is_battery(id),
        ("miner", SCANNER) => matches!(
            id,
            "inrustrialcraft_2:od_scanner" | "inrustrialcraft_2:ov_scanner"
        ),
        ("miner", PIPES) => true,
        ("miner", DRILL) => matches!(
            id,
            "inrustrialcraft_2:mining_drill" | "inrustrialcraft_2:diamond_drill"
        ),
        ("pump", CELL) => matches!(id, "inrustrialcraft_2:empty_cell" | "minecraft:bucket"),
        ("pump", PUMP_DISCHARGE) => kit::is_battery(id),
        _ => false,
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Miner,
    Pump,
}

impl Kind {
    fn slots(self) -> usize {
        match self {
            Kind::Miner => 4,
            Kind::Pump => 2,
        }
    }

    fn buffer(self) -> Buffer {
        let (capacity, max_in) = match self {
            Kind::Miner => (field::MINER_CAPACITY, field::MINER_MAX_INPUT),
            Kind::Pump => (field::PUMP_CAPACITY, field::PUMP_MAX_INPUT),
        };
        Buffer {
            energy: 0,
            capacity,
            max_in,
            over: 0,
        }
    }
}

struct MachineBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for MachineBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for MachineBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        eu::store(&mut nbt, &self.0.buffer());
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let kind = self.0;
        kit::ticked(host, event, |game, pos, entity| match kind {
            Kind::Miner => tick_miner(game, pos, entity),
            Kind::Pump => tick_pump(game, pos, entity),
        });
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let name = match self.0 {
            Kind::Miner => "machines.miner_op",
            Kind::Pump => "machines.pump_op",
        };
        let state = host.block_state_string(event.state);
        let active = state.is_some_and(|state| state.contains("active=true"));
        kit::hum(host, event.pos, active, name);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(match self.0 {
            Kind::Miner => kit::screen(&[[81.0, 59.0], [117.0, 22.0], [81.0, 22.0], [45.0, 22.0]]),
            Kind::Pump => kit::screen(&[[62.0, 17.0], [62.0, 53.0]]),
        })
    }

    /// `GuiMiner#a` / `GuiPump#a`: the energy bolt, and for the pump the level and the tank.
    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        match self.0 {
            Kind::Miner => {
                let mut page = Page::new(
                    event.draw,
                    event.origin,
                    "inrustrialcraft_2:gui/gui_miner",
                    kit::SIZE,
                );
                kit::bolt(&mut page, [81.0, 41.0], at(0));
                kit::labels(&mut page, "Miner");
            }
            Kind::Pump => {
                let mut page = Page::new(
                    event.draw,
                    event.origin,
                    "inrustrialcraft_2:gui/gui_pump",
                    kit::SIZE,
                );
                kit::bolt(&mut page, [62.0, 36.0], at(0));
                let level = at(1) as f32;
                // The Java's order: the level line, then the water rising to it, then the tank's frame.
                page.part([99.0, 61.0 - level], [176.0, 55.0], [12.0, 5.0]);
                if level > 0.0 {
                    page.part([99.0, 66.0 - level], [176.0, 14.0], [12.0, level]);
                }
                page.part([98.0, 19.0], [188.0, 14.0], [13.0, 47.0]);
                kit::labels(&mut page, "Pump");
            }
        }
    }
}

/// The charged item of a slot, with the charge it holds.
fn charged(game: &Game, item: &Option<ItemStack>) -> Option<Charged> {
    item.as_ref().map(|item| Charged {
        stack: fields::seen(game, item),
        charge: kit::charge_of(item),
    })
}

/// Writes a charged item back into its slot.
fn put_charged(game: &Game, slot: &mut Option<ItemStack>, charged: &Option<Charged>) {
    *slot = charged.as_ref().and_then(|c| {
        let mut item = fields::engine(game, &c.stack)?;
        kit::set_charge(&mut item, c.charge);
        Some(item)
    });
}

/// Writes a plain stack back into its slot.
fn put_plain(game: &Game, slot: &mut Option<ItemStack>, stack: &Option<Item>) {
    *slot = stack.as_ref().and_then(|s| fields::engine(game, s));
}

fn tick_miner(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut buffer = eu::load(&entity.nbt);
    let fresh = Kind::Miner.buffer();
    buffer.capacity = fresh.capacity;
    buffer.max_in = fresh.max_in;
    let mut state = machine::load::<Miner>(&entity.nbt).unwrap_or_default();
    {
        let items = &entity.items;
        let view: &Game = game;
        state.discharge = charged(view, &items[DISCHARGE]);
        state.scanner = charged(view, &items[SCANNER]);
        state.pipes = items[PIPES].as_ref().map(|item| fields::seen(view, item));
        state.drill = charged(view, &items[DRILL]);
    }
    let mut world = FieldWorld::new(game);
    let active = state.tick(&mut world, pos, &mut buffer.energy);
    let game = world.into_inner();
    {
        let view: &Game = game;
        put_charged(view, &mut entity.items[DISCHARGE], &state.discharge);
        put_charged(view, &mut entity.items[SCANNER], &state.scanner);
        put_plain(view, &mut entity.items[PIPES], &state.pipes);
        put_charged(view, &mut entity.items[DRILL], &state.drill);
    }
    kit::set_active(game, pos, active);
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = vec![kit::scaled(buffer.energy, buffer.capacity, 14)];
}

fn tick_pump(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut buffer = eu::load(&entity.nbt);
    let fresh = Kind::Pump.buffer();
    buffer.capacity = fresh.capacity;
    buffer.max_in = fresh.max_in;
    let mut state = machine::load::<Pump>(&entity.nbt).unwrap_or_default();
    {
        let view: &Game = game;
        state.cell = entity.items[CELL]
            .as_ref()
            .map(|item| fields::seen(view, item));
        state.discharge = charged(view, &entity.items[PUMP_DISCHARGE]);
    }
    let mut world = FieldWorld::new(game);
    let active = state.tick(&mut world, pos, &mut buffer.energy);
    let game = world.into_inner();
    {
        let view: &Game = game;
        put_plain(view, &mut entity.items[CELL], &state.cell);
        put_charged(view, &mut entity.items[PUMP_DISCHARGE], &state.discharge);
    }
    kit::set_active(game, pos, active);
    machine::store(&mut entity.nbt, &state);
    eu::store(&mut entity.nbt, &buffer);
    entity.data = vec![
        kit::scaled(buffer.energy, buffer.capacity, 14),
        kit::scaled(state.charge, PUMP_CHARGE_SCALE, 41),
    ];
}
