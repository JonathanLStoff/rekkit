use mod_api::*;

pub fn register(_r: &mut dyn Registrar) {}

#[cfg(test)]
mod tests {
    use ::serde_json::Value;

    macro_rules! content {
        ($path:literal) => {
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../content/", $path))
        };
    }

    const SKIN: &[u8] =
        content!("assets/thaumrust_3/textures/entity/villager/profession/wizard.png");
    const SKIN_META: &[u8] =
        content!("assets/thaumrust_3/textures/entity/villager/profession/wizard.png.mcmeta");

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
        let meta: Value = ::serde_json::from_slice(SKIN_META).unwrap();
        assert_eq!(meta["villager"]["hat"], "full");
    }
}
