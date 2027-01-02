const STONE: &str = "minecraft:stone";
const ORES: [(&str, u8); 6] = [
    ("coal_ore", 46),
    ("iron_ore", 47),
    ("gold_ore", 48),
    ("diamond_ore", 49),
    ("lapis_ore", 50),
    ("redstone_ore", 51),
];
const ORE_OTHER: u8 = 52;
const ROCK: u8 = 11;
const SPREAD: u32 = 40;
const BASE: u8 = 2;

pub fn is_stone(name: &str) -> bool {
    name == STONE
}

pub fn packed(index: u8) -> u8 {
    index * 4 + 1
}

const BIOMES: [(&str, u8); 13] = [
    ("snow", 8),
    ("frozen", 8),
    ("ice", 5),
    ("glacier", 5),
    ("swamp", 7),
    ("water", 12),
    ("river", 12),
    ("ocean", 12),
    ("lake", 12),
    ("desert", 2),
    ("beach", 2),
    ("dark_forest", 7),
    ("forest", 1),
];

pub fn biome_index(biome: &str) -> u8 {
    if let Some((_, index)) = BIOMES.iter().find(|(name, _)| biome.contains(name)) {
        return *index;
    }
    BASE + (hash(biome) % SPREAD) as u8
}

pub fn block_index(name: &str) -> u8 {
    if let Some((_, index)) = ORES.iter().find(|(ore, _)| name.ends_with(ore)) {
        return *index;
    }
    if name.contains("_ore") {
        return ORE_OTHER;
    }
    if is_stone(name) {
        return ROCK;
    }
    BASE + (hash(name) % SPREAD) as u8
}

fn hash(text: &str) -> u32 {
    text.bytes()
        .fold(5381u32, |h, b| h.wrapping_mul(33) ^ u32::from(b))
}
