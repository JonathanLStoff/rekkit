use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;
use twilight_forust::portal::PORTAL;

mod block;
mod cells;
mod ignite;
mod travel;

pub const DELAY_TICKS: i32 = 80;

#[derive(Clone, Copy)]
pub enum Slot {
    Waiting(i32),
    Cooling(i32),
    Arriving(&'static str),
}

pub static SLOTS: Mutex<BTreeMap<u128, Slot>> = Mutex::new(BTreeMap::new());

pub(crate) fn clear() {
    if let Ok(mut slots) = SLOTS.lock() {
        slots.clear();
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let portal = registrar.block_key(PORTAL);
    registrar.block_part(portal, block::Frame);
}

pub fn on_tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    ignite::try_ignite(host, event);
    travel::step(host, event);
}
