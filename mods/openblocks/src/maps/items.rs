//! The empty map and the height map as items (`ItemEmptyMap`, `ItemHeightMap`).

use super::record::{blocks_per_pixel, Record};

pub const EMPTY_MAP: &str = "openblocks:empty_map";
pub const HEIGHT_MAP: &str = "openblocks:height_map";
/// Where an empty map keeps its scale, in its data.
pub const SCALE: &str = "Scale";

/// The number of a height map, from the floats that tell the kinds of an item apart. One without
/// any is map 0, as the original's without damage. None for what no map can have.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "checked to be a number from 0 up, and one too large is no map's either"
)]
pub fn map_id(floats: &[f32]) -> Option<u32> {
    match floats.first() {
        None => Some(0),
        Some(first) if *first >= 0.0 => Some(*first as u32),
        Some(_) => None,
    }
}

pub fn scale_line(scale: u8) -> String {
    format!("Scale: 1:{}", blocks_per_pixel(scale))
}

/// What a height map tells of itself.
pub fn map_lines(record: &Record) -> [String; 3] {
    let [x, z] = record.centre;
    [
        format!("Center X: {x}"),
        format!("Center Z: {z}"),
        scale_line(record.scale),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_of_a_map() {
        assert_eq!(map_id(&[]), Some(0));
        assert_eq!(map_id(&[7.0, 1.0]), Some(7));
        assert_eq!(map_id(&[1e30]), Some(u32::MAX));
        assert_eq!(map_id(&[-1.0]), None);
        assert_eq!(map_id(&[f32::NAN]), None);
    }

    #[test]
    fn what_the_items_tell() {
        let lines: Vec<_> = (0..5).map(scale_line).collect();
        let expected = ["1:1", "1:2", "1:4", "1:8", "1:16"].map(|to| format!("Scale: {to}"));
        assert_eq!(lines, expected);
        let mut record = Record::new(2);
        record.reset("minecraft:overworld", 35, -1);
        let expected = ["Center X: 32", "Center Z: -16", "Scale: 1:4"];
        assert_eq!(map_lines(&record), expected);
    }
}
