//! The energy devices of Equivalent Rust 2: the energy collectors and the antimatter relays,
//! mk1 to mk3. Each is a block entity with its slots, its tick, its screen and its place on the EMC
//! network (`net`).

use std::sync::OnceLock;

use ee2::collector::{Collector, Tier as CollectorTier};
use ee2::emc;
use ee2::klein::Star;
use ee2::pace::factor;
use ee2::relay::{Relay, Tier as RelayTier};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{furnaces, kit, net};
use net::Role;

/// The six devices of this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    Collector(CollectorTier),
    Relay(RelayTier),
}

impl Model {
    fn role(self) -> Role {
        match self {
            Model::Collector(tier) => Role::Collector(tier),
            Model::Relay(tier) => Role::Relay(tier),
        }
    }
}

const DEVICES: [(&str, Model); 6] = [
    ("energy_collector_mk1", Model::Collector(CollectorTier::Mk1)),
    ("energy_collector_mk2", Model::Collector(CollectorTier::Mk2)),
    ("energy_collector_mk3", Model::Collector(CollectorTier::Mk3)),
    ("antimatter_relay_mk1", Model::Relay(RelayTier::Mk1)),
    ("antimatter_relay_mk2", Model::Relay(RelayTier::Mk2)),
    ("antimatter_relay_mk3", Model::Relay(RelayTier::Mk3)),
];

const KLEIN_IDS: [&str; 6] = [
    "equivalent_rust_2:klein_star_ein",
    "equivalent_rust_2:klein_star_zwei",
    "equivalent_rust_2:klein_star_drei",
    "equivalent_rust_2:klein_star_vier",
    "equivalent_rust_2:klein_star_sphere",
    "equivalent_rust_2:klein_star_omega",
];

/// The item keys hoppers may meet (the EMC items and the klein stars) with their ids: a hook that
/// judges a stack gets only its key, and has no host to ask for the id.
static KNOWN: OnceLock<Vec<(ItemKey, &'static str)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let known: Vec<_> = emc::ids()
        .chain(KLEIN_IDS)
        .map(|id| (r.item_key(id), id))
        .collect();
    let _ = KNOWN.set(known);
    for (name, model) in DEVICES {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Device(model)) {
            log::error!("equivalent_rust_2:{name}: {error:?}");
        }
        net::joins(r, &entity, model.role());
        let block = r.block_key(&format!("equivalent_rust_2:{name}"));
        r.block_container(&block, hopper(model, name));
    }
}

/// The container as hoppers see it: the slots they may fill and empty, and the slots each face
/// reaches. Which stack goes where is judged by `admits`.
fn hopper(model: Model, name: &str) -> ModContainer {
    let (slots, inputs, outputs, reach): (usize, Vec<usize>, Vec<usize>, Vec<usize>) = match model {
        Model::Collector(tier) => (
            tier.slots(),
            (0..tier.output()).collect(),
            vec![tier.output()],
            (0..=tier.output()).collect(),
        ),
        Model::Relay(tier) => (
            tier.slots(),
            (0..=tier.charge()).collect(),
            vec![tier.charge()],
            (0..tier.slots()).collect(),
        ),
    };
    ModContainer {
        slots,
        menu: Some(format!("equivalent_rust_2:{name}")),
        inputs,
        outputs,
        faces: std::array::from_fn(|_| reach.clone()),
    }
}

/// Whether a hopper may put `key` into `slot`: a collector takes a klein star in slot 0 and fuel in
/// its inputs; a relay takes what has EMC in its drain and inputs and a klein star in its charge slot.
fn admits(model: Model, slot: usize, key: ItemKey) -> bool {
    let Some(id) = KNOWN
        .get()
        .and_then(|known| known.iter().find(|(known, _)| *known == key))
        .map(|(_, id)| *id)
    else {
        return false;
    };
    let klein = Star::from_id(id).is_some();
    match model {
        Model::Collector(tier) => {
            if slot == 0 {
                klein
            } else {
                slot < tier.output() && emc::is_fuel(id)
            }
        }
        Model::Relay(tier) => {
            if slot == tier.charge() {
                klein
            } else {
                slot < tier.charge() && emc::value(id) > 0
            }
        }
    }
}

struct Device(Model);

