//! What InrustrialCraft 2's machines and their add-ons (Advanced Rustchines) keep the same way: the
//! energy a machine holds, the lists its machines work from and its explosion. EU only: RF and MJ
//! are in `energy`.

pub mod detonation;
pub mod electric_item;
pub mod recipes;

/// What `injectEnergy` did with a packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Injected {
    /// Taken but for `left`.
    Took { left: i32 },
    /// Too much for the machine.
    Explodes,
}

/// What every machine that takes EU keeps the same way, so that the net can reach it between two
/// of the machine's own ticks (`IEnergySink`).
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
        // Saturating: a machine deep in energy debt must not overflow.
        let room = self
            .capacity
            .saturating_add(self.over)
            .saturating_sub(self.energy)
            .max(0);
        let took = packet.min(room);
        self.energy += took;
        Injected::Took {
            left: packet - took,
        }
    }
}
