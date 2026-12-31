use crate::palette::{self, Kind};
use mod_api::{
    BlockKey, BlockMetadata, BlockState, BoundingBox, Compound, FoundStructure, GenerationContext,
    HeightmapType, PieceContext, Registrar, StateConstraint, StructureError, StructurePiece,
    StructureType, Tag,
};
use std::sync::Arc;
use xl::trees::legend_oak::grow;
use xl::trees::{Axis, Cell, Corner, Dice, Piece, Plan, Pos, View};

const KIND: Kind = Kind::LegendOak;
const CORNERS: [Corner; 4] = [
    Corner::NorthWest,
    Corner::NorthEast,
    Corner::SouthWest,
    Corner::SouthEast,
];

struct SeedDice(u64);

impl Dice for SeedDice {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z % u64::from(bound)) as u32
    }
}

struct Ground(Pos);

impl View for Ground {
    fn cell(&self, at: Pos) -> Cell {
        if at == [self.0[0], self.0[1] - 1, self.0[2]] {
            Cell::Soil
        } else {
            Cell::Air
        }
    }
}

fn grow_plan(seed: i64, base: Pos) -> Option<Plan> {
    let mut dice = SeedDice(seed as u64);
    grow(&Ground(base), &mut dice, base)
}

fn extent(base: Pos, plan: &Plan) -> (Pos, Pos) {
    let mut min = base;
    let mut max = base;
    for (at, _) in &plan.blocks {
        for (axis, value) in at.iter().enumerate() {
            min[axis] = min[axis].min(*value);
            max[axis] = max[axis].max(*value);
        }
    }
    (min, max)
}

fn axis_index(axis: Axis) -> usize {
    match axis {
        Axis::X => 0,
        Axis::Y => 1,
        Axis::Z => 2,
    }
}

#[derive(Clone, Copy)]
struct Keys {
    log: BlockKey,
    quarter: BlockKey,
    leaves: BlockKey,
    soil: BlockKey,
}

#[derive(Debug)]
struct Blocks {
    logs: [BlockState; 3],
    quarters: [BlockState; 4],
    leaves: BlockState,
    soil: BlockState,
}

