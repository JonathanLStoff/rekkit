pub mod block;
pub mod build;
pub mod stats;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolKind {
    pub id: &'static str,
    pub parts: &'static [&'static str],
    pub base_damage: u32,
    pub area: [u8; 2],
}

pub const TOOLS: &[ToolKind] = &[
    ToolKind {
        id: "pickaxe",
        parts: &["pickaxe_head", "rod", "binding"],
        base_damage: 1,
        area: [0, 0],
    },
    ToolKind {
        id: "shovel",
        parts: &["shovel_head", "rod"],
        base_damage: 2,
        area: [0, 0],
    },
    ToolKind {
        id: "hatchet",
        parts: &["axe_head", "rod"],
        base_damage: 3,
        area: [0, 0],
    },
    ToolKind {
        id: "mattock",
        parts: &["axe_head", "rod", "shovel_head"],
        base_damage: 3,
        area: [0, 0],
    },
    ToolKind {
        id: "broadsword",
        parts: &["sword_blade", "rod", "large_guard"],
        base_damage: 4,
        area: [0, 0],
    },
    ToolKind {
        id: "longsword",
        parts: &["sword_blade", "rod", "medium_guard"],
        base_damage: 4,
        area: [0, 0],
    },
    ToolKind {
        id: "rapier",
        parts: &["sword_blade", "rod", "crossbar"],
        base_damage: 2,
        area: [0, 0],
    },
    ToolKind {
        id: "dagger",
        parts: &["knife_blade", "rod", "crossbar"],
        base_damage: 1,
        area: [0, 0],
    },
    ToolKind {
        id: "cutlass",
        parts: &["sword_blade", "rod", "full_guard"],
        base_damage: 4,
        area: [0, 0],
    },
    ToolKind {
        id: "frypan",
        parts: &["frying_pan_head", "rod"],
        base_damage: 2,
        area: [0, 0],
    },
    ToolKind {
        id: "battlesign",
        parts: &["battlesign_head", "rod"],
        base_damage: 1,
        area: [0, 0],
    },
    ToolKind {
        id: "chisel",
        parts: &["chisel_head", "rod"],
        base_damage: 0,
        area: [0, 0],
    },
    ToolKind {
        id: "scythe",
        parts: &["scythe_blade", "large_rod", "tough_binding", "large_rod"],
        base_damage: 4,
        area: [0, 0],
    },
    ToolKind {
        id: "lumber_axe",
        parts: &[
            "broad_axe_head",
            "large_rod",
            "large_plate",
            "tough_binding",
        ],
        base_damage: 0,
        area: [1, 1],
    },
    ToolKind {
        id: "cleaver",
        parts: &["large_blade", "large_rod", "large_plate", "large_rod"],
        base_damage: 5,
        area: [0, 0],
    },
    ToolKind {
        id: "excavator",
        parts: &[
            "excavator_head",
            "large_rod",
            "large_plate",
            "tough_binding",
        ],
        base_damage: 2,
        area: [1, 0],
    },
    ToolKind {
        id: "hammer",
        parts: &["hammer_head", "large_rod", "large_plate", "large_plate"],
        base_damage: 2,
        area: [1, 0],
    },
    ToolKind {
        id: "battleaxe",
        parts: &[
            "broad_axe_head",
            "large_rod",
            "broad_axe_head",
            "tough_binding",
        ],
        base_damage: 4,
        area: [1, 1],
    },
];

pub fn find(id: &str) -> Option<&'static ToolKind> {
    TOOLS.iter().find(|tool| tool.id == id)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tool {
    pub kind: String,
    pub materials: Vec<String>,
    pub modifiers: Vec<(String, u32)>,
    #[serde(default)]
    pub luck_level: u8,
    pub free_modifiers: u8,
    pub damage: u32,
    pub broken: bool,
    pub repairs: u32,
    pub name: Option<String>,
}
