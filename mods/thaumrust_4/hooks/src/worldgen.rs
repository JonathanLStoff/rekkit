use mod_api::*;
use std::cell::RefCell;
use tc::trees::{self, Cell, Dice, Piece, Pos, Tree, View};

pub const WOODS: [&str; 2] = ["greatwood", "silverwood"];

pub fn wood_name(name: &str) -> Option<&'static str> {
    WOODS.iter().copied().find(|wood| *wood == name)
}

pub fn classify(name: &str) -> Cell {
    if name == "minecraft:air" || name == "minecraft:cave_air" {
        Cell::Air
    } else if name.contains("leaves") {
        Cell::Leaves
    } else if name.contains("log") || name.contains("wood") {
        Cell::Log
    } else if name == "minecraft:water" {
        Cell::Water
    } else if name.ends_with("dirt")
        || name.ends_with("grass_block")
        || name.ends_with("podzol")
        || name.ends_with("mud")
    {
        Cell::Soil
    } else if name.contains("grass")
        || name.contains("flower")
        || name.contains("fern")
        || name.contains("sapling")
        || name.contains("mushroom")
    {
        Cell::Plant
    } else {
        Cell::Solid
    }
}

pub const BLOCKS: [&str; 5] = [
    "thaumrust_4:greatwood_log",
    "thaumrust_4:greatwood_leaves",
    "thaumrust_4:silverwood_log",
    "thaumrust_4:silverwood_leaves",
    "thaumrust_4:silverwood_knot",
];

pub fn block_name(wood: &str, piece: Piece) -> &'static str {
    match (wood, piece) {
        ("silverwood", Piece::NodeLog) => "thaumrust_4:silverwood_knot",
        ("silverwood", Piece::Log(_)) => "thaumrust_4:silverwood_log",
        ("silverwood", Piece::Leaves(_)) => "thaumrust_4:silverwood_leaves",
        (_, Piece::Leaves(_)) => "thaumrust_4:greatwood_leaves",
        _ => "thaumrust_4:greatwood_log",
    }
}

pub fn props(piece: Piece) -> &'static [(&'static str, &'static str)] {
    match piece {
        Piece::Log(turn) if turn & 12 == 4 => &[("axis", "x")],
        Piece::Log(turn) if turn & 12 == 8 => &[("axis", "z")],
        Piece::Log(_) | Piece::NodeLog => &[("axis", "y")],
        Piece::Leaves(_) => &[("persistent", "false"), ("distance", "1")],
    }
}

pub fn plan_tree(wood: &str, view: &dyn View, dice: &mut dyn Dice) -> Option<Tree> {
    if wood == "silverwood" {
        trees::silverwood(view, dice, 7, 4)
    } else {
        trees::greatwood(view, dice)
    }
}

struct Probe<'a> {
    context: RefCell<&'a mut dyn FeatureContext>,
    origin: Pos,
}

impl View for Probe<'_> {
    fn cell(&self, offset: Pos) -> Cell {
        let at = [
            self.origin[0] + offset[0],
            self.origin[1] + offset[1],
            self.origin[2] + offset[2],
        ];
        let mut context = self.context.borrow_mut();
        match context.block(at) {
            None => Cell::Outside,
            Some(state) if context.is_air(state) => Cell::Air,
            Some(state) => context
                .metadata()
                .name(state.block())
                .map_or(Cell::Solid, classify),
        }
    }
}

struct Dicer<'p, 'a>(&'p Probe<'a>);

impl Dice for Dicer<'_, '_> {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        let bound = i32::try_from(bound).unwrap_or(i32::MAX);
        let roll = self.0.context.borrow_mut().random().next_int_bound(bound);
        u32::try_from(roll).unwrap_or(0)
    }
}

pub struct TreeFeature {
    keys: Vec<(&'static str, BlockKey)>,
}

impl FeatureType for TreeFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let wood = match context.config().get("wood") {
            Some(DatapackValue::Text(text)) => wood_name(text),
            _ => None,
        };
        let Some(wood) = wood else {
            return Ok(false);
        };
        let tree = {
            let probe = Probe {
                context: RefCell::new(context),
                origin,
            };
            let mut dice = Dicer(&probe);
            plan_tree(wood, &probe, &mut dice)
        };
        let Some(tree) = tree else {
            return Ok(false);
        };
        let placed: Vec<([i32; 3], BlockKey, Piece)> = tree
            .iter()
            .filter_map(|(offset, piece)| {
                let key = self
                    .keys
                    .iter()
                    .find(|(known, _)| *known == block_name(wood, *piece))?
                    .1;
                Some((
                    [
                        origin[0] + offset[0],
                        origin[1] + offset[1],
                        origin[2] + offset[2],
                    ],
                    key,
                    *piece,
                ))
            })
            .collect();
        if !placed
            .iter()
            .all(|(at, _, _)| context.ensure_can_write(*at))
        {
            return Ok(false);
        }
        for (at, key, piece) in placed {
            let state = context.state_with(key, props(piece));
            context.set_block(
                at,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
        Ok(true)
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let keys = BLOCKS
        .iter()
        .map(|name| (*name, registrar.block_key(name)))
        .collect();
    registrar.register_feature_type(
        "tree",
        vec![DatapackField::required(
            "wood",
            DatapackFieldKind::Text { max_len: 32 },
        )],
        TreeFeature { keys },
    );
}
