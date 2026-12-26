//! The energy network between devices (`IEEPowerNet`): the `equivalent_rust_2:emc` capability
//! every device that moves EMC offers, and the world a device sends through.

use std::cell::Cell;

use ee2::collector::{Collector, Tier as CollectorTier};
use ee2::furnace::Tier as FurnaceTier;
use ee2::item::Item;
use ee2::pace::{ENERGY_SIDES, World};
use ee2::relay::{Relay, Tier as RelayTier};
use mod_api::{BlockEntityTypeKey, BlockSide, Capability, CapabilityKey, Registrar, ServerHost};
use rekkit_core::side::Direction;
use rekkit_hooks::game::face;
use rekkit_hooks::{Game, machine};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::kit;

/// What a device offers its neighbours: `receiveEnergy`, its relay bonus and whether it is a relay.
#[mod_api::extension]
pub trait EmcNode: Send + Sync {
    /// Takes `amount` from the neighbour on `side` (its number in `sendEnergy`'s order, as the
    /// original passes it); with `simulate` nothing changes.
    fn receive(&self, host: &mut dyn ServerHost, amount: i32, side: u8, simulate: bool) -> bool;
    /// What the device adds to what a neighbour sends it (`relayBonus`).
    fn bonus(&self, host: &mut dyn ServerHost) -> i32;
    /// Whether the device is a relay; relays never send to relays.
    fn is_relay(&self, host: &mut dyn ServerHost) -> bool;
}

pub const EMC: CapabilityKey<dyn EmcNode> = CapabilityKey::extension("equivalent_rust_2:emc");

/// The kind of device a block entity is, with its tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Collector(CollectorTier),
    Relay(RelayTier),
    Condenser,
    Furnace(FurnaceTier),
}

/// Offers the EMC capability for the blocks of `kind`; every device calls it with its role.
pub fn joins(r: &mut dyn Registrar, kind: &BlockEntityTypeKey, role: Role) {
    r.block_entity_capability(&EMC, kind, move |_, at| Some(Box::new(Node { at, role })));
}

/// The EMC node of the device at `pos`, as its neighbour on `side` sees it.
pub fn node(game: &mut Game, pos: [i32; 3], side: Direction) -> Option<Capability<dyn EmcNode>> {
    let side = face(side);
    game.level.capability(game.host, &EMC, pos, Some(side))
}

/// Reads the saved state of the device at `pos`; none when it is not in the world (the one ticking now).
pub fn read<S: DeserializeOwned>(game: &mut Game, pos: [i32; 3]) -> Option<S> {
    game.native_with_mod_block_entity(pos, |other| machine::load::<S>(&other.nbt))
        .flatten()
}

/// Reads the saved state of the device at `pos`; a device without one reads as the default.
pub fn load<S: DeserializeOwned + Default>(game: &mut Game, pos: [i32; 3]) -> S {
    read(game, pos).unwrap_or_default()
}

/// Saves the state of the device at `pos`, into the live block entity.
pub fn store<S: Serialize>(game: &mut Game, pos: [i32; 3], state: &S) {
    game.native_with_mod_block_entity(pos, |other| machine::store(&mut other.nbt, state));
}

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Relays never send to relays and only relays pass energy on, so a chain is at most two deep
/// (relay, then a non-relay that stops there); the cap only stops a loop that should not exist.
const MAX_DEPTH: u32 = 2;

/// One level of energy passed on at once; it ends when dropped.
struct Depth;

impl Depth {
    fn enter() -> Option<Depth> {
        DEPTH.with(|depth| {
            if depth.get() >= MAX_DEPTH {
                return None;
            }
            depth.set(depth.get() + 1);
            Some(Depth)
        })
    }
}

impl Drop for Depth {
    fn drop(&mut self) {
        DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
    }
}

struct Node {
    at: BlockSide,
    role: Role,
}

impl EmcNode for Node {
    fn receive(&self, host: &mut dyn ServerHost, amount: i32, _side: u8, simulate: bool) -> bool {
        let Some(_depth) = Depth::enter() else {
            return false;
        };
        let mut game = Game::at(host, self.at.level);
        take_in(&mut game, self.at.pos, self.role, amount, simulate)
    }

    fn bonus(&self, _: &mut dyn ServerHost) -> i32 {
        match self.role {
            Role::Collector(_) | Role::Condenser | Role::Furnace(_) => 0,
            Role::Relay(tier) => tier.relay_bonus(),
        }
    }

