use super::tuning::{
    BASE_INSTABILITY, DEFAULT_DIFFICULTY, DIFFICULTY_FACTORS, MISSING_BIOME, MISSING_MOON,
    MISSING_SUN,
};

pub fn score(age_instability: i32, difficulty: Option<u8>) -> i32 {
    let index = usize::from(difficulty.unwrap_or(DEFAULT_DIFFICULTY).min(3));
    (((age_instability + BASE_INSTABILITY) as f32) * DIFFICULTY_FACTORS[index]) as i32
}

pub fn missing_penalty(has_sun: bool, has_moon: bool, has_biome: bool) -> i32 {
    let sun = if has_sun { 0 } else { MISSING_SUN };
    let moon = if has_moon { 0 } else { MISSING_MOON };
    let biome = if has_biome { 0 } else { MISSING_BIOME };
    sun + moon + biome
}