#[mod_api::horizon_part]
impl BlockPart for Device {
    /// Faces the player horizontally; the device has no up or down facing.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let side = match (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
            0 => "north",
            1 => "east",
            2 => "south",
            _ => "west",
        };
        let states = level.block_states();
        Some(event.state.with(&states, "facing", side).ok())
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Device {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, |game, pos, entity| {
            tick(game, pos, entity, self.0)
        });
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(admits(self.0, event.slot as usize, event.stack.item()))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen(self.0))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        match self.0 {
            Model::Collector(tier) => {
                let gui = collector_gui(tier);
                let mut page = Page::new(event.draw, event.origin, gui.texture, gui.size);
                draw_collector(&mut page, gui, event.data);
            }
            Model::Relay(tier) => {
                let gui = relay_gui(tier);
                let mut page = Page::new(event.draw, event.origin, gui.texture, gui.size);
                draw_relay(&mut page, gui, event.data);
            }
        }
    }
}

/// The time factor (`woftFactor`); pedestals and watching players are not read yet, so both count zero.
pub(super) fn time_factor(_: &Game) -> f32 {
    factor(0, 0)
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, model: Model) {
    match model {
        Model::Collector(tier) => collector_tick(game, pos, entity, tier),
        Model::Relay(tier) => relay_tick(game, pos, entity, tier),
    }
}

fn collector_tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, tier: CollectorTier) {
    let mut state: Collector = machine::load(&entity.nbt).unwrap_or_default();
    let before = state.clone();
    let mut items = furnaces::load(game, entity);
    let light = kit::light(game, pos);
    let factor = time_factor(game);
    state.tick(
        tier,
        &mut items,
        light,
        factor,
        &mut net::Ports::new(game, pos),
    );
    furnaces::store(game, entity, &items);
    finish(game, pos, entity, &mut state, &before);
    let g = state.gauges(tier, &items);
    entity.data = vec![
        g.sun,
        g.fuel,
        g.time,
        g.klein,
        g.time_points,
        g.klein_points.unwrap_or(0),
        i32::from(g.klein_points.is_some()),
    ];
}

fn relay_tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, tier: RelayTier) {
    let mut state: Relay = machine::load(&entity.nbt).unwrap_or_default();
    let before = state.clone();
    let mut items = furnaces::load(game, entity);
    let factor = time_factor(game);
    state.tick(tier, &mut items, factor, &mut net::Ports::new(game, pos));
    furnaces::store(game, entity, &items);
    finish(game, pos, entity, &mut state, &before);
    let g = state.gauges(tier, &items);
    entity.data = vec![
        g.energy,
        g.drain,
        g.charge,
        g.energy_points,
        g.drain_points,
        g.charge_points,
    ];
}

/// What a neighbour added to a device's saved state while the device was ticking.
trait Absorb {
    fn absorb(&mut self, before: &Self, live: &Self);
}

impl Absorb for Collector {
    fn absorb(&mut self, before: &Self, live: &Self) {
        let added = live.accumulate.saturating_sub(before.accumulate);
        self.accumulate = self.accumulate.saturating_add(added);
    }
}

impl Absorb for Relay {
    fn absorb(&mut self, before: &Self, live: &Self) {
        let added = live.scaled_energy.saturating_sub(before.scaled_energy);
        self.scaled_energy = self.scaled_energy.saturating_add(added);
    }
}

/// Ends a tick: the state keeps what neighbours added to the live block entity meanwhile, and is
/// saved both to the entity this tick hands back and to the live block entity.
fn finish<S: Absorb + Serialize + DeserializeOwned + Default>(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    state: &mut S,
    before: &S,
) {
    // The ticking device is out of the world, so there is no live copy to absorb from.
    if let Some(live) = net::read::<S>(game, pos) {
        state.absorb(before, &live);
    }
    machine::store(&mut entity.nbt, state);
    net::store(game, pos, state);
}

/// A slot grid filled down each column, `rows` high, from `origin`; slots are 18 pixels apart.
fn by_column(origin: [f32; 2], rows: usize, count: usize) -> Vec<[f32; 2]> {
    (0..count)
        .map(|k| {
            [
                origin[0] + (k / rows) as f32 * 18.0,
                origin[1] + (k % rows) as f32 * 18.0,
            ]
        })
        .collect()
}

/// A slot grid filled along each row, `per_row` wide, from `origin`.
fn by_row(origin: [f32; 2], per_row: usize, count: usize) -> Vec<[f32; 2]> {
    (0..count)
        .map(|k| {
            [
                origin[0] + (k % per_row) as f32 * 18.0,
                origin[1] + (k / per_row) as f32 * 18.0,
            ]
        })
        .collect()
}

