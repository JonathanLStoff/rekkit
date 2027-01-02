use super::projectile::{self, SHOWN};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

const SHURIKEN: &str = "tconstruct:shuriken";
const SPIN_DEGREES_PER_TICK: f32 = 20.0;
const SCALE: f32 = 0.6;

#[derive(Clone)]
struct Drawn {
    item: ItemKey,
    spins: bool,
}

static DRAWN: Mutex<Option<HashMap<u32, Drawn>>> = Mutex::new(None);

pub fn client_tick(host: &dyn ClientHost) {
    let mut drawn = HashMap::new();
    if let Ok(all) = host.query(&SHOWN) {
        for row in all.iter().flatten() {
            let AttachmentHolder::Entity(entity) = row.holder else {
                continue;
            };
            let Some(item) = Identifier::parse(&row.value.item)
                .ok()
                .and_then(|id| host.item_key(&id))
            else {
                continue;
            };
            let spins = row.value.item == SHURIKEN;
            drawn.insert(entity.id(), Drawn { item, spins });
        }
    }
    *DRAWN.lock().unwrap_or_else(PoisonError::into_inner) = Some(drawn);
}

struct Shot;

impl EntityRenderer for Shot {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let shown = DRAWN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .and_then(|drawn| drawn.get(&entity.id).cloned());
        let Some(shown) = shown else {
            return Ok(());
        };
        let stack = ItemStack::of(shown.item);
        let pivot = [0.0; 3];
        draw.push();
        if shown.spins {
            draw.rotate_about([1.0, 0.0, 0.0], 90.0, pivot);
            draw.rotate_about([0.0, 1.0, 0.0], entity.age * SPIN_DEGREES_PER_TICK, pivot);
        } else {
            draw.rotate_about([0.0, 1.0, 0.0], entity.yaw - 90.0, pivot);
            draw.rotate_about([0.0, 0.0, 1.0], entity.pitch, pivot);
        }
        draw.scale([SCALE; 3]);
        draw.translate([-0.5; 3]);
        let drawn = draw.item(&stack, ItemDisplayContext::None, None, 0);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err("tconstruct: a projectile's item model is missing".into())
        }
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event
        .renderers
        .register(projectile::ENTITY.to_string(), Arc::new(Shot));
}
