use mod_api::BlockUpdateFlags;
use xl::trees::{self, Autumn, Axis, Cell, Corner, Dice, Face, Piece, Plan, Pos, View};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Fir,
    HugeFir,
    Redwood,
    Acacia,
    Autumn(Autumn),
    BigAutumn(Autumn),
    Swamp,
    LegendOak,
}

pub struct Spec {
    pub block: &'static str,
    pub props: Vec<(&'static str, &'static str)>,
}

pub const BLOCKS: &[&str] = &[
    "rustybiomes_xl:fir_log",
    "rustybiomes_xl:acacia_log",
    "rustybiomes_xl:fir_quarter_log",
    "rustybiomes_xl:redwood_quarter_log",
    "rustybiomes_xl:oak_quarter_log",
    "rustybiomes_xl:fir_leaves",
    "rustybiomes_xl:redwood_leaves",
    "rustybiomes_xl:acacia_leaves",
    "rustybiomes_xl:brown_autumn_leaves",
    "rustybiomes_xl:orange_autumn_leaves",
    "rustybiomes_xl:purple_autumn_leaves",
    "rustybiomes_xl:yellow_autumn_leaves",
    "rustybiomes_xl:autumn_shrub",
    "rustybiomes_xl:hydrangea",
    "rustybiomes_xl:buttercup",
    "rustybiomes_xl:purple_flower",
    "rustybiomes_xl:tiny_cactus",
    "rustybiomes_xl:root",
    "rustybiomes_xl:toadstool",
    "rustybiomes_xl:calla_lily",
    "rustybiomes_xl:leaf_pile",
    "rustybiomes_xl:cat_tail",
    "rustybiomes_xl:quicksand",
    "rustybiomes_xl:cracked_sand",
    "minecraft:oak_log",
    "minecraft:birch_log",
    "minecraft:oak_leaves",
    "minecraft:vine",
    "minecraft:dirt",
    "minecraft:grass_block",
    "minecraft:stone",
    "minecraft:red_sand",
    "minecraft:red_sandstone",
    "minecraft:short_grass",
    "minecraft:sand",
    "minecraft:snow_block",
    "minecraft:ice",
    "minecraft:air",
];

pub fn flags() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

pub fn kind_named(name: &str) -> Option<Kind> {
    Some(match name {
        "fir" => Kind::Fir,
        "huge_fir" => Kind::HugeFir,
        "redwood" => Kind::Redwood,
        "acacia" => Kind::Acacia,
        "brown_autumn" => Kind::Autumn(Autumn::Brown),
        "orange_autumn" => Kind::Autumn(Autumn::Orange),
        "purple_autumn" => Kind::Autumn(Autumn::Purple),
        "yellow_autumn" => Kind::Autumn(Autumn::Yellow),
        "brown_autumn_big" => Kind::BigAutumn(Autumn::Brown),
        "orange_autumn_big" => Kind::BigAutumn(Autumn::Orange),
        "purple_autumn_big" => Kind::BigAutumn(Autumn::Purple),
        "yellow_autumn_big" => Kind::BigAutumn(Autumn::Yellow),
        "swamp" => Kind::Swamp,
        "legend_oak" => Kind::LegendOak,
        _ => return None,
    })
}

pub fn plan_kind(kind: Kind, view: &dyn View, dice: &mut dyn Dice, base: Pos) -> Option<Plan> {
    match kind {
        Kind::Fir => trees::fir::small(view, dice, base),
        Kind::HugeFir => trees::fir::huge(view, dice, base),
        Kind::Redwood => trees::redwood::grow(view, dice, base),
        Kind::Acacia => trees::acacia::grow(view, dice, base),
        Kind::Autumn(_) => trees::autumn::small(view, dice, base),
        Kind::BigAutumn(_) => trees::autumn::big(view, dice, base),
        Kind::Swamp => trees::swamp::grow(view, dice, base),
        Kind::LegendOak => trees::legend_oak::grow(view, dice, base),
    }
}

const SOIL: &[&str] = &[
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:farmland",
    "minecraft:mud",
    "minecraft:rooted_dirt",
];

const NATURAL: &[&str] = &[
    "minecraft:stone",
    "minecraft:dirt",
    "minecraft:grass_block",
    "minecraft:sand",
    "minecraft:gravel",
    "minecraft:snow_block",
    "minecraft:red_sand",
    "minecraft:red_sandstone",
];

