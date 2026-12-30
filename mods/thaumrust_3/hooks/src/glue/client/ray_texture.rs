//! The textures made in code: a column of pixels that rays of light are drawn with.
//!
//! The engine makes such a texture only while a world is open, and `model_baking_completed` first runs before
//! that. So each is made in the first client tick with a player.

use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// One pixel wide, `steps` high.
pub struct RayTexture {
    id: &'static str,
    steps: u32,
    pixels: fn() -> Vec<u8>,
    made: Mutex<Made>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Made {
    /// Not tried in this world.
    No,
    /// The engine refused it: not asked again until the next world, nor told again each tick.
    Refused,
    Yes(RenderTypeRef),
}

impl RayTexture {
    pub const fn new(id: &'static str, steps: u32, pixels: fn() -> Vec<u8>) -> Self {
        Self {
            id,
            steps,
            pixels,
            made: Mutex::new(Made::No),
        }
    }

    fn made(&self) -> MutexGuard<'_, Made> {
        self.made.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `client_tick_post`: makes it if there is a world and it is not made yet.
    pub fn client_tick(&self, host: &mut dyn ClientHost) {
        if host.local_player().is_none() {
            *self.made() = Made::No;
            return;
        }
        if *self.made() != Made::No {
            return;
        }
        let made = self.make(host);
        *self.made() = made;
    }

    fn make(&self, host: &mut dyn ClientHost) -> Made {
        let Ok(id) = Identifier::parse(self.id) else {
            log::error!("{} is no id: its rays are not drawn", self.id);
            return Made::Refused;
        };
        match host.create_dynamic_texture(&id, 1, self.steps, &(self.pixels)()) {
            // The name is taken when it is still there from the world before.
            Ok(()) | Err(DynamicTextureError::NameTaken) => {
                Made::Yes(host.render_assets().entity_translucent(&id))
            }
            Err(error) => {
                log::warn!("the rays of {} are not drawn: {error:?}", self.id);
                Made::Refused
            }
        }
    }

    /// What to draw its rays with. None until it is made.
    pub fn render_type(&self) -> Option<RenderTypeRef> {
        match *self.made() {
            Made::Yes(kind) => Some(kind),
            Made::No | Made::Refused => None,
        }
    }
}
