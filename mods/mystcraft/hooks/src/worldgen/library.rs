use super::terrain::{column_floor, key};
use ex::age::AgeSpec;
use ex::age::spec::Terrain;
use ex::symbols;
use mod_api::*;
use std::sync::Arc;

pub const NAME: &str = "small_library";
const SIZE: i32 = 10;
const CELL: i32 = 4;
const SALT: i64 = 0x4c49_4252;
const FACES: [&str; 4] = ["north", "east", "south", "west"];
const CHEST: [i32; 3] = [4, 1, 2];
const LECTERNS: [[i32; 3]; 5] = [[6, 2, 2], [8, 2, 4], [8, 2, 5], [8, 2, 6], [6, 2, 8]];
pub const BLOCKS: &[&str] = &[
    "minecraft:air",
    "minecraft:oak_planks",
    "minecraft:stone_bricks",
    "minecraft:bookshelf",
    "minecraft:chest",
    "minecraft:lectern",
];

pub fn mix(seed: i64, salt: u64) -> u64 {
    let mut z = (seed as u64) ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn chance(seed: i64, salt: u64) -> f32 {
    (mix(seed, salt) >> 40) as f32 / (1u64 << 24) as f32
}

fn plan(seed: i64) -> (usize, Vec<Option<&'static str>>) {
    let rotation = (mix(seed, 1) % 4) as usize;
    let all: Vec<&'static str> = symbols::all().map(|symbol| symbol.id).collect();
    let books = (0..LECTERNS.len())
        .map(|i| {
            let salt = 2 + i as u64 * 2;
            (chance(seed, salt) < 0.6 && !all.is_empty())
                .then(|| all[(mix(seed, salt + 1) % all.len() as u64) as usize])
        })
        .collect();
    (rotation, books)
}

fn world(base: [i32; 3], rotation: usize, local: [i32; 3]) -> [i32; 3] {
    let (x, z) = match rotation {
        0 => (local[0], local[2]),
        1 => (SIZE - 1 - local[2], local[0]),
        2 => (SIZE - 1 - local[0], SIZE - 1 - local[2]),
        _ => (local[2], SIZE - 1 - local[0]),
    };
    [base[0] + x, base[1] + local[1], base[2] + z]
}

fn face(local: usize, rotation: usize) -> &'static str {
    FACES[(local + rotation) % 4]
}

fn with_pos(at: [i32; 3], mut nbt: Compound) -> Compound {
    nbt.insert("x".into(), Tag::Int(at[0]));
    nbt.insert("y".into(), Tag::Int(at[1]));
    nbt.insert("z".into(), Tag::Int(at[2]));
    nbt
}

pub fn place(spec: &AgeSpec, chunk: &mut dyn ChunkAccess) {
    if !matches!(
        spec.terrain,
        Terrain::Vanilla | Terrain::Normal | Terrain::Flat
    ) {
        return;
    }
    let (Some(planks), Some(bricks), Some(shelf), Some(air), Some(chest), Some(lectern)) = (
        key("minecraft:oak_planks"),
        key("minecraft:stone_bricks"),
        key("minecraft:bookshelf"),
        key("minecraft:air"),
        key("minecraft:chest"),
        key("minecraft:lectern"),
    ) else {
        return;
    };
    let pos = chunk.pos();
    let seed = chunk.seed();
    let cell = [pos.x.div_euclid(CELL), pos.z.div_euclid(CELL)];
    let hash = mix(
        seed ^ SALT,
        ((cell[0] as u32 as u64) << 32) | cell[1] as u32 as u64,
    );
    let chosen = [
        cell[0] * CELL + (hash % CELL as u64) as i32,
        cell[1] * CELL + ((hash >> 8) % CELL as u64) as i32,
    ];
    if [pos.x, pos.z] != chosen {
        return;
    }
    let base = [
        pos.x * 16 + 8 - SIZE / 2,
        column_floor(spec, chunk.seed(), pos.x * 16 + 8, pos.z * 16 + 8) + 1,
        pos.z * 16 + 8 - SIZE / 2,
    ];
    let library_seed = mix(seed ^ SALT, hash) as i64;
    let (rotation, books) = plan(library_seed);
    for lx in 0..SIZE {
        for ly in 0..SIZE {
            for lz in 0..SIZE {
                let edge = lx == 0 || lx == SIZE - 1 || lz == 0 || lz == SIZE - 1;
                let inner_shelf = (lx == 1 || lx == SIZE - 2 || lz == 1 || lz == SIZE - 2)
                    && (1..=3).contains(&ly);
                let block = if ly == 0 {
                    planks
                } else if ly == SIZE - 1 || edge {
                    bricks
                } else if inner_shelf {
                    shelf
                } else {
                    air
                };
                let state = chunk.state(block);
                chunk.set_block(world(base, rotation, [lx, ly, lz]), state);
            }
        }
    }
    let at = world(base, rotation, CHEST);
    let state = chunk.state_with(chest, &[("facing", face(0, rotation))]);
    chunk.set_block(at, state);
    let mut nbt = Compound::new();
    nbt.insert("id".into(), Tag::String("minecraft:chest".into()));
    nbt.insert(
        "LootTable".into(),
        Tag::String("mystcraft:chests/treasure".into()),
    );
    nbt.insert("LootTableSeed".into(), Tag::Long(library_seed));
    chunk.set_block_entity_nbt(with_pos(at, nbt));
    for (local, book) in LECTERNS.iter().zip(books) {
        let Some(symbol) = book else {
            continue;
        };
        let at = world(base, rotation, *local);
        let state = chunk.state_with(
            lectern,
            &[("facing", face(3, rotation)), ("has_book", "true")],
        );
        chunk.set_block(at, state);
        let mut custom = Compound::new();
        custom.insert("mystcraft_symbol".into(), Tag::String(symbol.into()));
        let mut components = Compound::new();
        components.insert("minecraft:custom_data".into(), Tag::Compound(custom));
        let mut page = Compound::new();
        page.insert("id".into(), Tag::String("mystcraft:page".into()));
        page.insert("count".into(), Tag::Int(1));
        page.insert("components".into(), Tag::Compound(components));
        let mut nbt = Compound::new();
        nbt.insert("id".into(), Tag::String("minecraft:lectern".into()));
        nbt.insert("Book".into(), Tag::Compound(page));
        chunk.set_block_entity_nbt(with_pos(at, nbt));
    }
}

struct Library;

impl StructureType for Library {
    fn find_generation_point(
        &self,
        _context: &mut dyn GenerationContext,
    ) -> Option<FoundStructure> {
        None
    }

    fn load_piece(
        &self,
        _metadata: &dyn BlockMetadata,
        _tag: &Compound,
    ) -> Result<Arc<dyn StructurePiece>, StructureError> {
        Err(StructureError(
            "small_library is placed by the chunk generator".into(),
        ))
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    registrar.register_structure_type(NAME, Library);
}
