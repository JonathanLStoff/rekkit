use crate::front_text;
use crate::machine_screens;
use crate::network::{self, Kind};
use crate::security;

use mod_api::*;
use mrfs::access::Right;
use mrfs::power::{
    CONVERTER_IC_AMOUNT_MAX, CONVERTER_IC_SIZES, Converter, Extractor, ExtractorInput, Fuel,
    Settings, SwitchMode,
};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::bridge::{custom_data_text, set_custom_data};
use rekkit_hooks::eu::give;
use rekkit_hooks::eu_machine;
use rekkit_hooks::game::SlotView;
use rekkit_hooks::machine;
use rekkit_hooks::power::{MJ, MjReceiver, MjStore};
use rekkit_hooks::{Entity, Game, Stack};
use std::collections::HashMap;

const KINDS: [(&str, Kind); 2] = [
    ("mrfs:extractor", Kind::Extractor),
    ("mrfs:converter", Kind::Converter),
];
const LINK: &str = "mrfs:link";
const IC_ON: &str = "mrfs:ic_on";
const IC_SIZE: &str = "mrfs:ic_size";
const IC_AMOUNT: &str = "mrfs:ic_amount";
const ACTIVE: &str = "mrfs:active";
const FORCICIUM: &str = "mrfs:forcicium";
const CELL: &str = "mrfs:forcicium_cell";
const CAP_UPGRADE: &str = "mrfs:capacitor_capacity_upgrade";
const BOOSTER: &str = "mrfs:extractor_booster_upgrade";
const EX_MODE: &str = "mrfs:ex_mode";
const EX_BUFFER: &str = "mrfs:ex_buffer";
const EX_WORK: &str = "mrfs:ex_work";
const EX_TICKER: &str = "mrfs:ex_ticker";
const EX_CYCLES: &str = "mrfs:ex_cycles";
const MJ_IN: &str = "mrfs:mj_in";
const CELL_LEVEL: &str = "mffs_charge";
const EX_CHARGING: &str = "mrfs:ex_charging";
const EU_CAPACITY: i32 = 200_000;
const EU_MAX_IN: i32 = 2_048;
const EXTRACTOR_SLOTS: [[f32; 2]; 5] = [
    [82.0, 26.0],
    [145.0, 40.0],
    [20.0, 66.0],
    [39.0, 66.0],
    [112.0, 26.0],
];
const CONVERTER_SLOTS: [[f32; 2]; 1] = [[44.0, 28.0]];
const CELL_SLOT: usize = 4;

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in KINDS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let _ = r.block_entity_part(&entity, Machine { kind });
        let slots = match kind {
            Kind::Capacitor | Kind::Projector => continue,
            Kind::Extractor => {
                eu_machine::joins(
                    r,
                    &entity,
                    eu_machine::everywhere,
                    eu_machine::explode_machine,
                );
                r.block_entity_capability(&MJ, &entity, |_, at| Some(Box::new(MjIntake(at))));
                EXTRACTOR_SLOTS.len()
            }
            Kind::Converter => CONVERTER_SLOTS.len(),
        };
        let block = r.block_key(name);
        let all = || (0..slots).collect::<Vec<_>>();
        r.block_container(
            &block,
            ModContainer {
                slots,
                menu: Some(name.into()),
                inputs: all(),
                outputs: all(),
                faces: std::array::from_fn(|_| all()),
            },
        );
    }
}

fn front_rows(nbt: &Compound) -> Vec<String> {
    vec![
        format!("WE: {}", network::int(nbt, EX_WORK)),
        format!("WC left: {}", network::int(nbt, EX_CYCLES)),
        format!("FE Cap: {}", network::int(nbt, EX_BUFFER)),
    ]
}

fn item_at(slots: &[SlotView], at: usize) -> Option<&Stack> {
    slots.iter().find(|view| view.slot == at)?.stack.as_ref()
}

fn shown(values: &[i64]) -> Vec<i32> {
    values
        .iter()
        .map(|value| i32::try_from(*value).unwrap_or(i32::MAX))
        .collect()
}

