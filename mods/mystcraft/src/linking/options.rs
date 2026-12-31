use super::permissions::Lists;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkOptions {
    pub dimension: String,
    pub name: String,
    pub pos: [f64; 3],
    pub yaw: f32,
    pub age: Option<usize>,
    pub generate_platform: bool,
    pub intra_linking: bool,
    pub disarm: bool,
    pub maintain_momentum: bool,
    pub op_tp: bool,
    pub lists: Lists,
}

impl Default for LinkOptions {
    fn default() -> Self {
        Self {
            dimension: String::new(),
            name: String::new(),
            pos: [0.0; 3],
            yaw: 0.0,
            age: None,
            generate_platform: true,
            intra_linking: false,
            disarm: false,
            maintain_momentum: false,
            op_tp: false,
            lists: Lists::default(),
        }
    }
}
