//! Energy Units: the cables, how packets travel them, and what stores and converts them.

pub mod buffer;
pub mod cable;
pub mod electric_item;
pub mod net;
pub mod storage;
pub mod transformer;

pub use buffer::Buffer;

/// What `injectEnergy` did with a packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Injected {
    /// Taken but for `left`.
    Took { left: i32 },
    /// Too much for the machine.
    Explodes,
}
