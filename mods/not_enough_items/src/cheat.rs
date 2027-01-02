//! Cheat modes, the features the server gates, who may use them, and the magnet's numbers
//! (`NEIClientConfig.isActionPermissableInMode:692-713`, `NEIServerConfig.authenticatePacket:223-261`,
//! `ServerHandler.updateMagneticPlayer:61-118`).

use crate::config::{Options, ServerConfig};

/// The three cheat modes (`options.cheatmode`, NEIClientConfig.java:72-76).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Nothing acts on items.
    Recipe,
    /// Only the features in `options.utility actions`.
    Utility,
    /// Every feature the server allows.
    Cheat,
}

impl Mode {
    pub fn from_index(index: u8) -> Self {
        match index {
            0 => Mode::Recipe,
            1 => Mode::Utility,
            _ => Mode::Cheat,
        }
    }

    /// Recipe -> Utility -> Cheat -> Recipe (`cycleCheatMode`, NEIClientConfig.java:370-373).
    pub fn next(self) -> Self {
        match self {
            Mode::Recipe => Mode::Utility,
            Mode::Utility => Mode::Cheat,
            Mode::Cheat => Mode::Recipe,
        }
    }
}

/// The mode in force: a lock (`options.lockmode`, 0 to 2) wins over the chosen mode (`checkCheatMode`, :375-379).
pub fn effective_mode(options: &Options) -> Mode {
    match options.lock_mode {
        0..=2 => Mode::from_index(options.lock_mode as u8),
        _ => Mode::from_index(options.cheat_mode),
    }
}

/// A server-gated feature. Its `key` is the name in the server file's `permissions`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    /// Give a stack (packet 1).
    Item,
    /// Delete held and delete all (packet 4).
    Delete,
    /// Magnet on or off (packet 6).
    Magnet,
    /// Time of day (packet 7).
    Time,
    /// Heal (packet 8).
    Heal,
    /// Rain (packet 9).
    Rain,
    /// Game mode, and the creative inventory (packets 13, 14, 23).
    Creative,
    /// Save and load the seven states (packet 5 and 11 in the original).
    SaveState,
    /// Change the held item's enchantments (packets 21 and 22).
    Enchant,
}

impl Feature {
    pub const ALL: [Feature; 9] = [
        Feature::Item,
        Feature::Delete,
        Feature::Magnet,
        Feature::Time,
        Feature::Heal,
        Feature::Rain,
        Feature::Creative,
        Feature::SaveState,
        Feature::Enchant,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Feature::Item => "item",
            Feature::Delete => "delete",
            Feature::Magnet => "magnet",
            Feature::Time => "time",
            Feature::Heal => "heal",
            Feature::Rain => "rain",
            Feature::Creative => "creative",
            Feature::SaveState => "save-state",
            Feature::Enchant => "enchant",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|feature| feature.key() == key)
    }
}

/// Whether a utility button of `feature` shows in `mode` (before the server's answer).
pub fn shows(options: &Options, mode: Mode, feature: Feature) -> bool {
    match mode {
        Mode::Recipe => false,
        Mode::Utility => options
            .utility_actions
            .iter()
            .any(|name| name == feature.key()),
        Mode::Cheat => true,
    }
}

/// Who is asking: a player by name, with the operator flag, or the console.
pub struct Sender<'a> {
    pub name: &'a str,
    pub op: bool,
    pub console: bool,
}

/// Whether the permission list for a feature lets `sender` act.
pub fn allows(entries: &[String], sender: &Sender) -> bool {
    entries
        .iter()
        .any(|entry| match entry.to_ascii_uppercase().as_str() {
            "ALL" => true,
            "OP" => sender.op,
            "CONSOLE" => sender.console,
            "NONE" => false,
            _ => entry.eq_ignore_ascii_case(sender.name),
        })
}

/// The features `sender` may use, by the server's file (sent to the client at login).
pub fn granted(server: &ServerConfig, sender: &Sender) -> Vec<Feature> {
    Feature::ALL
        .into_iter()
        .filter(|feature| allows(&server.entries(feature.key()), sender))
        .collect()
}

/// Magnet numbers: reach sideways and up or down, the pull per tick, the speed cap, and the pickup reach.
pub const MAGNET_REACH: [f64; 2] = [16.0, 8.0];
pub const MAGNET_PULL: [f64; 2] = [0.05, 0.07];
pub const MAGNET_SPEED_CAP: f64 = 0.5;
pub const MAGNET_PICKUP: f64 = 1.0;

/// The item's velocity after one magnet tick toward `player`, or None when it is out of reach.
pub fn magnet_velocity(player: [f64; 3], item: [f64; 3], velocity: [f64; 3]) -> Option<[f64; 3]> {
    let delta = [
        player[0] - item[0],
        player[1] - item[1],
        player[2] - item[2],
    ];
    let sideways = delta[0].hypot(delta[2]);
    if sideways > MAGNET_REACH[0] || delta[1].abs() > MAGNET_REACH[1] {
        return None;
    }
    let pull = [MAGNET_PULL[0], MAGNET_PULL[1], MAGNET_PULL[0]];
    let mut next = velocity;
    for axis in [0, 1, 2] {
        let step = if delta[axis] >= 0.0 {
            pull[axis]
        } else {
            -pull[axis]
        };
        next[axis] = (next[axis] + step).clamp(-MAGNET_SPEED_CAP, MAGNET_SPEED_CAP);
    }
    Some(next)
}

/// Seven save states (`NEIClientConfig.statesSaved`, :32).
pub const STATES: u8 = 7;