struct Machine {
    kind: Kind,
}

struct MjIntake(BlockSide);

impl MjReceiver for MjIntake {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let s = Settings::default();
        Game::at(host, self.0.level)
            .native_with_mod_block_entity(self.0.pos, |entity| {
                let charging = machine::get::<bool>(&entity.nbt, EX_CHARGING).unwrap_or(false);
                let max = Extractor::max_work(charging, &s);
                let need = (max - network::int(&entity.nbt, EX_WORK)).max(0);
                let request = (need * s.mj_work_den / s.mj_work_num) as f64;
                MjStore {
                    stored: 0.0,
                    capacity: request,
                    min_in: 1.0,
                    max_in: request,
                }
            })
            .unwrap_or_default()
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        Game::at(host, self.0.level).native_with_mod_block_entity(self.0.pos, |entity| {
            let held = network::int(&entity.nbt, MJ_IN);
            machine::put(&mut entity.nbt, MJ_IN, &(held + mj as i64));
        });
    }
}

#[mod_api::horizon_part]
impl BlockPart for Machine {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let open = security::opens(&mut game, event.click.pos, event.click.player, Right::Eb);
        security::refuse(&mut game, open)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Machine {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if !matches!(self.kind, Kind::Extractor) {
            return;
        }
        let state = host.block_state_string(event.state).unwrap_or_default();
        front_text::draw(event.draw, &state, &front_rows(&event.entity.nbt));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let (width, height, inventory, slots) = match self.kind {
            Kind::Extractor => (
                176.0,
                186.0,
                [8.0, 104.0],
                EXTRACTOR_SLOTS.map(Some).to_vec(),
            ),
            Kind::Converter => (
                256.0,
                216.0,
                [50.0, 133.0],
                CONVERTER_SLOTS.map(Some).to_vec(),
            ),
            Kind::Capacitor | Kind::Projector => return None,
        };
        Some(Screen {
            width,
            height,
            slots,
            inventory_x: inventory[0],
            inventory_y: inventory[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        machine_screens::draw(&self.kind, event);
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if !may_use(host, event) {
            return;
        }
        let entity = &mut *event.entity;
        match (&self.kind, event.context.id) {
            (Kind::Extractor, machine_screens::EX_MODE_BUTTON) => {
                let mode = network::int(&entity.nbt, EX_MODE) ^ 1;
                machine::put(&mut entity.nbt, EX_MODE, &mode);
            }
            (Kind::Converter, machine_screens::IC_ON_BUTTON) => {
                let on = !machine::get::<bool>(&entity.nbt, IC_ON).unwrap_or(false);
                machine::put(&mut entity.nbt, IC_ON, &on);
            }
            (
                Kind::Converter,
                machine_screens::IC_SIZE_BUTTON | machine_screens::IC_AMOUNT_BUTTON,
            ) if machine::get::<bool>(&entity.nbt, IC_ON).unwrap_or(false) => {}
            (Kind::Converter, machine_screens::IC_SIZE_BUTTON) => {
                let size =
                    (network::int(&entity.nbt, IC_SIZE) + 1) % CONVERTER_IC_SIZES.len() as i64;
                machine::put(&mut entity.nbt, IC_SIZE, &size);
            }
            (Kind::Converter, machine_screens::IC_AMOUNT_BUTTON) => {
                let amount = network::int(&entity.nbt, IC_AMOUNT) % CONVERTER_IC_AMOUNT_MAX + 1;
                machine::put(&mut entity.nbt, IC_AMOUNT, &amount);
            }
            _ => {}
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut items = std::mem::take(&mut event.entity.items);
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let id = network::id_of(&mut entity);
        let pos = event.pos;
        crate::frame::sync_active(&mut game, pos, &entity.nbt);
        match self.kind {
            Kind::Capacitor | Kind::Projector => {}
            Kind::Extractor => extractor(&mut game, pos, id, &mut entity, &mut items),

            Kind::Converter => converter(&mut game, pos, id, &mut entity, &items),
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
        event.entity.items = items;
    }
}

pub fn may_use(host: &mut dyn ServerHost, event: &MenuButtonEvent<'_>) -> bool {
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    let id = machine::get::<i32>(&event.entity.nbt, network::ID).unwrap_or(0);
    crate::frame::allowed_with(
        &mut game,
        event.context.pos,
        &event.entity.items,
        id,
        event.context.player,
    )
}

fn target(entity: &Entity, own: i32) -> Option<i32> {
    machine::get::<i32>(&entity.nbt, LINK).filter(|id| *id != 0 && *id != own)
}

fn extractor(
    game: &mut Game,
    pos: [i32; 3],
    id: i32,
    entity: &mut Entity,
    items: &mut [Option<ItemStack>],
) {
    network::here(game, pos, id, Kind::Extractor);
    let s = Settings::default();
    let slots: Vec<SlotView> = items
        .iter()
        .enumerate()
        .map(|(slot, st)| SlotView {
            slot,
            stack: st.as_ref().map(|s| game.stack(s)),
        })
        .collect();
    let mut ex = Extractor {
        buffer: network::int(&entity.nbt, EX_BUFFER),
        work: network::int(&entity.nbt, EX_WORK),
        ticker: u32::try_from(network::int(&entity.nbt, EX_TICKER)).unwrap_or(0),
        cycles: u32::try_from(network::int(&entity.nbt, EX_CYCLES)).unwrap_or(0),
    };
    let mut eu = eu_machine::load(&entity.nbt);
    eu.capacity = EU_CAPACITY;
    eu.max_in = EU_MAX_IN;
    let active = machine::get::<bool>(&entity.nbt, ACTIVE).unwrap_or(false);
    let cell_stack = item_at(&slots, CELL_SLOT).filter(|st| st.item == CELL && st.count == 1);
    let cell_here = cell_stack.is_some();
    let cell_level = cell_stack.map_or(0, |st| cell_level_of(st).min(s.cell_max_level));
    let charging =
        network::int(&entity.nbt, EX_MODE) == 1 && cell_here && cell_level < s.cell_max_level;
    if active {
        let room = (Extractor::max_work(charging, &s) - ex.work).max(0);
        let taken = i64::from(eu.energy).min(room);
        eu.energy -= i32::try_from(taken).unwrap_or(0);
        ex.work += taken;
    }
    let fuel = if item_at(&slots, 0).is_some_and(|st| st.item == FORCICIUM && st.count > 0) {
        Fuel::Forcicium
    } else if !charging && cell_here && cell_level > 0 {
        Fuel::Cell
    } else {
        Fuel::Empty
    };
    let upgrades = |name: &str| {
        (1..4)
            .filter_map(|at| item_at(&slots, at))
            .filter(|st| st.item == name)
            .map(|st| st.count)
            .sum::<u32>()
    };
    let capacity = Extractor::capacity(upgrades(CAP_UPGRADE), &s);
    let full = i64::from(s.cycles_for(fuel));
    let link = target(entity, id);
    let link_free = link
        .and_then(|t| network::power(game, pos, t))
        .map_or(0, |(stored, max)| {
            network::to_i64(max) - network::to_i64(stored)
        })
        .max(0);
    let input = ExtractorInput {
        active,
        capacity_upgrades: upgrades(CAP_UPGRADE).min(s.upgrade_max),
        booster: upgrades(BOOSTER).min(s.booster_max),
        mj_offered: network::int(&entity.nbt, MJ_IN),
        ue_watts_offered: 0,
        fuel,
        charging_cell: charging.then_some(cell_level),
        link_free_space: link_free,
    };
    let step = ex.tick(&input, &s);
    if let Some(t) = link.filter(|_| step.fe_to_link > 0) {
        let moved = network::to_i64(network::give(
            game,
            pos,
            t,
            network::to_u64(step.fe_to_link),
        ));
        ex.buffer += step.fe_to_link - moved;
    }
    let mut cell = i64::from(cell_level);
    if step.cell_gain {
        cell += 1;
    }
    if step.cell_use {
        cell = (cell - 1).max(0);
    }
    let cell = u32::try_from(cell).unwrap_or(0).min(s.cell_max_level);
    let written = cell == cell_level || write_cell(items, cell);
    if step.consume_fuel && written {
        take_fuel(items);
    }
    machine::put(&mut entity.nbt, EX_CHARGING, &charging);
    machine::put(&mut entity.nbt, MJ_IN, &0i64);
    machine::put(&mut entity.nbt, EX_BUFFER, &ex.buffer);
    machine::put(&mut entity.nbt, EX_WORK, &ex.work);
    machine::put(&mut entity.nbt, EX_TICKER, &i64::from(ex.ticker));
    machine::put(&mut entity.nbt, EX_CYCLES, &i64::from(ex.cycles));
    entity.data = shown(&[
        ex.buffer,
        capacity,
        ex.work_percent(charging, &s),
        i64::from(ex.cycles),
        network::int(&entity.nbt, EX_MODE),
        full,
    ]);
    eu_machine::store(&mut entity.nbt, &eu);
}

fn cell_level_of(cell: &Stack) -> u32 {
    custom_data_text(cell.extra.as_deref())
        .get(CELL_LEVEL)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn write_cell(items: &mut [Option<ItemStack>], level: u32) -> bool {
    let Some(Some(cell)) = items.get_mut(CELL_SLOT) else {
        return false;
    };
    let entries = HashMap::from([(CELL_LEVEL.to_string(), level.to_string())]);
    set_custom_data(cell, &entries, None);
    true
}

fn take_fuel(items: &mut [Option<ItemStack>]) {
    let Some(slot) = items.get_mut(0) else {
        return;
    };
    let Some(st) = slot.as_mut() else {
        return;
    };
    if st.count() <= 1 {
        *slot = None;
    } else {
        let _ = st.set_count(st.count() - 1);
    }
}

fn converter(
    game: &mut Game,
    pos: [i32; 3],
    id: i32,
    entity: &mut Entity,
    items: &[Option<mod_api::ItemStack>],
) {
    network::here(game, pos, id, Kind::Converter);
    let s = Settings::default();
    let on = machine::get::<bool>(&entity.nbt, IC_ON).unwrap_or(false);
    let size = network::int(&entity.nbt, IC_SIZE);
    let amount = network::int(&entity.nbt, IC_AMOUNT).max(1);
    let link = items
        .first()
        .and_then(|slot| slot.as_ref())
        .and_then(|stack| network::card_target(&game.stack(stack)))
        .filter(|t| *t != id);
    let (available, capacity) = link
        .and_then(|t| network::power(game, pos, t))
        .map_or((0, 0), |(stored, max)| {
            (network::to_i64(stored), network::to_i64(max))
        });
    entity.data = shown(&[i64::from(on), size, amount, available, capacity]);
    let Some(t) = link else {
        return;
    };
    let conv = Converter {
        switch: SwitchMode::Manual,
        switch_value: true,
        ic_on: on,
        ic_size: usize::try_from(size).unwrap_or(0),
        ic_amount: amount,
        ..Converter::default()
    };
    let step = conv.tick(available, i64::MAX, 0, false, &s);
    if step.fe_taken <= 0 {
        return;
    }
    let taken = network::to_i64(network::take(game, pos, t, network::to_u64(step.fe_taken)));
    if taken < step.fe_taken {
        network::give(game, pos, t, network::to_u64(taken));
        return;
    }
    let packet = i32::try_from(step.eu_sent).unwrap_or(0);
    let accepted = i64::from(give(game, pos, &Side::ALL, packet));
    let refund = s.fe_cost(step.eu_sent - accepted, s.eu_divisor());
    if refund > 0 {
        network::give(game, pos, t, network::to_u64(refund));
    }
}
