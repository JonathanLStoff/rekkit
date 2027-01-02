use super::{cannon, projectile};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

static SEEN: Mutex<Option<HashMap<u32, EntityRenderStateValues>>> = Mutex::new(None);

pub fn client_tick(host: &dyn ClientHost) {
    let mut seen = HashMap::new();
    projectile::see(host, &mut seen);
    cannon::see(host, &mut seen);
    *SEEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(seen);
}

pub fn values(entity: &EntityRenderState) -> EntityRenderStateValues {
    let seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    seen.as_ref()
        .and_then(|seen| seen.get(&entity.id))
        .cloned()
        .unwrap_or_default()
}
