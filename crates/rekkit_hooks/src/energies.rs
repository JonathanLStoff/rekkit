use mod_api::{CapabilityKey, ServerHost};

#[mod_api::extension]
pub trait EmcNode: Send + Sync {
    fn receive(&self, host: &mut dyn ServerHost, amount: i32, side: u8, simulate: bool) -> bool;

    fn bonus(&self, host: &mut dyn ServerHost) -> i32;

    fn is_relay(&self, host: &mut dyn ServerHost) -> bool;
}

pub const EMC: CapabilityKey<dyn EmcNode> = CapabilityKey::extension("equivalent_rust_2:emc");

#[mod_api::extension]
pub trait BluNode: Send + Sync {
    fn fill(&self, host: &mut dyn ServerHost);
}

pub const BLUTRICITY: CapabilityKey<dyn BluNode> =
    CapabilityKey::extension("rekkit:blutricity");

#[mod_api::extension]
pub trait LifeTank: Send + Sync {
    fn fill(&self, host: &mut dyn ServerHost, lp: i32) -> i32;
}

pub const LIFE_ESSENCE: CapabilityKey<dyn LifeTank> =
    CapabilityKey::extension("rekkit:life_essence");
