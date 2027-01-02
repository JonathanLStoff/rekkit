use std::sync::{Arc, Mutex, PoisonError};

use mod_api::*;
use ox::base::config::MOD_ID;
use ox::gadgets::brick_key::{Key, allowed, read, write};

const CHANNEL: &str = "openblocks:player_action";
const KEY: &str = "drop_brick";
const EMOTES: &str = "emote_wheel";

static PRESSED: Mutex<Key> = Mutex::new(Key::new());

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.b")
            .label("openblocks.keybind.drop_brick")
            .category("openblocks.keybind.category"),
    );
    r.add_payload(
        PayloadDeclaration::new(
            PayloadId(CHANNEL.into()),
            "1".into(),
            PayloadProtocol::Play,
            PayloadDirection::ToServer,
            true,
            HandlerThread::Main,
        ),
        Some(Arc::new(Action)),
        None,
    );
}

pub fn client_tick_post(host: &mut dyn ClientHost) {
    let mut down = host.is_down(MOD_ID, KEY);
    while host.consume_click(MOD_ID, KEY) {
        down = true;
    }
    let pressed = PRESSED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pressed(down);
    if pressed && allowed(false) {
        send(host);
    }
}

pub fn screen_opening(
    host: &dyn ClientHost,
    event: &ScreenOpeningEvent<'_>,
) -> Option<ScreenOpening> {
    let ours = event.new.id == EMOTES && allowed(false) && is_held(host);
    ours.then_some(ScreenOpening::Cancel)
}

fn is_held(host: &dyn ClientHost) -> bool {
    ('a'..='z').chain('0'..='9').any(|name| {
        let key = format!("key.keyboard.{name}");
        host.is_key_down(&key) && host.key_mapping_matches(MOD_ID, KEY, &key, 0)
    })
}

pub fn screen_key_pressed_pre(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) {
    if !event.repeat
        && allowed(true)
        && host.key_mapping_matches(MOD_ID, KEY, event.key, event.modifiers)
        && host.local_player().is_some()
    {
        send(host);
    }
}

fn send(host: &dyn ClientHost) {
    let sent = host.queue_payload_to_server(&PayloadId(CHANNEL.into()), PayloadBytes(write()));
    if let Err(error) = sent {
        log::debug!("{CHANNEL}: {error:?}");
    }
}

struct Action;

impl IPayloadHandler for Action {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        if read(&payload.0)
            && let Ok(player) = context.player()
            && let Ok(host) = context.server_host()
        {
            super::bricks::scared(host, player);
        }
        Ok(())
    }
}
