//! What every machine that takes EU keeps the same way, so that the net can reach it between two
//! of the machine's own ticks (`IEnergySink`).

use super::Injected;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buffer {
    pub energy: i32,
    pub capacity: i32,
    /// A bigger packet blows the machine up.
    pub max_in: i32,
    /// How much of a packet that does not fit it still takes: storage blocks and transformers fill
    /// past their capacity, machines do not.
    pub over: i32,
}

impl Buffer {
    /// A machine's (`TileEntityElecMachine`).
    pub const fn new(energy: i32, capacity: i32, max_in: i32) -> Self {
        Self {
            energy,
            capacity,
            max_in,
            over: 0,
        }
    }

    /// `demandsEnergy`.
    pub const fn demand(&self) -> i32 {
        self.capacity.saturating_sub(self.energy)
    }

    /// `injectEnergy`.
    pub fn inject(&mut self, packet: i32) -> Injected {
        if packet > self.max_in {
            return Injected::Explodes;
        }
        let room = (self.capacity + self.over - self.energy).max(0);
        let took = packet.min(room);
        self.energy += took;
        Injected::Took {
            left: packet - took,
        }
    }
}
