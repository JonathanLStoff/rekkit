//! The colours of the blocks whose models are grey. A block's item has the same, in its own definition.

const AIR: u32 = 0xFFFF_FF92;
const FIRE: u32 = 0xFFFF_4601;
const WATER: u32 = 0xFF00_A7FF;
const EARTH: u32 = 0xFF00_B900;
const VIS: u32 = 0xFFC5_3AFF;

/// The leaves with the foliage colour of their biome.
pub const FOLIAGE: &str = "thaumrust_3:greatwood_leaves";

/// Blocks of fixed colours (ARGB), one for each `tintindex` of the model: silverwood leaves
/// (`BlockMagicalLeaves`), the body and drips of candles (`BlockCandle#b`), the five crystals of a cluster,
/// the big one first (`BlockCustomOreItem.colors`, each channel over 220 and cut at 1), the overlay of
/// infused stones (the same colours as they are), warded stone (`BlockWardedItem.colors`) and markers
/// (`BlockMarkerItem.colors`).
pub const FIXED: [(&str, &[u32]); 61] = [
    ("thaumrust_3:silverwood_leaves", &[0xFF88_99AA]),
    ("thaumrust_3:tallow_candle", &[0xFFF0_F0F0]),
    ("thaumrust_3:orange_tallow_candle", &[0xFFEB_8844]),
    ("thaumrust_3:magenta_tallow_candle", &[0xFFC3_54CD]),
    ("thaumrust_3:light_blue_tallow_candle", &[0xFF66_89D3]),
    ("thaumrust_3:yellow_tallow_candle", &[0xFFDE_CF2A]),
    ("thaumrust_3:lime_tallow_candle", &[0xFF41_CD34]),
    ("thaumrust_3:pink_tallow_candle", &[0xFFD8_8198]),
    ("thaumrust_3:gray_tallow_candle", &[0xFF43_4343]),
    ("thaumrust_3:light_gray_tallow_candle", &[0xFFA0_A0A0]),
    ("thaumrust_3:cyan_tallow_candle", &[0xFF28_7697]),
    ("thaumrust_3:purple_tallow_candle", &[0xFF7B_2FBE]),
    ("thaumrust_3:blue_tallow_candle", &[0xFF25_3192]),
    ("thaumrust_3:brown_tallow_candle", &[0xFF51_301A]),
    ("thaumrust_3:green_tallow_candle", &[0xFF3B_511A]),
    ("thaumrust_3:red_tallow_candle", &[0xFFB3_312C]),
    ("thaumrust_3:black_tallow_candle", &[0xFF1E_1B1B]),
    ("thaumrust_3:air_crystal_cluster", &[AIR; 5]),
    ("thaumrust_3:fire_crystal_cluster", &[FIRE; 5]),
    ("thaumrust_3:water_crystal_cluster", &[WATER; 5]),
    ("thaumrust_3:earth_crystal_cluster", &[EARTH; 5]),
    ("thaumrust_3:vis_crystal_cluster", &[VIS; 5]),
    (
        "thaumrust_3:mixed_crystal_cluster",
        &[VIS, AIR, FIRE, WATER, EARTH],
    ),
    ("thaumrust_3:air_infused_stone", &[0xFFFF_FF7E]),
    ("thaumrust_3:fire_infused_stone", &[0xFFFF_3C01]),
    ("thaumrust_3:water_infused_stone", &[0xFF00_90FF]),
    ("thaumrust_3:earth_infused_stone", &[0xFF00_A000]),
    ("thaumrust_3:vis_infused_stone", &[0xFFAA_32FC]),
    ("thaumrust_3:dull_infused_stone", &[0xFFB0_B0BC]),
    ("thaumrust_3:black_warded_stone", &[0xFF1E_1B1B]),
    ("thaumrust_3:red_warded_stone", &[0xFFB3_312C]),
    ("thaumrust_3:green_warded_stone", &[0xFF3B_511A]),
    ("thaumrust_3:brown_warded_stone", &[0xFF51_301A]),
    ("thaumrust_3:blue_warded_stone", &[0xFF25_3192]),
    ("thaumrust_3:purple_warded_stone", &[0xFF7B_2FBE]),
    ("thaumrust_3:cyan_warded_stone", &[0xFF28_7697]),
    ("thaumrust_3:light_gray_warded_stone", &[0xFFA0_A0A0]),
    ("thaumrust_3:gray_warded_stone", &[0xFF43_4343]),
    ("thaumrust_3:pink_warded_stone", &[0xFFD8_8198]),
    ("thaumrust_3:lime_warded_stone", &[0xFF41_CD34]),
    ("thaumrust_3:yellow_warded_stone", &[0xFFDE_CF2A]),
    ("thaumrust_3:light_blue_warded_stone", &[0xFF66_89D3]),
    ("thaumrust_3:magenta_warded_stone", &[0xFFC3_54CD]),
    ("thaumrust_3:orange_warded_stone", &[0xFFEB_8844]),
    ("thaumrust_3:white_warded_stone", &[0xFFF0_F0F0]),
    ("thaumrust_3:black_marker", &[0xFF1E_1B1B]),
    ("thaumrust_3:red_marker", &[0xFFB3_312C]),
    ("thaumrust_3:green_marker", &[0xFF3B_511A]),
    ("thaumrust_3:brown_marker", &[0xFF51_301A]),
    ("thaumrust_3:blue_marker", &[0xFF25_3192]),
    ("thaumrust_3:purple_marker", &[0xFF7B_2FBE]),
    ("thaumrust_3:cyan_marker", &[0xFF28_7697]),
    ("thaumrust_3:light_gray_marker", &[0xFFA0_A0A0]),
    ("thaumrust_3:gray_marker", &[0xFF43_4343]),
    ("thaumrust_3:pink_marker", &[0xFFD8_8198]),
    ("thaumrust_3:lime_marker", &[0xFF41_CD34]),
    ("thaumrust_3:yellow_marker", &[0xFFDE_CF2A]),
    ("thaumrust_3:light_blue_marker", &[0xFF66_89D3]),
    ("thaumrust_3:magenta_marker", &[0xFFC3_54CD]),
    ("thaumrust_3:orange_marker", &[0xFFEB_8844]),
    ("thaumrust_3:white_marker", &[0xFFF0_F0F0]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn a_block_has_the_colours_of_its_item() {
        let root = env!("CARGO_MANIFEST_DIR");
        for (block, tints) in FIXED {
            let name = block.strip_prefix("thaumrust_3:").unwrap();
            let path = format!("{root}/content/assets/thaumrust_3/items/{name}.json");
            let item: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let of_item = item["model"]["tints"].as_array().unwrap().iter();
            let of_item: Vec<_> = of_item
                .map(|tint| tint["value"].as_i64().unwrap() as u32)
                .collect();
            assert_eq!(of_item, tints, "{block}");
        }
    }
}
