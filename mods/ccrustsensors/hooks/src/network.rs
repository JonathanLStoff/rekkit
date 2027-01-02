use mod_api::*;
use sensors::network::Network;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{blocks, settings};

static NETWORK: Mutex<Network> = Mutex::new(Network::new());

pub fn network() -> MutexGuard<'static, Network> {
    NETWORK.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn new_channel() -> Option<u8> {
    let channel = network().free(settings::max_channels());
    if channel.is_none() {
        log::info!("no free sensor channel is left");
    }
    channel
}

pub fn server_tick(host: &dyn ServerHost) {
    network().retain(|kind, spot| {
        let block = host
            .level(&spot.dimension)
            .and_then(|level| level.block(host, spot.place));
        block.is_none_or(|block| blocks::is(block, kind))
    });
}

pub fn server_stopped() {
    network().clear();
}
