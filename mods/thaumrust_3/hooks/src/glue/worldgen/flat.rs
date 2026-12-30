//! The placement `not_flat`: keeps a placed feature out of flat worlds. The cinderpearl does not grow there, and
//! the ores come from `regen::new_chunk` instead, which does not depend on the world's features being on.

use mod_api::*;
use tc::worldgen::flat::{OreSource, ore_source, plants_generate};

use super::greatwood;

pub fn register(r: &mut dyn Registrar) {
    r.register_placement_modifier_type("not_flat", Vec::new(), NotFlat);
}

struct NotFlat;

impl PlacementModifierType for NotFlat {
    fn positions(
        &self,
        context: &mut dyn PlacementModifierContext,
        origin: [i32; 3],
    ) -> Result<Vec<[i32; 3]>, FeatureError> {
        Ok(kept(greatwood::is_flat(context.dimension()), origin))
    }
}

fn kept(flat: bool, origin: [i32; 3]) -> Vec<[i32; 3]> {
    if plants_generate(flat) && ore_source(flat) == OreSource::Features {
        vec![origin]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn features_are_kept_in_a_normal_world_only() {
        assert_eq!(kept(false, [1, 2, 3]), [[1, 2, 3]]);
        assert!(kept(true, [1, 2, 3]).is_empty());
    }
}
