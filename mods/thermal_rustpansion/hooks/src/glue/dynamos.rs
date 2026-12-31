//! The five dynamos: each keeps its fuel slot, tanks and RF in the block entity, ticks on the server
//! and pushes its RF out of the coil. Only the coil face gives RF; nothing is taken in.

use super::machines::{self, drop_of, refusal};
use super::screens::{self, Bar, Gauge, Key, Sheet};
use super::sides;
use super::tools;
use mod_api::*;
use rekkit_core::fluid::FluidTank;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game::face;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver};
use rekkit_hooks::{Entity, Game, bridge, machine};
use std::collections::HashMap;
use thermal::augment;
use thermal::dynamo::{
    Dynamo, DynamoAugment, DynamoInput, DynamoKind, ENERVATION_ITEMS, OTHER_RF, REACTANT_ITEMS,
    STEAM_ITEMS, SlotItem, SlotUse, WOOD_RF, burn_rf, table_rf,
};
use thermal::fluid_machine;
use thermal::machine::AugmentError;

/// The dynamo blocks, by name, and their kind.
const KINDS: [(&str, DynamoKind); 5] = [
    ("dynamo_steam", DynamoKind::Steam),
    ("dynamo_magmatic", DynamoKind::Magmatic),
    ("dynamo_compression", DynamoKind::Compression),
    ("dynamo_reactant", DynamoKind::Reactant),
    ("dynamo_enervation", DynamoKind::Enervation),
];

/// Every dynamo tank holds 4000 mB (`MAX_FLUID`, as `thermal::dynamo` has it).
const TANK_MB: u32 = 4_000;

/// The custom data entry a broken dynamo keeps its stored RF and augments under, as JSON.
const KEPT: &str = "dynamo";

/// One dynamo block, of one kind.
pub struct DynamoBlock(pub DynamoKind);

/// The coil's name in the `facing` block state.
fn facing_name(side: Side) -> &'static str {
    match side {
        Side::Down => "down",
        Side::Up => "up",
        Side::North => "north",
        Side::South => "south",
        Side::West => "west",
        Side::East => "east",
    }
}

/// The dynamo in a block entity, or a new one where none is saved yet.
fn saved(nbt: &Compound, kind: DynamoKind) -> Dynamo {
    machine::load::<Dynamo>(nbt).unwrap_or_else(|| Dynamo::new(kind))
}

/// RF of a steam fuel. The wood and sapling tags stand in for the original's material checks.
fn steam_rf(game: &mut Game, id: &str) -> u64 {
    let table = table_rf(STEAM_ITEMS, id);
    if table > 0 {
        return table;
    }
    if sides::tagged(game, id, "minecraft:logs") {
        return WOOD_RF;
    }
    if sides::tagged(game, id, "minecraft:saplings") {
        return OTHER_RF;
    }
    let Some(key) = game.key(id) else {
        return 0;
    };
    burn_rf(u32::try_from(game.host.item_burn_time(key).unwrap_or(0)).unwrap_or(0))
}

/// The fuel item in a slot, as the dynamo's rules read it. Magmatic and compression burn no items.
fn classify(game: &mut Game, kind: DynamoKind, item: &ItemStack) -> SlotItem {
    // An RF item gives its whole store and stays (the enervation dynamo's container rule).
    if let (DynamoKind::Enervation, Some(rf)) = (kind, tools::rf_item(game, item)) {
        return if rf == 0 {
            SlotItem::Empty
        } else {
            SlotItem::Container(rf)
        };
    }
    let id = game.stack(item).item;
    let value = match kind {
        DynamoKind::Steam => steam_rf(game, &id),
        DynamoKind::Enervation => table_rf(ENERVATION_ITEMS, &id),
        DynamoKind::Reactant => table_rf(REACTANT_ITEMS, &id),
        DynamoKind::Magmatic | DynamoKind::Compression => 0,
    };
    if value == 0 {
        SlotItem::Empty
    } else {
        SlotItem::Used(value)
    }
}

/// Empties the RF item in the fuel slot and keeps it.
fn drain(entity: &mut Entity) {
    if let Some(Some(item)) = entity.items.first_mut() {
        tools::drain(item);
    }
}

/// Takes one item out of the fuel slot.
fn consume(game: &mut Game, entity: &mut Entity) {
    let Some(slot) = entity.items.first_mut() else {
        return;
    };
    let Some(item) = slot.as_ref() else {
        return;
    };
    let mut held = sides::held_of(game, item);
    held.count = held.count.saturating_sub(1);
    *slot = if held.count == 0 {
        None
    } else {
        sides::engine_stack(game, &held)
    };
}