impl Blocks {
    fn get(&self, piece: Piece) -> Option<BlockState> {
        match piece {
            Piece::Log(axis) => Some(self.logs[axis_index(axis)]),
            Piece::Quarter(corner, _) => CORNERS
                .iter()
                .position(|known| *known == corner)
                .map(|index| self.quarters[index]),
            Piece::Leaves => Some(self.leaves),
            Piece::Soil => Some(self.soil),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Found {
    Open,
    Leaves,
    Soil,
    Other,
}

fn classify(context: &dyn PieceContext, state: BlockState) -> Found {
    if context.is_air(state) {
        return Found::Open;
    }
    let name = context.metadata().name(state.block()).unwrap_or("");
    match name {
        "minecraft:dirt" | "minecraft:grass_block" => Found::Soil,
        "minecraft:water" | "minecraft:lava" => Found::Other,
        _ if name.ends_with("_leaves") => Found::Leaves,
        _ if !context.solid_render(state) => Found::Open,
        _ => Found::Other,
    }
}

fn may_replace(found: Found, piece: Piece) -> bool {
    match piece {
        Piece::Log(_) | Piece::Quarter(..) | Piece::Soil => found != Found::Other,
        Piece::Leaves => found == Found::Open,
        _ => false,
    }
}

#[derive(Debug)]
struct OakPiece {
    seed: i64,
    base: Pos,
    min: Pos,
    max: Pos,
    blocks: Blocks,
}

impl OakPiece {
    fn place(&self, context: &mut dyn PieceContext, at: Pos, piece: Piece) {
        let Some(state) = self.blocks.get(piece) else {
            return;
        };
        let Some(current) = context.block(at) else {
            return;
        };
        if may_replace(classify(&*context, current), piece) {
            context.set_block(at, state);
        }
    }
}

impl StructurePiece for OakPiece {
    fn bounding_box(&self) -> BoundingBox {
        BoundingBox::new(self.min, self.max)
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let Some(plan) = grow_plan(self.seed, self.base) else {
            return Ok(());
        };
        let chunk = context.chunk();
        for (at, piece) in plan.blocks {
            if at[0].div_euclid(16) == chunk.x && at[2].div_euclid(16) == chunk.z {
                self.place(context, at, piece);
            }
        }
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        tag.insert(
            "seed".into(),
            Tag::IntArray(vec![(self.seed >> 32) as i32, self.seed as i32]),
        );
        tag.insert("base".into(), Tag::IntArray(self.base.to_vec()));
        tag.insert("min".into(), Tag::IntArray(self.min.to_vec()));
        tag.insert("max".into(), Tag::IntArray(self.max.to_vec()));
    }
}

struct LegendOak {
    keys: Keys,
}

impl LegendOak {
    fn resolve(
        metadata: &dyn BlockMetadata,
        key: BlockKey,
        piece: Piece,
    ) -> Result<BlockState, StructureError> {
        let props = palette::spec(KIND, piece).props;
        let constraints: Vec<StateConstraint> = props
            .iter()
            .map(|(name, value)| StateConstraint::new(*name, *value))
            .collect();
        BlockState::of(metadata, key, &constraints)
            .map_err(|error| StructureError(format!("legend oak state: {error:?}")))
    }

    fn blocks(&self, metadata: &dyn BlockMetadata) -> Result<Blocks, StructureError> {
        let log = self.keys.log;
        let quarter =
            |corner| Self::resolve(metadata, self.keys.quarter, Piece::Quarter(corner, Axis::Y));
        Ok(Blocks {
            logs: [
                Self::resolve(metadata, log, Piece::Log(Axis::X))?,
                Self::resolve(metadata, log, Piece::Log(Axis::Y))?,
                Self::resolve(metadata, log, Piece::Log(Axis::Z))?,
            ],
            quarters: [
                quarter(CORNERS[0])?,
                quarter(CORNERS[1])?,
                quarter(CORNERS[2])?,
                quarter(CORNERS[3])?,
            ],
            leaves: Self::resolve(metadata, self.keys.leaves, Piece::Leaves)?,
            soil: Self::resolve(metadata, self.keys.soil, Piece::Soil)?,
        })
    }
}

fn saved_seed(tag: &Compound) -> Result<i64, StructureError> {
    match tag.get(&"seed".into()) {
        Some(Tag::IntArray(values)) if values.len() == 2 => {
            Ok((i64::from(values[0]) << 32) | i64::from(values[1] as u32))
        }
        _ => Err(StructureError("missing or invalid saved seed".into())),
    }
}

fn saved_pos(tag: &Compound, key: &str) -> Result<Pos, StructureError> {
    match tag.get(&key.into()) {
        Some(Tag::IntArray(values)) if values.len() == 3 => Ok([values[0], values[1], values[2]]),
        _ => Err(StructureError(format!("missing or invalid saved {key}"))),
    }
}

impl StructureType for LegendOak {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let chunk = context.chunk();
        let random = context.random();
        let x = chunk.x * 16 + random.next_int_bound(16);
        let z = chunk.z * 16 + random.next_int_bound(16);
        let seed = random.next_long();
        let base = [
            x,
            context.base_height(x, z, HeightmapType::WorldSurfaceWg),
            z,
        ];
        let plan = grow_plan(seed, base)?;
        let (min, max) = extent(base, &plan);
        let blocks = self.blocks(context.metadata()).ok()?;
        Some(FoundStructure {
            position: base,
            pieces: vec![Arc::new(OakPiece {
                seed,
                base,
                min,
                max,
                blocks,
            })],
        })
    }

    fn load_piece(
        &self,
        metadata: &dyn BlockMetadata,
        tag: &Compound,
    ) -> Result<Arc<dyn StructurePiece>, StructureError> {
        Ok(Arc::new(OakPiece {
            seed: saved_seed(tag)?,
            base: saved_pos(tag, "base")?,
            min: saved_pos(tag, "min")?,
            max: saved_pos(tag, "max")?,
            blocks: self.blocks(metadata)?,
        }))
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let keys = Keys {
        log: registrar.block_key(palette::spec(KIND, Piece::Log(Axis::Y)).block),
        quarter: registrar
            .block_key(palette::spec(KIND, Piece::Quarter(Corner::NorthWest, Axis::Y)).block),
        leaves: registrar.block_key(palette::spec(KIND, Piece::Leaves).block),
        soil: registrar.block_key(palette::spec(KIND, Piece::Soil).block),
    };
    registrar.register_structure_type("legend_oak", LegendOak { keys });
}
