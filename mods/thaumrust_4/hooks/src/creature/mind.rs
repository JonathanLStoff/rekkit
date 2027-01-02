use super::saved;
use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};

const LIFE_TICKS: u32 = 1200;
const SAVE_EVERY: u32 = 20;

static HARMLESS: AtomicBool = AtomicBool::new(false);

pub(crate) fn arm() {
    HARMLESS.store(true, Ordering::SeqCst);
}

pub(crate) fn settle() {
    HARMLESS.store(false, Ordering::SeqCst);
}

pub(super) fn joined(host: &mut dyn ServerHost, id: u32) {
    if HARMLESS.swap(false, Ordering::SeqCst) {
        let mut saved = saved::read(host, id);
        saved.harmless = true;
        saved::write(host, id, saved);
    }
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let mut saved = saved::read(host, id);
    if !saved.harmless {
        return;
    }
    saved.age += 1;
    if saved.age >= LIFE_TICKS {
        if let Some(entity) = host.entity(id) {
            entity.discard(host);
        }
        return;
    }
    if saved.age.is_multiple_of(SAVE_EVERY) {
        saved::write(host, id, saved);
    }
}
