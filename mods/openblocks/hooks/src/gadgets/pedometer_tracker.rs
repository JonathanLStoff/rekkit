//! The walk this client's player measures. No hook of its own: the pedometer's hooks use it.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::{Registrar, RegistrationContext};
use ox::gadgets::pedometer_tracker::Walk;

static WALK: Mutex<Option<Walk>> = Mutex::new(None);

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// None while nothing is measured.
pub fn walk() -> MutexGuard<'static, Option<Walk>> {
    WALK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// This client has another player now, or none: the original kept the walk in the player.
pub fn player_replaced() {
    *walk() = None;
}
