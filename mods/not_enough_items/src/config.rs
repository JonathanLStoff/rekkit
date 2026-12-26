//! Options and their defaults: the client's `config/NEI.cfg` (`NEIClientConfig.setDefaults`, NEIClientConfig.java:54-150)
//! and the server's permission file (`NEIServerConfig.initDefaults`, NEIServerConfig.java:65-85). Both are JSON text.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The client's options. Keys keep the original's names, so the file reads like `NEI.cfg`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    #[serde(rename = "options.enable")]
    pub enable: bool,
    #[serde(rename = "options.hidden")]
    pub hidden: bool,
    /// 0 Recipe, 1 Utility, 2 Cheat.
    #[serde(rename = "options.cheatmode")]
    pub cheat_mode: u8,
    /// -1 leaves the mode free; 0 to 2 forces that mode and stops the cycle.
    #[serde(rename = "options.lockmode")]
    pub lock_mode: i8,
    /// Buttons shown in Utility mode, by feature key (`delete`, `magnet`, ...).
    #[serde(rename = "options.utility actions")]
    pub utility_actions: Vec<String>,
    #[serde(rename = "options.layout style")]
    pub layout_style: u8,
    #[serde(rename = "options.edge-align buttons")]
    pub edge_align_buttons: bool,
    /// 0 Hidden, 1 Auto, 2 Shown.
    #[serde(rename = "options.show ids")]
    pub show_ids: u8,
    #[serde(rename = "options.searchinventories")]
    pub search_inventories: bool,
    #[serde(rename = "options.inworld tooltips")]
    pub inworld_tooltips: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            enable: true,
            hidden: false,
            cheat_mode: 2,
            lock_mode: -1,
            utility_actions: vec!["delete".into(), "magnet".into()],
            layout_style: 0,
            edge_align_buttons: false,
            show_ids: 1,
            search_inventories: false,
            inworld_tooltips: false,
        }
    }
}

impl Options {
    /// Reads the file text; a file that does not parse gives the defaults.
    pub fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }

    /// The file text `parse` reads back.
    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// The server's permission list per feature: each entry is a player name, `ALL`, `OP`, `NONE` or `CONSOLE`.
/// A feature missing from the file is `OP` (`NEIServerConfig.initDefaults`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub permissions: BTreeMap<String, Vec<String>>,
}

impl ServerConfig {
    /// The entries for `feature` key (`item`, `delete`, `time`, ...).
    pub fn entries(&self, feature: &str) -> Vec<String> {
        self.permissions
            .get(feature)
            .cloned()
            .unwrap_or_else(|| vec!["OP".into()])
    }

    pub fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }
}

/// The client's file name in `config/not_enough_items/`.
pub const CLIENT_FILE: &str = "not_enough_items.json";
/// The server's file name in `config/not_enough_items/`.
pub const SERVER_FILE: &str = "not_enough_items-server.json";
