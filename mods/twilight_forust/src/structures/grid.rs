use crate::structures::Kind;

const CELL: i32 = 16;
const MASK: u64 = (1 << 48) - 1;
const MULT: u64 = 0x5_DEEC_E66D;

struct JavaRandom(u64);

impl JavaRandom {
    fn new(seed: u64) -> Self {
        Self((seed ^ MULT) & MASK)
    }

    fn next(&mut self, bits: u32) -> u64 {
        self.0 = self.0.wrapping_mul(MULT).wrapping_add(0xB) & MASK;
        self.0 >> (48 - bits)
    }

    fn next_int_16(&mut self) -> u64 {
        (16 * self.next(31)) >> 31
    }
}

pub fn is_centre(chunk: [i32; 2]) -> bool {
    chunk[0].rem_euclid(CELL) == 0 && chunk[1].rem_euclid(CELL) == 0
}

pub fn feature(seed: u64, chunk: [i32; 2], biome: &str) -> Option<Kind> {
    if !is_centre(chunk) {
        return None;
    }
    let offset = (chunk[0] as i64).wrapping_mul(25117) as u64;
    let offset = offset.wrapping_add((chunk[1] as i64).wrapping_mul(151121) as u64);
    let roll = JavaRandom::new(seed.wrapping_add(offset)).next_int_16();
    match biome {
        "glacier" | "twilight_lake" => None,
        "enchanted_forest" => Some(Kind::QuestGrove),
        "fire_swamp" => Some(Kind::HydraLair),
        "twilight_clearing" | "clearing_border" => Some(Kind::Labyrinth),
        "dark_forest" if roll % 3 == 1 => Some(Kind::DarkTower),
        _ => Some(table(roll, biome)),
    }
}

fn table(roll: u64, biome: &str) -> Kind {
    match roll {
        0..=6 => Kind::HollowHill1,
        7..=9 => Kind::HollowHill2,
        10 => Kind::HollowHill3,
        11 | 12 => Kind::HedgeMaze,
        13 if biome == "twilight_swamp" => Kind::HydraLair,
        13 => Kind::NagaCourtyard,
        _ => Kind::LichTower,
    }
}
