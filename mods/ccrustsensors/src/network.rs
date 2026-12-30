use crate::CHANNELS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sensor,

    Controller,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub dimension: String,
    pub place: [i32; 3],
}

#[derive(Clone, Debug)]
struct Entry {
    channel: u8,
    kind: Kind,
    spot: Spot,
    loaded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    pub channel: u8,
    pub controllers: usize,
    pub sensors: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Network(Vec<Entry>);

impl Network {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn join(&mut self, kind: Kind, spot: &Spot, channel: Option<u8>) {
        if let Some(entry) = self.entry(kind, spot) {
            if Some(entry.channel) == channel {
                entry.loaded = true;
                return;
            }
        }
        self.leave(kind, spot);
        if let Some(channel) = channel {
            self.0.push(Entry {
                channel,
                kind,
                spot: spot.clone(),
                loaded: true,
            });
        }
    }

    pub fn leave(&mut self, kind: Kind, spot: &Spot) {
        self.0
            .retain(|entry| entry.kind != kind || entry.spot != *spot);
    }

    pub fn unload(&mut self, kind: Kind, spot: &Spot) {
        if let Some(entry) = self.entry(kind, spot) {
            entry.loaded = false;
        }
    }

    pub fn retain(&mut self, mut keep: impl FnMut(Kind, &Spot) -> bool) {
        self.0.retain(|entry| keep(entry.kind, &entry.spot));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    fn entry(&mut self, kind: Kind, spot: &Spot) -> Option<&mut Entry> {
        self.0
            .iter_mut()
            .find(|entry| entry.kind == kind && entry.spot == *spot)
    }

    pub fn members(&self, channel: u8, kind: Kind) -> impl Iterator<Item = &Spot> {
        self.0
            .iter()
            .filter(move |entry| entry.loaded && entry.channel == channel && entry.kind == kind)
            .map(|entry| &entry.spot)
    }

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

    pub fn free(&self, limit: u8) -> Option<u8> {
        (1..=limit.min(CHANNELS))
            .find(|&channel| self.0.iter().all(|entry| entry.channel != channel))
    }
}
