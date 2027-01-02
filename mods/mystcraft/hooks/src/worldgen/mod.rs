pub mod biome_controller;
pub mod biome_layers;
pub mod biome_symbol;
pub mod carvers;
pub mod crystals;
pub mod dense_ores;
pub mod dungeons;
pub mod huge_tree_crown;
pub mod huge_trees;
pub mod lakes;
pub mod library;
pub mod obelisks;
pub mod platform;
pub mod skylands;
pub mod star_fissure;
pub mod structures;
pub mod terrain;

use crate::ages;
use ex::age::AgeSpec;
use ex::age::spec::{Feature, Terrain};
use mod_api::*;
use std::sync::Arc;

pub struct AgeGenerator;

impl ChunkGenerator for AgeGenerator {
    fn create_biomes(&self, chunk: &mut dyn ChunkBiomes) {
        if let Some(spec) = ages::slot_of(chunk.level()).and_then(ages::spec) {
            terrain::biomes(&spec, chunk);
        }
    }

    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let spec = ages::slot_of(chunk.level())
            .and_then(ages::spec)
            .unwrap_or_else(|| Arc::new(AgeSpec::default()));
        terrain::build(&spec, chunk);
        if spec.terrain == Terrain::Void {
            return;
        }
        if spec
            .features
            .iter()
            .any(|f| matches!(f, Feature::Caves | Feature::Ravines))
        {
            carvers::place(&spec, chunk);
        }
        let pos = chunk.pos();
        let mut state = terrain::chunk_state(chunk.seed(), spec.seed, pos.x, pos.z);
        let mut random = move |n: u32| terrain::roll(&mut state, n);
        features(&spec, chunk, &mut random);
    }

    fn vanilla_stages(&self) -> VanillaStages {
        VanillaStages {
            surface: false,
            structures: false,
            ..VanillaStages::default()
        }
    }

    fn declines_chunks(&self) -> bool {
        true
    }

    fn stages_at(&self, level: &str, _seed: i64, _pos: ChunkPos) -> VanillaStages {
        let slot = ages::slot_of(level);
        VanillaStages {
            structures: slot.is_some_and(ages::wants_structures),
            ..self.vanilla_stages()
        }
    }
}

fn features(spec: &AgeSpec, chunk: &mut dyn ChunkAccess, random: &mut dyn FnMut(u32) -> u32) {
    let has = |wanted: fn(&Feature) -> bool| spec.features.iter().any(wanted);
    if has(|f| matches!(f, Feature::DenseOres)) {
        dense_ores::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::StarFissure)) {
        star_fissure::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::Crystals { .. })) {
        crystals::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::HugeTrees)) {
        huge_trees::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::Lakes)) {
        lakes::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::LavaLakes)) {
        lakes::place_lava(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::Obelisks)) {
        obelisks::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::Skylands)) {
        skylands::place(spec, chunk, random);
    }
    if has(|f| matches!(f, Feature::Tendrils { .. })) {
        skylands::place_tendrils(spec, chunk, random);
    }
    library::place(spec, chunk);
    dungeons::place(spec, chunk, random);
}

pub fn register(r: &mut dyn Registrar) {
    r.register_chunk_generator("age", AgeGenerator);
    structures::register(r);
    library::register(r);
}
