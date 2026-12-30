//! The server's one list of who is on which channel; its rules are `sensors::network`.
//!
//! Server side only. A block entity joins when it loads and when its channel changes, and leaves
//! when its chunk unloads or it is removed.

use sensors::network::Network;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::settings;

static NETWORK: Mutex<Network> = Mutex::new(Network::new());

/// The list, locked: copy what you need out of it before you touch the level, since placing or
/// removing a block calls back into `join` and `leave`.
pub fn network() -> MutexGuard<'static, Network> {
    NETWORK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The channel the controller's New button gives; `None` when `max_channels` are in use, which
/// only the log tells.
pub fn new_channel() -> Option<u8> {
    let channel = network().free(settings::max_channels());
    if channel.is_none() {
        log::info!("no free sensor channel is left");
    }
    channel
}

/// The world closed: nothing of it may be listed in the next.
pub fn server_stopped() {
    network().clear();
}
