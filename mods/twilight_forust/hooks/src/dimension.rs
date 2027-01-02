use crate::terrain;
use mod_api::*;
use twilight_forust::portal::{self, BUILD_HEIGHT, ID};

const LEVEL: &str = "twilight_forest";
const GENERATOR: &str = "terrain";
const FIXED_TIME: i64 = 12_500;

pub fn register(r: &mut dyn Registrar) {
    let generator = terrain::terrain(r);
    r.register_chunk_generator(GENERATOR, generator);
    r.register_dimension(
        LEVEL,
        DimensionSettings {
            min_y: 0,
            height: BUILD_HEIGHT,
            logical_height: BUILD_HEIGHT,
            has_skylight: true,
            generator: format!("{ID}:{GENERATOR}"),
            biome: format!("{ID}:twilight_forest"),
            has_fixed_time: true,
            ambient_light: 0.225,
            sky_color: Some("#2b2e63".into()),
            fog_color: Some("#c0ffd8".into()),
            skybox: "none".into(),
            hide_sun: true,
            day_cycle: "none".into(),
            ..DimensionSettings::default()
        },
    );
    r.dimension_fixed_time(portal::DIMENSION, FIXED_TIME);
}
