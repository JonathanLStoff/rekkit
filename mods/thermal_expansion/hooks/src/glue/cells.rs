//! The energy cells, one block per tier: RF storage with six side modes. The server pushes each
//! output side's RF into the neighbour there; RF from a neighbour comes in through an input side.

use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver};
use rekkit_hooks::{Entity, Game, machine};
use thermal::cell::{Cell, CellTier};

/// The cell blocks, by name, and their tier.
const TIERS: [(&str, CellTier); 5] = [
    ("cell_creative", CellTier::Creative),
    ("cell_basic", CellTier::Basic),
    ("cell_hardened", CellTier::Hardened),
    ("cell_reinforced", CellTier::Reinforced),
    ("cell_resonant", CellTier::Resonant),
];

/// One cell block, of one tier.
pub struct CellBlock(pub CellTier);

/// The cell in a block entity, or a new one where none is saved yet.
fn saved(nbt: &Compound, tier: CellTier) -> Cell {
    machine::load::<Cell>(nbt).unwrap_or_else(|| Cell::new(tier))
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
    for side in Side::ALL {
        let offer = cell.offer(side);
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
    machine::store(&mut entity.nbt, &cell);
}

#[mod_api::horizon_part]
impl BlockPart for CellBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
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
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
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

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, tier) in TIERS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, CellBlock(tier)) {
            log::error!("thermal_expansion:{name}: {error:?}");
        }
        r.block_entity_capability(&RF, &entity, move |_, at| {
            Some(Box::new(Port { tier, at }))
        });
    }
}
