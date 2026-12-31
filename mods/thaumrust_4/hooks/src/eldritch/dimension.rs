use mod_api::*;
use std::borrow::Cow;

pub const ID: &str = "thaumrust_4";
pub const LEVEL: &str = "outer_lands";
pub const DIMENSION: &str = "thaumrust_4:outer_lands";
const GENERATOR: &str = "outer";
const BIOME: &str = "thaumrust_4:eldritch_lands";
const SKY: &str = "#181218";
const HEIGHT: i32 = 128;

struct Void;

impl ChunkGenerator for Void {
    fn create_biomes(&self, chunk: &mut dyn ChunkBiomes) {
        chunk.fill_biomes_from_noise(&mut |_| Cow::Borrowed(BIOME));
    }

    fn build_terrain(&self, _chunk: &mut dyn ChunkAccess) {}
}

pub fn register(r: &mut dyn Registrar) {
    r.register_chunk_generator(GENERATOR, Void);
    r.register_dimension(
        LEVEL,
        DimensionSettings {
            min_y: 0,
            height: HEIGHT,
            logical_height: HEIGHT,
            has_skylight: false,
            generator: format!("{ID}:{GENERATOR}"),
            biome: BIOME.into(),
            has_fixed_time: true,
            ambient_light: 0.0,
            sky_color: Some(SKY.into()),
            skybox: "none".into(),
            hide_sun: true,
            hide_moon: true,
            day_cycle: "none".into(),
            ..DimensionSettings::default()
        },
    );
    r.dimension_fixed_time(DIMENSION, 0);
}