/// The energy bar of a dynamo or a cell: `data[0]` in pixels of 42, bottom up.
pub const ENERGY_BAR: Bar = screens::energy([80.0, 18.0]);

/// The flame (steam, reactant, enervation): `data[1]` in pixels of 16, bottom up.
const FLAME: Bar = screens::scale(1, [98.0, 35.0]);

/// The first tank (left) and the second (right); the single tank of magmatic and reactant sits right.
const LEFT: Gauge = Gauge {
    at: [8.0, 9.0],
    size: [16.0, 60.0],
    data: [2, 3],
};
const RIGHT: Gauge = Gauge {
    at: [152.0, 9.0],
    size: [16.0, 60.0],
    data: [4, 5],
};
const ONLY: Gauge = Gauge {
    at: [152.0, 9.0],
    size: [16.0, 60.0],
    data: [2, 3],
};

/// The fuel slot, the same place in every dynamo that takes fuel.
const FUEL: [f32; 2] = [44.0, 35.0];

const STEAM_SHEET: Sheet = Sheet {
    kind: Key::Dynamo(DynamoKind::Steam),
    title: "Steam Dynamo",
    texture: "thermal_rustpansion:gui/dynamo_steam",
    size: [176.0, 166.0],
    slots: &[Some(FUEL)],
    gauges: &[LEFT, RIGHT],
    bars: &[ENERGY_BAR, FLAME],
    choices: &[],
    inventory_y: 84.0,
};

const MAGMATIC_SHEET: Sheet = Sheet {
    kind: Key::Dynamo(DynamoKind::Magmatic),
    title: "Magmatic Dynamo",
    texture: "thermal_rustpansion:gui/dynamo_magmatic",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[ONLY],
    bars: &[ENERGY_BAR],
    choices: &[],
    inventory_y: 84.0,
};

const COMPRESSION_SHEET: Sheet = Sheet {
    kind: Key::Dynamo(DynamoKind::Compression),
    title: "Compression Dynamo",
    texture: "thermal_rustpansion:gui/dynamo_compression",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[LEFT, RIGHT],
    bars: &[ENERGY_BAR],
    choices: &[],
    inventory_y: 84.0,
};

const REACTANT_SHEET: Sheet = Sheet {
    kind: Key::Dynamo(DynamoKind::Reactant),
    title: "Reactant Dynamo",
    texture: "thermal_rustpansion:gui/dynamo_reactant",
    size: [176.0, 166.0],
    slots: &[Some(FUEL)],
    gauges: &[ONLY],
    bars: &[ENERGY_BAR, FLAME],
    choices: &[],
    inventory_y: 84.0,
};

const ENERVATION_SHEET: Sheet = Sheet {
    kind: Key::Dynamo(DynamoKind::Enervation),
    title: "Enervation Dynamo",
    texture: "thermal_rustpansion:gui/dynamo_enervation",
    size: [176.0, 166.0],
    slots: &[Some(FUEL)],
    gauges: &[],
    bars: &[ENERGY_BAR, FLAME],
    choices: &[],
    inventory_y: 84.0,
};

/// The screen of a dynamo kind.
pub fn sheet(kind: DynamoKind) -> &'static Sheet {
    match kind {
        DynamoKind::Steam => &STEAM_SHEET,
        DynamoKind::Magmatic => &MAGMATIC_SHEET,
        DynamoKind::Compression => &COMPRESSION_SHEET,
        DynamoKind::Reactant => &REACTANT_SHEET,
        DynamoKind::Enervation => &ENERVATION_SHEET,
    }
}

/// The screen's values, as the menu sends them (`data_slots` 7): energy in pixels of 42, the flame
/// (16 while the dynamo runs; the rules keep no burn maximum to scale it by), then each tank's fluid
/// code and height in pixels of 60.
fn screen_values(dynamo: &Dynamo) -> Vec<i32> {
    let energy = &dynamo.energy;
    let energy_px = screens::px(energy.stored_rf, energy.capacity_rf, screens::ENERGY_PX);
    let mut data = vec![energy_px, if dynamo.active { 16 } else { 0 }];
    for index in 0..2 {
        let (code, px) = match dynamo.tanks.get(index) {
            Some(tank) => {
                let code = tank.fluid_id().map_or(0, fluid_machine::fluid_code);
                let px = screens::px(
                    u64::from(tank.amount_mb()),
                    u64::from(tank.capacity_mb),
                    screens::TANK_PX,
                );
                (code, px)
            }
            None => (0, 0),
        };
        data.extend([code, px]);
    }
    data.push(screens::redstone_data(
        dynamo.redstone_augment,
        dynamo.redstone,
    ));
    data
}

