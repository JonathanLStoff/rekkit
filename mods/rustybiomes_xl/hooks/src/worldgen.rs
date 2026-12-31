use crate::palette::{self, BLOCKS, Kind};
use mod_api::*;
use std::cell::RefCell;
use xl::trees::{self, Dice, Plan, Pos, View};

mod terrain;

#[derive(Clone)]
pub struct Keys(Vec<(&'static str, BlockKey)>);

impl Keys {
    pub fn new(registrar: &mut dyn Registrar) -> Self {
        Self(
            BLOCKS
                .iter()
                .map(|name| (*name, registrar.block_key(name)))
                .collect(),
        )
    }

    fn get(&self, name: &str) -> Option<BlockKey> {
        self.0
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, key)| *key)
    }
}

struct Probe<'a> {
    context: RefCell<&'a mut dyn FeatureContext>,
}

impl View for Probe<'_> {
    fn cell(&self, at: Pos) -> trees::Cell {
        let mut context = self.context.borrow_mut();
        match context.block(at) {
            None => trees::Cell::Outside,
            Some(state) if context.is_air(state) => trees::Cell::Air,
            Some(state) => block_cell(&**context, state),
        }
    }
}

fn block_name(context: &dyn FeatureContext, state: BlockState) -> Option<&str> {
    context.metadata().name(state.block()).ok()
}

fn block_cell(context: &dyn FeatureContext, state: BlockState) -> trees::Cell {
    block_name(context, state).map_or(trees::Cell::Solid, palette::classify)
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

fn config_text(context: &dyn FeatureContext, field: &str) -> Option<String> {
    match context.config().get(field)? {
        DatapackValue::Text(text) => Some(text.clone()),
        _ => None,
    }
}

fn config_int(context: &dyn FeatureContext, field: &str) -> Option<i32> {
    match context.config().get(field)? {
        DatapackValue::Int(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

fn config_key(context: &dyn FeatureContext, keys: &Keys, field: &str) -> Option<BlockKey> {
    config_text(context, field).and_then(|name| keys.get(&name))
}

fn plan_at(context: &mut dyn FeatureContext, kind: Kind, origin: Pos) -> Option<Plan> {
    let probe = Probe {
        context: RefCell::new(context),
    };
    let mut dice = Dicer(&probe);
    palette::plan_kind(kind, &probe, &mut dice, origin)
}

fn commit(context: &mut dyn FeatureContext, keys: &Keys, kind: Kind, plan: &Plan) -> bool {
    if !plan
        .blocks
        .iter()
        .all(|(at, _)| context.ensure_can_write(*at))
    {
        return false;
    }
    for (at, piece) in &plan.blocks {
        let spec = palette::spec(kind, *piece);
        if let Some(key) = keys.get(spec.block) {
            let state = context.state_with(key, &spec.props);
            context.set_block(*at, state, palette::flags());
        }
    }
    true
}

fn offset(context: &mut dyn FeatureContext, reach: i32) -> i32 {
    context.random().next_int_bound(reach * 2 + 1) - reach
}

fn has_water_beside(context: &mut dyn FeatureContext, cell: Pos) -> bool {
    for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        let near = [cell[0] + dx, cell[1], cell[2] + dz];
        let Some(state) = context.block(near) else {
            continue;
        };
        if block_name(&*context, state) == Some("minecraft:water") {
            return true;
        }
    }
    false
}

fn try_patch(context: &mut dyn FeatureContext, at: Pos, block: BlockState, water: bool) -> bool {
    let below = [at[0], at[1] - 1, at[2]];
    let Some(here) = context.block(at) else {
        return false;
    };
    if !context.is_air(here) {
        return false;
    }
    let Some(under) = context.block(below) else {
        return false;
    };
    if context.is_air(under) || !context.ensure_can_write(at) {
        return false;
    }
    if water && !has_water_beside(context, below) {
        return false;
    }
    context.set_block(at, block, palette::flags())
}

pub struct TreeFeature {
    keys: Keys,
}

impl FeatureType for TreeFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(kind) = config_text(context, "kind")
            .as_deref()
            .and_then(palette::kind_named)
        else {
            return Ok(false);
        };
        let Some(plan) = plan_at(context, kind, origin) else {
            return Ok(false);
        };
        Ok(commit(context, &self.keys, kind, &plan))
    }
}

pub struct PatchFeature {
    keys: Keys,
}

impl FeatureType for PatchFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(key) = config_key(context, &self.keys, "block") else {
            return Ok(false);
        };
        let tries = config_int(context, "tries").unwrap_or(0).clamp(0, 256);
        let spread = config_int(context, "spread").unwrap_or(7).clamp(0, 15);
        let vspread = config_int(context, "vspread").unwrap_or(3).clamp(0, 15);
        let water = config_int(context, "beside_water").unwrap_or(0) == 1;
        let block = context.state(key);
        let mut placed = false;
        for _ in 0..tries {
            let at = [
                origin[0] + offset(context, spread),
                origin[1] + offset(context, vspread),
                origin[2] + offset(context, spread),
            ];
            placed |= try_patch(context, at, block, water);
        }
        Ok(placed)
    }
}

