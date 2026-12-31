//! The variometer's three keys. The original has them only when the thermals are on as the game
//! starts. The game lists its keys before it reads any mod's settings, so here they are always in
//! the list, and do nothing while the thermals are off.

use std::sync::{Mutex, PoisonError};

use mod_api::*;
use ox::base::config::{MOD_ID, settings};
use ox::gadgets::brick_key::Key;
use ox::glider::vario::Vario;

use super::audio::with_vario;

/// No key until the player chooses one.
const NONE: &str = "key.keyboard.unknown";

type Does = fn(&mut Vario);

const KEYS: [(&str, &str, Does); 3] = [
    ("vario_switch", "key.keyboard.v", Vario::toggle),
    ("vario_vol_up", NONE, Vario::louder),
    ("vario_vol_down", NONE, Vario::quieter),
];

static PRESSED: Mutex<[Key; 3]> = Mutex::new([Key::new(), Key::new(), Key::new()]);

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    for (id, key, _) in KEYS {
        r.register_key_mapping(
            KeyRegistration::new(id, key)
                .label(&format!("openblocks.keybind.{id}"))
                .category("openblocks.keybind.category"),
        );
    }
}

/// Each press counts once, however long the key is held.
pub fn client_tick_post(host: &mut dyn ClientHost) {
    let works = settings().hangglider.enable_thermal;
    let mut pressed = PRESSED.lock().unwrap_or_else(PoisonError::into_inner);
    for ((id, _, does), key) in KEYS.into_iter().zip(pressed.iter_mut()) {
        let mut down = host.is_down(MOD_ID, id);
        // A press may be over within the tick.
        while host.consume_click(MOD_ID, id) {
            down = true;
        }
        if key.pressed(down) && works {
            let (on, volume) = with_vario(|vario| {
                does(vario);
                (vario.is_on(), vario.volume())
            });
            // Nothing on the screen tells of it, as in the original.
            log::info!(
                "variometer {}, volume {volume}",
                if on { "on" } else { "off" }
            );
        }
    }
}