/// The dynamo's menu: the redstone button.
pub struct DynamoMenu;

#[mod_api::horizon_part]
impl MenuPart for DynamoMenu {
    fn menu_button_click(&self, _: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        if event.context.id != screens::REDSTONE_ID {
            return;
        }
        let Some(other) = event.entity.as_deref_mut() else {
            return;
        };
        let Some(mut dynamo) = machine::load::<Dynamo>(&other.nbt) else {
            return;
        };
        if dynamo.redstone_augment {
            dynamo.redstone = dynamo.redstone.next();
            machine::store(&mut other.nbt, &dynamo);
        }
    }
}

/// The tanks the engine keeps for the block, one per the spec: tank 0 takes the fuel (and the
/// coolant of compression), steam's tank 1 is the steam it gives out.
fn fluids(kind: DynamoKind) -> ModFluidTanks {
    let spec = kind.spec();
    let mut own = ModFluidTanks::default();
    own.tanks = vec![TANK_MB as i32; spec.tanks];
    own.inputs = if spec.coolants.is_empty() {
        vec![0]
    } else {
        vec![0, 1]
    };
    own.outputs = if kind == DynamoKind::Steam {
        vec![1]
    } else {
        vec![]
    };
    own.faces = std::array::from_fn(|_| (0..spec.tanks).collect());
    own
}

/// One server tick of a dynamo. The first tick of a new dynamo turns its coil to a receiver beside it.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: DynamoKind) {
    let mut dynamo = match machine::load::<Dynamo>(&entity.nbt) {
        Some(dynamo) => dynamo,
        None => {
            let mut fresh = Dynamo::new(kind);
            let has: [bool; 6] =
                std::array::from_fn(|i| receiver(game, pos, Side::ALL[i]).is_some());
            fresh.rotate(|side| has[side as usize]);
            fresh
        }
    };
    for (i, tank) in dynamo.tanks.iter_mut().enumerate() {
        *tank = machine::tank(&entity.nbt, i, TANK_MB);
    }
    let slot = match entity.items.first().and_then(|item| item.as_ref()) {
        Some(item) => classify(game, kind, item),
        None => SlotItem::Empty,
    };
    let input = DynamoInput {
        powered: game.native_neighbor_signal(pos) > 0,
        // shortcut: the idle fuel loss runs every 8 ticks, the original's check interval is not read yet.
        time_check: game.game_time() % 8 == 0,
        slot,
    };
    let out = dynamo.tick(input);
    if let Some(cap) = receiver(game, pos, dynamo.facing).filter(|_| out.offer_rf > 0) {
        let accepted = cap.receive_rf(game.host, out.offer_rf, false);
        dynamo.sent(accepted);
    }
    match out.slot {
        SlotUse::Consumed => consume(game, entity),
        SlotUse::Drained => drain(entity),
        SlotUse::None => {}
    }
    let coil = facing_name(dynamo.facing);
    if game.native_block_property(pos, "facing").as_deref() != Some(coil) {
        game.native_set_block_property(pos, "facing", coil);
    }
    let active = dynamo.active;
    let shown = game.native_block_property(pos, "active").as_deref() == Some("true");
    if shown != active {
        game.native_set_block_property(pos, "active", if active { "true" } else { "false" });
    }
    let tanks: Vec<&FluidTank> = dynamo.tanks.iter().collect();
    machine::set_tanks(&mut entity.nbt, &tanks);
    entity.data = screen_values(&dynamo);
    machine::store(&mut entity.nbt, &dynamo);
}

