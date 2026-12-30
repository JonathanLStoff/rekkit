//! The remote sensor's state: its cards, channel, probe and name, and how they are saved.
//!
//! The two stacks themselves are the engine's; the hooks report every change with [`Sensor::sync`].

use crate::cards::{card, Card, Kind, SENSOR_MODULE_SLOT, SENSOR_TRANSMITTER_SLOT};
use crate::modules;
use crate::{owner_from, saved_channel, CHANNEL_KEY, NONE, OWNER_KEY};

/// The block's id.
pub const SENSOR_ID: &str = "ccsensors:remote_sensor";

pub const PROBE_KEY: &str = "probe";
pub const NAME_KEY: &str = "name";
pub const MODULE_KEY: &str = "module";

/// The longest name the screen's box takes, in characters.
pub const NAME_LIMIT: usize = 16;
const DEFAULT_NAME: &str = "Sensor";

/// Whether the item may go in `slot`: the one rule for the screen, pipes and hoppers.
///
/// `enabled` says whether a module, 1 to 11, has its mod here.
pub fn accepts(slot: usize, item_id: &str, enabled: impl Fn(u8) -> bool) -> bool {
    match (slot, card(item_id).map(|card| card.kind)) {
        (SENSOR_MODULE_SLOT, Some(Kind::Sensor(module))) => module > 0 && enabled(module),
        (SENSOR_TRANSMITTER_SLOT, Some(Kind::Transmitter(channel))) => channel > 0,
        _ => false,
    }
}

/// Where a module looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aim {
    /// As it was set; only the look itself clamps it.
    pub range: i32,
    /// The chosen target as `name,x,y,z`.
    pub target: Option<String>,
}

/// One aim for each module number, shared by every sensor with that card and never saved.
/// The hooks hold one for the server.
#[derive(Clone, Debug)]
pub struct Aims([Aim; 12]);

impl Default for Aims {
    fn default() -> Self {
        Self(std::array::from_fn(|number| Aim {
            range: u8::try_from(number)
                .ok()
                .and_then(modules::module)
                .map_or(0, |module| module.range),
            target: None,
        }))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sensor {
    module: i32,
    channel: Option<u8>,
    probe: i32,
    name: String,
    /// Who placed it.
    pub owner: Option<String>,
}

impl Default for Sensor {
    fn default() -> Self {
        Self {
            module: 0,
            channel: None,
            probe: 0,
            name: DEFAULT_NAME.to_owned(),
            owner: None,
        }
    }
}

impl Sensor {
    /// The module card's number: 0 on a new sensor, -1 once a card was taken out.
    pub fn module(&self) -> i32 {
        self.module
    }

    /// The channel it belongs to; join it again after a load.
    pub fn channel(&self) -> Option<u8> {
        self.channel
    }

    /// The chosen probe's index, -1 once the module card was taken out.
    pub fn probe(&self) -> i32 {
        self.probe
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value of the block's `module` state.
    pub fn module_state(&self) -> String {
        self.module.max(0).to_string()
    }

    /// The value of the block's `channel` state.
    pub fn channel_state(&self) -> String {
        self.channel.unwrap_or(0).to_string()
    }

    /// Takes over what the slots hold now, however it got there. A new module starts at probe 0.
    /// True when something changed: then save, set the block states and move to [`Self::channel`].
    pub fn sync(&mut self, module: Option<&Card>, transmitter: Option<&Card>) -> bool {
        let before = (self.module, self.channel);
        match module.map(|card| card.kind) {
            Some(Kind::Sensor(number)) if number > 0 => {
                if self.module != i32::from(number) {
                    self.module = i32::from(number);
                    self.probe = 0;
                }
            }
            _ if self.module > 0 => {
                self.module = NONE;
                self.probe = NONE;
            }
            _ => {}
        }
        self.channel = match transmitter.map(|card| card.kind) {
            Some(Kind::Transmitter(channel)) if channel > 0 => Some(channel),
            _ => None,
        };
        before != (self.module, self.channel)
    }

    /// Chooses a probe by its index among the module's `count`. False when there is no such probe.
    pub fn choose_probe(&mut self, index: usize, count: usize) -> bool {
        match i32::try_from(index) {
            Ok(probe) if self.module > 0 && index < count => {
                self.probe = probe;
                true
            }
            _ => false,
        }
    }

    /// Chooses a probe by name, ignoring case. False for a name the module lacks.
    pub fn choose_probe_named(&mut self, name: &str, probes: &[&str]) -> bool {
        probes
            .iter()
            .position(|probe| probe.eq_ignore_ascii_case(name))
            .is_some_and(|index| self.choose_probe(index, probes.len()))
    }

    /// Takes the name typed in the screen, trimmed. False, and no change, when nothing is left or
    /// it is longer than the box allows.
    pub fn rename(&mut self, typed: &str) -> bool {
        let typed = typed.trim();
        let fits = (1..=NAME_LIMIT).contains(&typed.chars().count());
        if fits {
            self.name = typed.to_owned();
        }
        fits
    }

    /// The range and target this sensor uses; `None` without a module card.
    ///
    /// The one place that decides who shares them (spec Q4): the original keeps them on the module.
    pub fn aim<'a>(&'a mut self, shared: &'a mut Aims) -> Option<&'a mut Aim> {
        match usize::try_from(self.module) {
            Ok(module) if module > 0 => shared.0.get_mut(module),
            _ => None,
        }
    }

    /// Reads the saved values; a missing or broken one gets a new sensor's.
    pub fn load(int: impl Fn(&str) -> Option<i32>, text: impl Fn(&str) -> Option<String>) -> Self {
        let module = int(MODULE_KEY)
            .filter(|module| (NONE..=11).contains(module))
            .unwrap_or(0);
        let mut sensor = Self {
            module,
            channel: saved_channel(int(CHANNEL_KEY)),
            probe: match module {
                NONE => NONE,
                0 => 0,
                _ => int(PROBE_KEY).unwrap_or(0).max(0),
            },
            owner: owner_from(text(OWNER_KEY)),
            ..Self::default()
        };
        if let Some(name) = text(NAME_KEY) {
            sensor.rename(&name);
        }
        sensor
    }

    /// The whole numbers to save, by key.
    pub fn ints(&self) -> [(&'static str, i32); 3] {
        [
            (MODULE_KEY, self.module),
            (CHANNEL_KEY, self.channel.map_or(NONE, i32::from)),
            (PROBE_KEY, self.probe),
        ]
    }

    /// The texts to save, by key. No owner is an empty text.
    pub fn texts(&self) -> [(&'static str, &str); 2] {
        [
            (NAME_KEY, &self.name),
            (OWNER_KEY, self.owner.as_deref().unwrap_or_default()),
        ]
    }
}