pub struct SurfaceFeature {
    keys: Keys,
}

impl FeatureType for SurfaceFeature {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let (Some(top), Some(filler)) = (
            config_key(context, &self.keys, "top"),
            config_key(context, &self.keys, "filler"),
        ) else {
            return Ok(false);
        };
        let depth = config_int(context, "depth").unwrap_or(3).clamp(1, 8);
        let x0 = origin[0] - origin[0].rem_euclid(16);
        let z0 = origin[2] - origin[2].rem_euclid(16);
        let mut placed = false;
        for x in x0..x0 + 16 {
            for z in z0..z0 + 16 {
                let Some(top_y) = context.height(HeightmapType::WorldSurfaceWg, x, z) else {
                    continue;
                };
                for layer in 1..=depth {
                    let key = if layer == 1 { top } else { filler };
                    let at = [x, top_y - layer, z];
                    if !context.ensure_can_write(at) {
                        continue;
                    }
                    let Some(here) = context.block(at) else {
                        continue;
                    };
                    if !block_name(&*context, here).is_some_and(palette::is_natural) {
                        continue;
                    }
                    let state = context.state(key);
                    placed |= context.set_block(at, state, palette::flags());
                }
            }
        }
        Ok(placed)
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let keys = Keys::new(registrar);
    terrain::register(registrar, &keys);
    registrar.register_feature_type(
        "tree",
        vec![DatapackField::required(
            "kind",
            DatapackFieldKind::Text { max_len: 32 },
        )],
        TreeFeature { keys: keys.clone() },
    );
    registrar.register_feature_type(
        "patch",
        vec![
            DatapackField::required("block", DatapackFieldKind::Text { max_len: 64 }),
            DatapackField::required("tries", DatapackFieldKind::Int { min: 1, max: 256 }),
            DatapackField::with_default(
                "spread",
                DatapackFieldKind::Int { min: 0, max: 15 },
                DatapackValue::Int(7),
            ),
            DatapackField::with_default(
                "vspread",
                DatapackFieldKind::Int { min: 0, max: 15 },
                DatapackValue::Int(3),
            ),
            DatapackField::with_default(
                "beside_water",
                DatapackFieldKind::Int { min: 0, max: 1 },
                DatapackValue::Int(0),
            ),
        ],
        PatchFeature { keys: keys.clone() },
    );
    registrar.register_feature_type(
        "surface",
        vec![
            DatapackField::required("top", DatapackFieldKind::Text { max_len: 64 }),
            DatapackField::required("filler", DatapackFieldKind::Text { max_len: 64 }),
            DatapackField::with_default(
                "depth",
                DatapackFieldKind::Int { min: 1, max: 8 },
                DatapackValue::Int(3),
            ),
        ],
        SurfaceFeature { keys },
    );
}