/// Every slot place of a device, in the slot order of the contract: the working slot, the inputs, the
/// output and the lock (the relays: the drain slot, the inputs, the charge slot).
fn places(model: Model) -> Vec<[f32; 2]> {
    let (head, inputs, tail) = match model {
        Model::Collector(CollectorTier::Mk1) => (
            [124.0, 58.0],
            by_row([20.0, 8.0], 2, 8),
            vec![[124.0, 13.0], [153.0, 36.0]],
        ),
        Model::Collector(CollectorTier::Mk2) => (
            [140.0, 58.0],
            by_column([18.0, 8.0], 4, 12),
            vec![[140.0, 13.0], [169.0, 36.0]],
        ),
        Model::Collector(CollectorTier::Mk3) => (
            [158.0, 58.0],
            by_column([18.0, 8.0], 4, 16),
            vec![[158.0, 13.0], [187.0, 36.0]],
        ),
        Model::Relay(RelayTier::Mk1) => (
            [67.0, 43.0],
            by_column([27.0, 17.0], 3, 6),
            vec![[127.0, 43.0]],
        ),
        Model::Relay(RelayTier::Mk2) => (
            [84.0, 44.0],
            by_column([26.0, 18.0], 4, 12),
            vec![[144.0, 44.0]],
        ),
        Model::Relay(RelayTier::Mk3) => (
            [104.0, 58.0],
            by_column([28.0, 18.0], 5, 20),
            vec![[164.0, 58.0]],
        ),
    };
    let mut all = vec![head];
    all.extend(inputs);
    all.extend(tail);
    all
}

fn screen(model: Model) -> Screen {
    let (size, inventory) = match model {
        Model::Collector(tier) => {
            let gui = collector_gui(tier);
            (gui.size, gui.inventory)
        }
        Model::Relay(tier) => {
            let gui = relay_gui(tier);
            (gui.size, gui.inventory)
        }
    };
    kit::screen(size, &places(model), inventory)
}

/// A collector's GUI: its texture and size, the player's inventory, and the places of its bars and
/// numbers (`GuiCollector`, `GuiCollector2`, `GuiCollector3`).
struct CollectorGui {
    texture: &'static str,
    size: [f32; 2],
    inventory: [f32; 2],
    text_x: f32,
    sun_x: f32,
    sun_from: f32,
    fuel_x: f32,
    fuel_from: f32,
    time_x: f32,
}

const COLLECTOR_MK1: CollectorGui = CollectorGui {
    texture: "equivalent_rust_2:gui/collector",
    size: [176.0, 166.0],
    inventory: [8.0, 84.0],
    text_x: 60.0,
    sun_x: 126.0,
    sun_from: 177.0,
    fuel_x: 138.0,
    fuel_from: 176.0,
    time_x: 64.0,
};
const COLLECTOR_MK2: CollectorGui = CollectorGui {
    texture: "equivalent_rust_2:gui/collector2",
    size: [200.0, 165.0],
    inventory: [20.0, 84.0],
    text_x: 75.0,
    sun_x: 142.0,
    sun_from: 202.0,
    fuel_x: 154.0,
    fuel_from: 201.0,
    time_x: 80.0,
};
const COLLECTOR_MK3: CollectorGui = CollectorGui {
    texture: "equivalent_rust_2:gui/collector3",
    size: [218.0, 165.0],
    inventory: [30.0, 84.0],
    text_x: 91.0,
    sun_x: 160.0,
    sun_from: 220.0,
    fuel_x: 172.0,
    fuel_from: 219.0,
    time_x: 98.0,
};

fn collector_gui(tier: CollectorTier) -> &'static CollectorGui {
    match tier {
        CollectorTier::Mk1 => &COLLECTOR_MK1,
        CollectorTier::Mk2 => &COLLECTOR_MK2,
        CollectorTier::Mk3 => &COLLECTOR_MK3,
    }
}

/// A relay's GUI: the texture and the places of its bars and numbers, as the original draws them.
struct RelayGui {
    texture: &'static str,
    size: [f32; 2],
    inventory: [f32; 2],
    title: &'static str,
    title_at: [f32; 2],
    energy_at: [f32; 2],
    energy_text: [f32; 2],
    drain_at: [f32; 2],
    charge_at: [f32; 2],
    drain_text: [f32; 2],
    charge_text: [f32; 2],
    /// The row of the texture the bars are cut from.
    row: f32,
    burn_at: [f32; 2],
    burn_from: f32,
    /// The burn bar's height at no fuel: mk1 draws one pixel more than the level, mk2 and mk3 two.
    burn_rows: f32,
    cook_at: [f32; 2],
    cook_from: f32,
}

