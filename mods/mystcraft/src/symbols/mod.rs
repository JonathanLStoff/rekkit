use crate::age::AgeBuilder;
use crate::age_symbols;

pub mod biomes;
pub mod blocks;
pub mod celestial;
pub mod colour;
pub mod environment;
pub mod features;
pub mod modifiers;
pub mod modifiers_b;
pub mod sky;
pub mod weather;
pub mod words;

#[derive(Debug, Clone, Copy)]
pub struct Symbol {
    pub id: &'static str,
    pub rarity: f32,
    pub words: [&'static str; 4],
    pub instability: i32,
    pub apply: fn(&mut AgeBuilder),
}

pub const GROUPS: &[&[Symbol]] = &[
    biomes::SYMBOLS,
    blocks::SYMBOLS,
    celestial::SYMBOLS,
    colour::SYMBOLS,
    environment::SYMBOLS,
    features::SYMBOLS,
    modifiers::SYMBOLS,
    modifiers_b::SYMBOLS,
    sky::SYMBOLS,
    weather::SYMBOLS,
    age_symbols::caves_sky::SYMBOLS,
    age_symbols::land::SYMBOLS,
    age_symbols::sky_light::SYMBOLS,
    age_symbols::terrain::SYMBOLS,
];

pub fn all() -> impl Iterator<Item = &'static Symbol> {
    GROUPS.iter().flat_map(|group| group.iter())
}

pub fn find(id: &str) -> Option<&'static Symbol> {
    all().find(|symbol| symbol.id == id)
}
