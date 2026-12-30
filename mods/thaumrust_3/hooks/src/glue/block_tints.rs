//! `register_block_tint_sources`: the colours of our blocks in the world.

use mod_api::*;
use tc::block_tints::{FIXED, FOLIAGE};

pub fn sources(sources: &mut dyn BlockTintSources) {
    sources.register(vec![VanillaTint::Foliage.into()], vec![FOLIAGE.into()]);
    for (block, tints) in FIXED {
        let layers = tints.iter().map(|tint| VanillaTint::Constant(*tint).into());
        sources.register(layers.collect(), vec![block.into()]);
    }
}
