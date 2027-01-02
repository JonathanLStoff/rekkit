//! Computer peripherals between mods: a block of any mod that a ComputerCraft computer beside it
//! can wrap (ccSensors' controller, MiscPeripherals). ComputerCraft asks a neighbour that is not
//! its own block for `PERIPHERAL`; the neighbour's mod answers. Same `mod_api` capability pattern
//! as `crate::rf::RF`.

use crate::Game;
use mod_api::{Capability, CapabilityKey, ServerHost};
use rekkit_core::side::Direction;

/// A Lua value on its way between a computer and a peripheral. A string is bytes, as in Lua.
#[derive(Clone, Debug, Default, PartialEq, mod_api::Wire)]
pub enum Value {
    #[default]
    Nil,
    Bool(bool),
    Num(f64),
    Str(Vec<u8>),
    /// A table with the keys 1..n.
    List(Vec<Value>),
    /// A table with string keys, in order.
    Map(Vec<(String, Value)>),
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Str(text.as_bytes().to_vec())
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Num(number)
    }
}

impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Self::Bool(flag)
    }
}

/// The computer that asks: its id (`os.getComputerID`) and where it stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, mod_api::Wire)]
pub struct Caller {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// What a call gives back: the values, or the words of a Lua error. A peripheral that answers a
/// failure as a string value (ccSensors' "Sensor Not Found.") puts it in `values`.
#[derive(Clone, Debug, Default, PartialEq, mod_api::Wire)]
pub struct Reply {
    pub values: Vec<Value>,
    pub error: Option<String>,
}

impl Reply {
    pub fn values(values: Vec<Value>) -> Self {
        Self {
            values,
            error: None,
        }
    }

    pub fn error(words: &str) -> Self {
        Self {
            values: Vec::new(),
            error: Some(words.to_string()),
        }
    }
}

/// A read-only file the peripheral lends the computer, at `path` from the computer's root
/// (`rom/apis/sensors`).
#[derive(Clone, Debug, Default, PartialEq, Eq, mod_api::Wire)]
pub struct Mount {
    pub path: String,
    pub text: String,
}

/// A block a computer can wrap, asked through the face the computer touches.
#[mod_api::extension]
pub trait Peripheral: Send + Sync {
    /// `peripheral.getType`.
    fn kind(&self, host: &mut dyn ServerHost) -> String;
    /// `peripheral.getMethods`, in the original's order.
    fn methods(&self, host: &mut dyn ServerHost) -> Vec<String>;
    /// `peripheral.call`.
    fn call(
        &self,
        host: &mut dyn ServerHost,
        caller: Caller,
        method: &str,
        args: Vec<Value>,
    ) -> Reply;
    /// The files a computer has from this block. The computer asks when it starts, before it loads
    /// `rom/apis`.
    fn mounts(&self, host: &mut dyn ServerHost) -> Vec<Mount>;
    /// Told every tick a running computer has this block at a side. A computer that stops telling
    /// is detached: the peripheral counts the ticks itself.
    fn attached(&self, host: &mut dyn ServerHost, caller: Caller);
}

pub const PERIPHERAL: CapabilityKey<dyn Peripheral> = CapabilityKey::extension("rekkit:peripheral");

/// The peripheral of any mod next to `pos` on its `side` (asked by the face that looks back).
pub fn beside(
    game: &mut Game,
    pos: [i32; 3],
    side: Direction,
) -> Option<Capability<dyn Peripheral>> {
    let [x, y, z] = side.offset();
    let at = [pos[0] + x, pos[1] + y, pos[2] + z];
    let face = crate::game::face(side.opposite());
    game.level
        .capability(game.host, &PERIPHERAL, at, Some(face))
}