#[mod_api::horizon_part]
impl BlockPart for DynamoBlock {
    /// The stored RF and augments come back from the item the dynamo was broken into.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let Some((stored, augments)) = bridge::custom_data(stack)
            .get(KEPT)
            .and_then(|text| ::serde_json::from_str::<(u64, Vec<DynamoAugment>)>(text).ok())
        else {
            return;
        };
        let kind = self.0;
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                let mut dynamo = Dynamo::new(kind);
                dynamo.energy.stored_rf = stored.min(dynamo.energy.capacity_rf);
                dynamo.restore_augments(augments);
                machine::store(&mut entity.nbt, &dynamo);
            });
        }
    }

    /// An augment in hand is installed into the dynamo; a refusal says why in chat.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        if let Some(done) = super::tools::tool_click(host, event.click) {
            return Some(done);
        }
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        let Some(name) = id.strip_prefix("thermal_rustpansion:augment_") else {
            drop(game);
            return super::fluid_machines::bucket_click(host, event);
        };
        let name = &format!("augment_{name}");
        let (pos, kind) = (event.click.pos, self.0);
        let installed = match augment::dynamo_augment(name) {
            None => Err(AugmentError::NoEffect),
            Some(augment) => {
                let mut dynamo = game
                    .native_with_mod_block_entity(pos, |other| saved(&other.nbt, kind))
                    .unwrap_or_else(|| Dynamo::new(kind));
                let result = dynamo.install_augment(augment);
                if result.is_ok() {
                    game.native_with_mod_block_entity(pos, |other| {
                        machine::store(&mut other.nbt, &dynamo)
                    });
                }
                result
            }
        };
        match installed {
            Ok(()) => {
                game.consume_held();
                Some(InteractionResult::Success)
            }
            Err(error) => {
                game.native_chat(refusal(error));
                Some(InteractionResult::Fail)
            }
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let kind = self.0;
        if let Some(done) = machines::take_augment(host, event, |game, pos| {
            let mut dynamo = game
                .native_with_mod_block_entity(pos, |other| saved(&other.nbt, kind))
                .unwrap_or_else(|| Dynamo::new(kind));
            // No dynamo gets an augment by itself (`Dynamo::new`), so every one taken out is given back.
            let removed = dynamo.remove_last_augment()?;
            let name = augment::dynamo_item(&removed)?.to_string();
            game.native_with_mod_block_entity(pos, |other| machine::store(&mut other.nbt, &dynamo));
            Some((name, true))
        }) {
            return Some(done);
        }
        screens::open_on_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DynamoBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(sheet(self.0)))
    }

    /// The engine gives a press on a block's own screen to the block, and the button to the menu.
    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if event.right {
            None
        } else {
            screens::redstone_click(event.at)
        }
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(sheet(self.0), event);
    }

    /// The dynamo drops one item that keeps its stored RF and augments (`set_placed_by` reads them back).
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let Some((name, _)) = KINDS.iter().find(|(_, kind)| *kind == self.0) else {
            return;
        };
        let dynamo = saved(&event.entity.nbt, self.0);
        let Ok(text) = ::serde_json::to_string(&(dynamo.energy.stored_rf, &dynamo.augments)) else {
            return;
        };
        let Some(mut stack) = drop_of(name) else {
            return;
        };
        bridge::set_custom_data(&mut stack, &HashMap::from([(KEPT.to_string(), text)]), None);
        event.drops.push(stack);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }
}

/// The coil's RF: it gives RF only through the face the coil points at, and takes none.
struct Coil {
    kind: DynamoKind,
    at: BlockSide,
}

impl RfReceiver for Coil {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let kind = self.kind;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let energy = saved(&other.nbt, kind).energy;
                RfStore {
                    stored: energy.stored_rf,
                    capacity: energy.capacity_rf,
                    max_receive: 0,
                    max_extract: energy.max_extract_rf,
                }
            })
            .unwrap_or_default()
    }

    fn receive_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }

    fn extract_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let kind = self.kind;
        let side = self.at.side;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut dynamo = saved(&other.nbt, kind);
                if side != Some(face(dynamo.facing)) {
                    return 0;
                }
                let take = rf
                    .min(dynamo.energy.max_extract_rf)
                    .min(dynamo.energy.stored_rf);
                if !simulate && take > 0 {
                    dynamo.energy.extract(take, false);
                    machine::store(&mut other.nbt, &dynamo);
                }
                take
            })
            .unwrap_or(0)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in KINDS {
        machines::droppable(r, name);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, DynamoBlock(kind)) {
            log::error!("thermal_rustpansion:{name}: {error:?}");
        }
        let block = r.block_key(&format!("thermal_rustpansion:{name}"));
        let menu = format!("thermal_rustpansion:{name}");
        let fuel: Vec<usize> = if sheet(kind).slots.is_empty() {
            Vec::new()
        } else {
            vec![0]
        };
        r.block_container(
            &block,
            ModContainer {
                slots: 2,
                menu: Some(menu.as_str().into()),
                inputs: fuel.clone(),
                outputs: Vec::new(),
                faces: std::array::from_fn(|_| fuel.clone()),
            },
        );
        r.menu_part(&menu, DynamoMenu);
        if kind.spec().tanks > 0 {
            r.block_fluids(&block, fluids(kind));
        }
        r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(Coil { kind, at })));
    }
}
