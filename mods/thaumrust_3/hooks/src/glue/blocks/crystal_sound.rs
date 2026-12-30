//! The sound of the crystal blocks (BlockCrystal:24).

use super::step_sound::StepSound;
use mod_api::*;
use tc::{crystal_capacitor, crystal_cluster, crystal_core};

pub const CRYSTAL: StepSound = StepSound::new("thaumrust_3:crystal", 1.0, 1.0);

pub fn register(r: &mut dyn Registrar) {
    for id in blocks() {
        let block = r.block_key(id);
        r.block_part(block, CRYSTAL);
    }
}

/// The original's one crystal block: the clusters, the core and the capacitor.
fn blocks() -> impl Iterator<Item = &'static str> {
    let others = [crystal_core::BLOCK, crystal_capacitor::BLOCK];
    crystal_cluster::BLOCKS.into_iter().chain(others)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_crystal_block_has_it() {
        let all: Vec<_> = blocks().collect();
        assert_eq!(all.len(), 8);
        assert!(all.contains(&"thaumrust_3:air_crystal_cluster"));
        assert!(all.iter().all(|id| id.starts_with("thaumrust_3:")));
    }
}
