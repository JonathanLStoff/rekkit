use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSION: u32 = 1;
pub const BAUBLE_SLOTS: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Warp {
    pub permanent: i32,
    pub normal: i32,
    pub temporary: i32,
    pub counter: i32,
    pub stages: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Knowledge {
    pub version: u32,
    pub discovered: BTreeSet<String>,
    pub pools: BTreeMap<String, i32>,
    pub scans: BTreeSet<String>,
    pub research: BTreeSet<String>,
    pub warp: Warp,
    pub baubles: [Option<String>; BAUBLE_SLOTS],
}

impl Default for Knowledge {
    fn default() -> Self {
        Self {
            version: VERSION,
            discovered: BTreeSet::new(),
            pools: BTreeMap::new(),
            scans: BTreeSet::new(),
            research: BTreeSet::new(),
            warp: Warp::default(),
            baubles: Default::default(),
        }
    }
}