const RELAY_MK1: RelayGui = RelayGui {
    texture: "equivalent_rust_2:gui/array",
    size: [175.0, 176.0],
    inventory: [8.0, 95.0],
    title: "Relay",
    title_at: [30.0, 6.0],
    energy_at: [64.0, 6.0],
    energy_text: [90.0, 19.0],
    drain_at: [64.0, 67.0],
    charge_at: [116.0, 67.0],
    drain_text: [64.0, 80.0],
    charge_text: [116.0, 80.0],
    row: 177.0,
    burn_at: [67.0, 36.0],
    burn_from: 176.0,
    burn_rows: 1.0,
    cook_at: [91.0, 42.0],
    cook_from: 176.0,
};
const RELAY_MK2: RelayGui = RelayGui {
    texture: "equivalent_rust_2:gui/array2",
    size: [193.0, 182.0],
    inventory: [16.0, 101.0],
    title: "Relay MK2",
    title_at: [28.0, 6.0],
    energy_at: [86.0, 6.0],
    energy_text: [107.0, 19.0],
    drain_at: [81.0, 68.0],
    charge_at: [133.0, 68.0],
    drain_text: [81.0, 81.0],
    charge_text: [133.0, 81.0],
    row: 183.0,
    burn_at: [84.0, 36.0],
    burn_from: 194.0,
    burn_rows: 2.0,
    cook_at: [108.0, 43.0],
    cook_from: 194.0,
};
const RELAY_MK3: RelayGui = RelayGui {
    texture: "equivalent_rust_2:gui/array3",
    size: [212.0, 194.0],
    inventory: [26.0, 113.0],
    title: "Relay MK3",
    title_at: [38.0, 6.0],
    energy_at: [105.0, 6.0],
    energy_text: [127.0, 19.0],
    drain_at: [101.0, 82.0],
    charge_at: [153.0, 82.0],
    drain_text: [101.0, 95.0],
    charge_text: [153.0, 95.0],
    row: 195.0,
    burn_at: [104.0, 51.0],
    burn_from: 213.0,
    burn_rows: 2.0,
    cook_at: [128.0, 57.0],
    cook_from: 213.0,
};

fn relay_gui(tier: RelayTier) -> &'static RelayGui {
    match tier {
        RelayTier::Mk1 => &RELAY_MK1,
        RelayTier::Mk2 => &RELAY_MK2,
        RelayTier::Mk3 => &RELAY_MK3,
    }
}

/// The collector screen: the sun, fuel, time and klein bars, then the numbers (`GuiCollector`).
fn draw_collector(page: &mut Page<'_>, gui: &CollectorGui, data: &[i32]) {
    let int = |i: usize| data.get(i).copied().unwrap_or(0);
    let num = |i: usize| int(i) as f32;
    let (sun, fuel, time, klein) = (num(0), num(1), num(2), num(3));
    page.part(
        [gui.sun_x, 49.0 - sun],
        [gui.sun_from, 13.0 - sun],
        [12.0, sun],
    );
    page.part(
        [gui.fuel_x, 55.0 - fuel],
        [gui.fuel_from, 38.0 - fuel],
        [10.0, fuel + 1.0],
    );
    page.part([gui.time_x, 18.0], [0.0, 166.0], [time, 10.0]);
    page.part([gui.time_x, 58.0], [0.0, 166.0], [klein, 10.0]);
    page.text(&int(4).to_string(), [gui.text_x, 32.0], LABEL);
    if int(6) != 0 {
        page.text(&int(5).to_string(), [gui.text_x, 44.0], LABEL);
    }
}

/// The relay screen: the energy and klein bars, then the title and the numbers (`GuiRelay`).
fn draw_relay(page: &mut Page<'_>, gui: &RelayGui, data: &[i32]) {
    let int = |i: usize| data.get(i).copied().unwrap_or(0);
    let num = |i: usize| int(i) as f32;
    page.text(gui.title, gui.title_at, LABEL);
    // Nothing burns in a relay and nothing is cooked, so these stay at their empty size.
    page.part(gui.burn_at, [gui.burn_from, 13.0], [14.0, gui.burn_rows]);
    page.part(gui.cook_at, [gui.cook_from, 14.0], [1.0, 16.0]);
    page.part(gui.energy_at, [30.0, gui.row], [num(0), 10.0]);
    page.part(gui.drain_at, [0.0, gui.row], [num(1), 10.0]);
    page.part(gui.charge_at, [0.0, gui.row], [num(2), 10.0]);
    page.text(&int(3).to_string(), gui.energy_text, LABEL);
    page.text(&int(4).to_string(), gui.drain_text, LABEL);
    page.text(&int(5).to_string(), gui.charge_text, LABEL);
}