const PLANTS: &[&str] = &[
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:dead_bush",
    "minecraft:vine",
    "minecraft:snow",
    "minecraft:dandelion",
    "minecraft:poppy",
    "minecraft:cornflower",
    "minecraft:oxeye_daisy",
    "minecraft:azure_bluet",
    "minecraft:allium",
    "minecraft:lily_of_the_valley",
    "minecraft:blue_orchid",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
];

const MOD_PLANTS: &[&str] = &[
    "buttercup",
    "hydrangea",
    "calla_lily",
    "toadstool",
    "root",
    "leaf_pile",
    "autumn_shrub",
    "cat_tail",
    "purple_flower",
];

pub fn classify(name: &str) -> Cell {
    if matches!(
        name,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    ) {
        Cell::Air
    } else if name.ends_with("leaves") {
        Cell::Leaves
    } else if name.ends_with("_log") || name.ends_with("_stem") {
        Cell::Log
    } else if name == "minecraft:water" {
        Cell::Water
    } else if SOIL.contains(&name) {
        Cell::Soil
    } else if is_plant(name) {
        Cell::Plant
    } else {
        Cell::Solid
    }
}

fn is_plant(name: &str) -> bool {
    PLANTS.contains(&name)
        || name.ends_with("_sapling")
        || name.ends_with("_tulip")
        || name
            .strip_prefix("rustybiomes_xl:")
            .is_some_and(|short| MOD_PLANTS.contains(&short))
}

pub fn is_natural(name: &str) -> bool {
    NATURAL.contains(&name)
}

pub fn spec(kind: Kind, piece: Piece) -> Spec {
    match piece {
        Piece::Log(axis) => Spec {
            block: log_block(kind),
            props: vec![("axis", axis_name(axis))],
        },
        Piece::Quarter(corner, axis) => Spec {
            block: quarter_block(kind),
            props: vec![("corner", corner_name(corner)), ("axis", axis_name(axis))],
        },
        Piece::Leaves => Spec {
            block: leaves_block(kind),
            props: vec![("persistent", "false")],
        },
        Piece::Vine(face) => Spec {
            block: "minecraft:vine",
            props: vec![(face_name(face), "true")],
        },
        Piece::Soil => Spec {
            block: "minecraft:dirt",
            props: Vec::new(),
        },
    }
}

fn log_block(kind: Kind) -> &'static str {
    match kind {
        Kind::Fir | Kind::HugeFir => "rustybiomes_xl:fir_log",
        Kind::Acacia => "rustybiomes_xl:acacia_log",
        Kind::Autumn(_) | Kind::BigAutumn(_) => "minecraft:birch_log",
        _ => "minecraft:oak_log",
    }
}

fn quarter_block(kind: Kind) -> &'static str {
    match kind {
        Kind::Fir | Kind::HugeFir => "rustybiomes_xl:fir_quarter_log",
        Kind::Redwood => "rustybiomes_xl:redwood_quarter_log",
        _ => "rustybiomes_xl:oak_quarter_log",
    }
}

fn leaves_block(kind: Kind) -> &'static str {
    match kind {
        Kind::Fir | Kind::HugeFir => "rustybiomes_xl:fir_leaves",
        Kind::Redwood => "rustybiomes_xl:redwood_leaves",
        Kind::Acacia => "rustybiomes_xl:acacia_leaves",
        Kind::Autumn(colour) | Kind::BigAutumn(colour) => autumn_leaves(colour),
        Kind::Swamp | Kind::LegendOak => "minecraft:oak_leaves",
    }
}

fn autumn_leaves(colour: Autumn) -> &'static str {
    match colour {
        Autumn::Brown => "rustybiomes_xl:brown_autumn_leaves",
        Autumn::Orange => "rustybiomes_xl:orange_autumn_leaves",
        Autumn::Purple => "rustybiomes_xl:purple_autumn_leaves",
        Autumn::Yellow => "rustybiomes_xl:yellow_autumn_leaves",
    }
}

fn axis_name(axis: Axis) -> &'static str {
    match axis {
        Axis::X => "x",
        Axis::Y => "y",
        Axis::Z => "z",
    }
}

fn corner_name(corner: Corner) -> &'static str {
    match corner {
        Corner::NorthWest => "nw",
        Corner::NorthEast => "ne",
        Corner::SouthWest => "sw",
        Corner::SouthEast => "se",
    }
}

fn face_name(face: Face) -> &'static str {
    match face {
        Face::North => "north",
        Face::South => "south",
        Face::West => "west",
        Face::East => "east",
    }
}