    fn is_relay(&self, _: &mut dyn ServerHost) -> bool {
        matches!(self.role, Role::Relay(_))
    }
}

/// `receiveEnergy` of the device at `pos`: the state is read, changed and saved back.
fn take_in(game: &mut Game, pos: [i32; 3], role: Role, amount: i32, simulate: bool) -> bool {
    match role {
        Role::Collector(_) => {
            let mut state: Collector = load(game, pos);
            let taken = state.receive(amount, simulate);
            if !simulate {
                store(game, pos, &state);
            }
            taken
        }
        Role::Relay(tier) => {
            let mut state: Relay = load(game, pos);
            let taken = {
                let mut world = Ports::new(game, pos);
                state.receive(tier, amount, simulate, &mut world)
            };
            if !simulate {
                store(game, pos, &state);
            }
            taken
        }
        Role::Condenser => super::condenser::receive(game, pos, amount, simulate),
        Role::Furnace(tier) => super::furnaces::receive(game, pos, tier, amount, simulate),
    }
}

/// The sides a chest is tried on, in the original's order: +y, -y, +x, -x, +z, -z.
const CHEST_SIDES: [Direction; 6] = [
    Direction::Up,
    Direction::Down,
    Direction::East,
    Direction::West,
    Direction::South,
    Direction::North,
];

/// What `TileEE#isChest` takes: a chest or the mod's alchemical chest.
fn is_chest(id: &str) -> bool {
    matches!(
        id,
        "minecraft:chest" | "minecraft:trapped_chest" | "equivalent_rust_2:alchemical_chest"
    )
}

/// The world a device sends through: its six neighbours, and the chests and the ground.
pub struct Ports<'a, 'b> {
    game: &'a mut Game<'b>,
    pos: [i32; 3],
}

impl<'a, 'b> Ports<'a, 'b> {
    pub fn new(game: &'a mut Game<'b>, pos: [i32; 3]) -> Self {
        Self { game, pos }
    }

    fn neighbour(&mut self, side: Direction) -> Option<Capability<dyn EmcNode>> {
        let [x, y, z] = side.offset();
        let at = [self.pos[0] + x, self.pos[1] + y, self.pos[2] + z];
        node(self.game, at, side.opposite())
    }

    fn offer(&mut self, side: Direction, amount: i32, simulate: bool) -> bool {
        let number = ENERGY_SIDES.iter().position(|&s| s == side).unwrap_or(0);
        let number = u8::try_from(number).unwrap_or(0);
        match self.neighbour(side) {
            Some(node) => node.receive(self.game.host, amount, number, simulate),
            None => false,
        }
    }
}

impl World for Ports<'_, '_> {
    fn accepts(&mut self, side: Direction, amount: i32) -> bool {
        self.offer(side, amount, true)
    }

    fn send(&mut self, side: Direction, amount: i32) -> bool {
        self.offer(side, amount, false)
    }

    fn neighbour_bonus(&mut self, side: Direction) -> i32 {
        match self.neighbour(side) {
            Some(node) => node.bonus(self.game.host),
            None => 0,
        }
    }

    fn is_relay(&mut self, side: Direction) -> bool {
        match self.neighbour(side) {
            Some(node) => node.is_relay(self.game.host),
            None => false,
        }
    }

    /// `tryDropInChest`: only the first chest found is tried; what does not fit goes on the ground.
    fn to_chest(&mut self, item: Item) -> bool {
        let Some(engine) = kit::made(self.game, &item) else {
            return false;
        };
        for side in CHEST_SIDES {
            let [x, y, z] = side.offset();
            let at = [self.pos[0] + x, self.pos[1] + y, self.pos[2] + z];
            if !is_chest(&self.game.native_block(at)) {
                continue;
            }
            let stack = self.game.stack(&engine);
            return match self
                .game
                .native_insert_item(at, face(side.opposite()), stack)
            {
                None => true,
                Some(rest) => {
                    self.game.pop_resource(self.pos, rest);
                    true
                }
            };
        }
        false
    }

    fn drop(&mut self, item: Item) {
        if let Some(engine) = kit::made(self.game, &item) {
            let stack = self.game.stack(&engine);
            self.game.pop_resource(self.pos, stack);
        }
    }
}
