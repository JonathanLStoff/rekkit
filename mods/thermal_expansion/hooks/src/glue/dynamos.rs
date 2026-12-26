//! The five dynamos: each keeps its fuel slot, tanks and RF in the block entity, ticks on the server
//! and pushes its RF out of the coil. Only the coil face gives RF; nothing is taken in.

use super::machines::{drop_of, refusal};
use super::sides;
use mod_api::*;
use rekkit_core::fluid::FluidTank;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game::face;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver};
use rekkit_hooks::{Entity, Game, machine};
use thermal::augment;
use thermal::dynamo::{
    Dynamo, DynamoInput, DynamoKind, ENERVATION_ITEMS, OTHER_RF, REACTANT_ITEMS, STEAM_ITEMS,
    SlotItem, SlotUse, WOOD_RF, burn_rf, table_rf,
};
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
        SlotUse::None | SlotUse::Drained => {}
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
    machine::store(&mut entity.nbt, &dynamo);
}

#[mod_api::horizon_part]
impl BlockPart for DynamoBlock {
    /// An augment in hand is installed into the dynamo; a refusal says why in chat.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        let name = id.strip_prefix("thermal_expansion:")?;
        if !name.starts_with("augment_") {
            return None;
        }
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
}

#[mod_api::horizon_part]
impl BlockEntityPart for DynamoBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// The installed augments come out with the block, one item each.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let dynamo = saved(&event.entity.nbt, self.0);
        for installed in &dynamo.augments {
            if let Some(stack) = augment::dynamo_item(installed).and_then(drop_of) {
                event.drops.push(stack);
            }
        }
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
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, DynamoBlock(kind)) {
            log::error!("thermal_expansion:{name}: {error:?}");
        }
        if kind.spec().tanks > 0 {
            let block = r.block_key(&format!("thermal_expansion:{name}"));
            r.block_fluids(&block, fluids(kind));
        }
        r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(Coil { kind, at })));
    }
}
