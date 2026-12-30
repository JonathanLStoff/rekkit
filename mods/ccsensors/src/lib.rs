//! ccRustSensors' rules, free of the engine so they can be tested headlessly.
//! The engine side is the `hooks/` crate.

pub mod calls;
pub mod cards;
pub mod controller;
pub mod modules;
pub mod network;
pub mod reading;
pub mod sensor;

/// The mod's id: the namespace of every block and item it adds.
pub const MOD_ID: &str = "ccsensors";

/// How many channels there are, one for each encoded card (spec Q3).
pub const CHANNELS: u8 = 10;

/// How many cards a slot of either block holds.
pub const SLOT_LIMIT: u32 = 1;

/// The saved keys both blocks have.
pub const CHANNEL_KEY: &str = "channel";
pub const OWNER_KEY: &str = "owner";

/// Saved for no channel, and for the module and probe of a card taken out.
const NONE: i32 = -1;

fn saved_channel(saved: Option<i32>) -> Option<u8> {
    let channel = u8::try_from(saved?).ok()?;
    (1..=CHANNELS).contains(&channel).then_some(channel)
}

fn owner_from(name: Option<String>) -> Option<String> {
    name.filter(|name| !name.is_empty())
}
