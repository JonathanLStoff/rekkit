//! Sends the messages of `tc::net` and hands those that arrive to their handlers. How to add one: see there.

use super::config;
use super::entities::at_rest::{self, Rest};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use tc::net::{self, ClientConfig, MAX_BYTES, Message, ServerConfig};

static CHANNEL: OnceLock<ToClient<Frame>> = OnceLock::new();
static CLIENT_CONFIG: OnceLock<Mutex<ClientConfig>> = OnceLock::new();

/// The bytes of one message. They are decoded in `register`'s handler and not here, so that a message we refuse is
/// ignored, as in the original.
struct Frame(Vec<u8>);

impl PayloadCodec for Frame {
    fn encode(&self, out: &mut PayloadWriter) {
        out.bytes(&self.0, MAX_BYTES);
    }

    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        input.bytes(MAX_BYTES).map(|bytes| Self(bytes.to_vec()))
    }

    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        payload_schema_leaf("thaumrust_3:message/1")
    }
}

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel =
        view.play_to_client_typed::<Frame>(PayloadId("thaumrust_3:message".into()), |frame, cx| {
            let host = cx.client_host().map_err(|error| format!("{error:?}"))?;
            match Message::decode(&frame.0) {
                Ok(message) => receive(host, message),
                Err(_) => log::warn!("ignored a broken message of {} bytes", frame.0.len()),
            }
            Ok(())
        });
    let _ = CHANNEL.set(channel);
}

/// The client's handlers, on its main thread.
fn receive(host: &mut dyn ClientHost, message: Message) {
    match message {
        Message::ServerConfig(server) => client(host).connect(server),
        Message::ResearchFinished(key) => super::blocks::research_popup::finished(host, &key),
        node @ (Message::AuraNode { .. } | Message::AuraNodeGone { .. }) => {
            super::aura_sync::receive(host, &node);
        }
        Message::AuraTransfer { from, to } => super::aura_render::transfer(host, from, to),
        effect @ (Message::Sparkle { .. }
        | Message::Bubbles { .. }
        | Message::WispZap { .. }
        | Message::FurnaceSparks { .. }) => {
            super::net_effects::receive(host, &effect);
        }
        Message::BoreDig { at, dig } => super::blocks::render_arcane_bore::aimed(at, dig),
        Message::BoreDug { at, dig } => super::blocks::arcane_bore_dig::dug(host, at, dig),
        Message::ItemAspects { part, last, bytes } => {
            super::aspect_table::receive(part, last, &bytes);
        }
        Message::CoreAspect {
            at,
            face,
            aspect,
            amount,
        } => {
            super::items::tools::shown(at, face, aspect, amount);
        }
        Message::ThrownRests {
            entity,
            since,
            at,
            turn,
        } => at_rest::told(host, entity, Some(Rest { since, at, turn })),
        Message::ThrownLoose { entity } => at_rest::told(host, entity, None),
        other => log::debug!("no handler for {other:?}"),
    }
}

pub fn to_player(host: &mut dyn ServerHost, player: PlayerRef, message: &Message) {
    if let Some(frame) = frame(message) {
        send(host, player, &frame);
    }
}

/// Sends to the players of `level` within `range` blocks of `from`. For what a player did, `from` is that player's
/// position and not the block's.
pub fn to_near(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: [f64; 3],
    range: f64,
    message: &Message,
) {
    let Some(frame) = frame(message) else {
        return;
    };
    // Not `ToClient::send_near`: it leaves out a player at exactly `range`.
    for player in level.online_players(&*host).unwrap_or_default() {
        let at = player.entity().position(&*host);
        if at.is_some_and(|at| net::receives(from, at, range)) {
            send(host, player, &frame);
        }
    }
}

fn frame(message: &Message) -> Option<Frame> {
    let bytes = message.encode();
    if bytes.is_err() {
        log::warn!("a message is too long to send");
    }
    bytes.ok().map(Frame)
}

fn send(host: &mut dyn ServerHost, player: PlayerRef, frame: &Frame) {
    if let Some(channel) = CHANNEL.get()
        && let Err(error) = channel.send(host, player, frame)
    {
        log::warn!("a message was not sent: {error:?}");
    }
}

/// Tells a player who joined the server's config.
pub fn logged_in(host: &mut dyn ServerHost, event: &PlayerLoggedInEvent<'_>) {
    if let Some(player) = host.player(event.player) {
        let config = ServerConfig::from(config::current(host.config_files()));
        to_player(host, player, &Message::ServerConfig(config));
    }
}

/// Tells every player the server's config, after a command changed it.
pub fn config_changed(host: &mut dyn ServerHost) {
    let config = ServerConfig::from(config::current(host.config_files()));
    if let (Some(channel), Some(frame)) = (CHANNEL.get(), frame(&Message::ServerConfig(config)))
        && let Err(error) = channel.send_to_all(host, &frame)
    {
        log::warn!("the config was not sent: {error:?}");
    }
}

/// The client left: its own config counts again.
pub fn logged_out(host: &dyn ClientHost) {
    client(host).disconnect();
}

/// The options the server decides, as the client must use them now. Server code reads `config::current`.
pub fn client_config(host: &dyn ClientHost) -> ServerConfig {
    client(host).current()
}

/// The same options for a hook that runs on either side.
pub fn config_on(host: &dyn Host, side: LogicalSide) -> ServerConfig {
    match side {
        LogicalSide::Client => client(host).current(),
        LogicalSide::Server => ServerConfig::from(config::current(host.config_files())),
    }
}

fn client(host: &dyn Host) -> MutexGuard<'static, ClientConfig> {
    let config = CLIENT_CONFIG.get_or_init(|| {
        let own = ServerConfig::from(config::current(host.config_files()));
        Mutex::new(ClientConfig::new(own))
    });
    config.lock().unwrap_or_else(PoisonError::into_inner)
}
