//! The wizard's look: the vanilla villager body in `wizard.png`. Nothing to register: the engine draws
//! `textures/entity/villager/profession/wizard.png` over the biome's skin for our profession by itself. The
//! skin is opaque on every part of the 1.4.7 body, so no robe shows through, and `"hat": "full"` in its
//! `.mcmeta` hides the biome's head and hat. The tests keep both so.

use mod_api::*;

pub fn register(_r: &mut dyn Registrar) {}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    macro_rules! content {
        ($path:literal) => {
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../content/", $path))
        };
    }

    const SKIN: &[u8] =
        content!("assets/thaumrust_3/textures/entity/villager/profession/wizard.png");
    const SKIN_META: &[u8] =
        content!("assets/thaumrust_3/textures/entity/villager/profession/wizard.png.mcmeta");

    /// FNV-1a of the skin file that was compared with the original's pixel by pixel: the same and opaque
    /// everywhere but the hat (32,0 32x18) and its rim (30,47 34x17), which the original body does not have.
    /// Compare again before changing this.
    const COMPARED_SKIN: u64 = 0x6a32_17e7_cc39_8768;

    fn fnv1a(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    #[test]
    fn the_skin_is_the_one_compared_with_the_original() {
        assert_eq!(
            fnv1a(SKIN),
            COMPARED_SKIN,
            "wizard.png changed: compare it with the original again"
        );
    }

    #[test]
    fn the_skin_hides_the_biome_head_and_hat() {
        let meta: Value = serde_json::from_slice(SKIN_META).unwrap();
        assert_eq!(meta["villager"]["hat"], "full");
    }
}
