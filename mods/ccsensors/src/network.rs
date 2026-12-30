//! Who is on which channel. One list for the whole server: channels cross dimensions.
//!
//! The hooks join a block when it loads or its channel changes, take it off when it unloads or
//! goes, and clear the list when the world closes.

use crate::CHANNELS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The channel's clients.
    Sensor,
    /// The channel's providers.
    Controller,
}

/// Where a member stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The dimension's id, `minecraft:overworld`.
    pub dimension: String,
    pub place: [i32; 3],
}

#[derive(Clone, Debug)]
struct Entry {
    channel: u8,
    kind: Kind,
    spot: Spot,
}

/// A channel in use, for the SensorNet screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    pub channel: u8,
    pub controllers: usize,
    pub sensors: usize,
}

/// The loaded members in the order they joined. A channel nobody is on leaves no trace, so the
/// original's Refresh, which crashes while forgetting those, has nothing to do here.
#[derive(Clone, Debug, Default)]
pub struct Network(Vec<Entry>);

impl Network {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Puts the block on `channel`, off its old one first. No channel only takes it off. Joining
    /// the same channel again changes nothing, so it keeps its turn.
    pub fn join(&mut self, kind: Kind, spot: &Spot, channel: Option<u8>) {
        if channel.is_some() && self.channel(kind, spot) == channel {
            return;
        }
        self.leave(kind, spot);
        if let Some(channel) = channel {
            self.0.push(Entry {
                channel,
                kind,
                spot: spot.clone(),
            });
        }
    }

    pub fn leave(&mut self, kind: Kind, spot: &Spot) {
        self.0
            .retain(|entry| entry.kind != kind || entry.spot != *spot);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    fn channel(&self, kind: Kind, spot: &Spot) -> Option<u8> {
        self.0
            .iter()
            .find(|entry| entry.kind == kind && entry.spot == *spot)
            .map(|entry| entry.channel)
    }

    /// The channel's members of one kind, the first joined first.
    pub fn members(&self, channel: u8, kind: Kind) -> impl Iterator<Item = &Spot> {
        self.0
            .iter()
            .filter(move |entry| entry.channel == channel && entry.kind == kind)
            .map(|entry| &entry.spot)
    }

    /// The channels in use, the lowest first.
    pub fn used(&self) -> Vec<Usage> {
        (1..=CHANNELS)
            .map(|channel| Usage {
                channel,
                controllers: self.members(channel, Kind::Controller).count(),
                sensors: self.members(channel, Kind::Sensor).count(),
            })
            .filter(|usage| usage.controllers + usage.sensors > 0)
            .collect()
    }

    /// The lowest channel nobody is on, from 1 to `limit`; `None` when the network is full.
    /// `limit` is the setting `max_channels` (spec Q3); there is no card above `CHANNELS`.
    pub fn free(&self, limit: u8) -> Option<u8> {
        (1..=limit.min(CHANNELS))
            .find(|&channel| self.0.iter().all(|entry| entry.channel != channel))
    }
}
