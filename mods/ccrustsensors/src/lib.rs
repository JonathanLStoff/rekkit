pub mod calls;
pub mod cards;
pub mod controller;
pub mod modules;
pub mod network;
pub mod reading;
pub mod sensor;

pub const MOD_ID: &str = "ccrustsensors";

pub const CHANNELS: u8 = 10;

pub const SLOT_LIMIT: u32 = 1;

pub const CHANNEL_KEY: &str = "channel";
pub const OWNER_KEY: &str = "owner";

const NONE: i32 = -1;

fn saved_channel(saved: Option<i32>) -> Option<u8> {
    let channel = u8::try_from(saved?).ok()?;
    (1..=CHANNELS).contains(&channel).then_some(channel)
}

fn owner_from(name: Option<String>) -> Option<String> {
    name.filter(|name| !name.is_empty())
}
