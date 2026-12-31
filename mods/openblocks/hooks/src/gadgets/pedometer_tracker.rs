use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::{Registrar, RegistrationContext};
use ox::gadgets::pedometer_tracker::Walk;

static WALK: Mutex<Option<Walk>> = Mutex::new(None);

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn walk() -> MutexGuard<'static, Option<Walk>> {
    WALK.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn player_replaced() {
    *walk() = None;
}
