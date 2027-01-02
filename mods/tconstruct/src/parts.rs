#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartKind {
    pub id: &'static str,
    pub cost: u32,
    pub durability_type: u8,
}

pub const FULL: u8 = 2;
pub const HANDLE: u8 = 1;

pub const PARTS: &[PartKind] = &[
    PartKind {
        id: "ingot",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "rod",
        cost: 1,
        durability_type: HANDLE,
    },
    PartKind {
        id: "pickaxe_head",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "shovel_head",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "axe_head",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "sword_blade",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "large_guard",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "medium_guard",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "crossbar",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "binding",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "frying_pan_head",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "battlesign_head",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "knife_blade",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "chisel_head",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "large_rod",
        cost: 6,
        durability_type: HANDLE,
    },
    PartKind {
        id: "tough_binding",
        cost: 6,
        durability_type: FULL,
    },
    PartKind {
        id: "large_plate",
        cost: 16,
        durability_type: FULL,
    },
    PartKind {
        id: "broad_axe_head",
        cost: 16,
        durability_type: FULL,
    },
    PartKind {
        id: "scythe_blade",
        cost: 16,
        durability_type: FULL,
    },
    PartKind {
        id: "excavator_head",
        cost: 16,
        durability_type: FULL,
    },
    PartKind {
        id: "large_blade",
        cost: 16,
        durability_type: FULL,
    },
    PartKind {
        id: "hammer_head",
        cost: 16,
        durability_type: FULL,
    },
    PartKind {
        id: "full_guard",
        cost: 6,
        durability_type: FULL,
    },
    PartKind {
        id: "bowstring",
        cost: 6,
        durability_type: FULL,
    },
    PartKind {
        id: "fletching",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "arrowhead",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "bow_limb",
        cost: 6,
        durability_type: HANDLE,
    },
    PartKind {
        id: "arrow_shaft",
        cost: 1,
        durability_type: HANDLE,
    },
    PartKind {
        id: "bolt_head",
        cost: 1,
        durability_type: FULL,
    },
    PartKind {
        id: "crossbow_limb",
        cost: 6,
        durability_type: HANDLE,
    },
    PartKind {
        id: "crossbow_body",
        cost: 6,
        durability_type: HANDLE,
    },
    PartKind {
        id: "shuriken_blade",
        cost: 2,
        durability_type: FULL,
    },
    PartKind {
        id: "javelin_head",
        cost: 2,
        durability_type: FULL,
    },
];

pub fn find(id: &str) -> Option<&'static PartKind> {
    PARTS.iter().find(|part| part.id == id)
}
