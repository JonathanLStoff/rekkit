//! A map as the projector shows it (`HeightMapRenderer`): one flat picture for each height there
//! is, one above the other. The pictures of a map lie side by side in one texture.

use super::record::{Record, CELLS, SIDE};

/// Blocks between a height and the next.
pub const STEP: f32 = 1.0 / 64.0;
/// No world is higher. What a damaged record says beyond it lies here.
const HIGHEST: u16 = 2031;
/// How far inside its picture a plane's edge is, in pixels: a rounding must not show the next one.
const INSIDE: f32 = 0.01;

/// A map ready to be drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hologram {
    /// The heights that have a pixel, from the lowest up; each one's picture is at its index.
    pub heights: Vec<u16>,
    /// Pictures in a row of the texture, and rows.
    pub grid: [usize; 2],
}

/// The planes of a record, and the pixels of their texture, four bytes each. `palette` has the
/// game's map colours as `0xRRGGBB`.
pub fn planes(record: &Record, palette: &[u32]) -> (Hologram, Vec<u8>) {
    let height = |height: u16| height.min(HIGHEST);
    let mut heights: Vec<u16> = Vec::new();
    for layer in &record.layers {
        let drawn = layer.heights.iter().zip(&layer.colours);
        heights.extend(drawn.filter(|(_, c)| **c != 0).map(|(h, _)| height(*h)));
    }
    heights.sort_unstable();
    heights.dedup();

    let columns = (1..).find(|n| n * n >= heights.len()).unwrap_or(1);
    let rows = heights.len().div_ceil(columns);
    let mut pixels = vec![0; rows * columns * CELLS * 4];
    // The layers one after the other: water hides the ground at its own height.
    for layer in &record.layers {
        let drawn = layer.heights.iter().zip(&layer.colours).enumerate();
        for (cell, (high, colour)) in drawn.filter(|(_, (_, colour))| **colour != 0) {
            let Ok(plane) = heights.binary_search(&height(*high)) else {
                continue;
            };
            let [across, down] = [plane % columns, plane / columns];
            let x = across * SIDE + cell % SIDE;
            let y = down * SIDE + cell / SIDE;
            let at = (y * columns * SIDE + x) * 4;
            let rgb = palette.get(usize::from(*colour)).copied().unwrap_or(0);
            let [_, red, green, blue] = rgb.to_be_bytes();
            pixels[at..at + 4].copy_from_slice(&[red, green, blue, layer.alpha as u8]);
        }
    }
    let grid = [columns, rows];
    (Hologram { heights, grid }, pixels)
}

impl Hologram {
    /// How wide and high the texture is.
    pub fn size(&self) -> [u32; 2] {
        self.grid.map(|pictures| (pictures * SIDE) as u32)
    }

    /// How high a plane lies over the map's foot, in blocks.
    pub fn height(&self, plane: usize) -> f32 {
        self.heights
            .get(plane)
            .map_or(0.0, |h| f32::from(*h) * STEP)
    }

    /// The highest one.
    pub fn top(&self) -> f32 {
        self.height(self.heights.len().saturating_sub(1))
    }

    /// Where the texture has a plane's corners: at x and z 0 and 0, 0 and 1, 1 and 1, 1 and 0.
    pub fn corners(&self, plane: usize) -> [[f32; 2]; 4] {
        let [columns, rows] = self.grid.map(|n| n.max(1));
        let side = SIDE as f32;
        let edges = |at: usize, of: usize| {
            let size = of as f32 * side;
            let low = at as f32 * side;
            [(low + INSIDE) / size, (low + side - INSIDE) / size]
        };
        let [left, right] = edges(plane % columns, columns);
        let [top, bottom] = edges(plane / columns, rows);
        [[left, top], [left, bottom], [right, bottom], [right, top]]
    }
}

/// The corners of a plane on the ground, in the same order.
pub const GROUND: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::record::{cell, GROUND as LAND, LIQUID};

    const PALETTE: [u32; 4] = [0, 0x0011_2233, 0x0044_5566, 0x0000_00FF];

    fn record(pixels: &[(usize, [usize; 2], u16, u8)]) -> Record {
        let mut record = Record::new(0);
        record.reset("minecraft:overworld", 0, 0);
        for (layer, [x, y], height, colour) in pixels {
            record.layers[*layer].heights[cell(*x, *y)] = *height;
            record.layers[*layer].colours[cell(*x, *y)] = *colour;
        }
        record
    }

    fn pixel(made: &(Hologram, Vec<u8>), plane: usize, x: usize, y: usize) -> [u8; 4] {
        let [columns, _] = made.0.grid;
        let x = plane % columns * SIDE + x;
        let y = plane / columns * SIDE + y;
        let at = (y * columns * SIDE + x) * 4;
        made.1[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn a_plane_for_each_height_with_a_pixel() {
        let made = planes(
            &record(&[
                (LAND, [0, 0], 319, 1),
                (LAND, [5, 7], 64, 2),
                (LAND, [6, 7], 64, 1),
                (LAND, [9, 9], 10, 0),
                (LIQUID, [5, 7], 65, 3),
            ]),
            &PALETTE,
        );
        assert_eq!(made.0.heights, [64, 65, 319]);
        assert_eq!(made.0.grid, [2, 2]);
        assert_eq!(made.0.size(), [128, 128]);
        assert_eq!(made.1.len(), 128 * 128 * 4);
        assert_eq!(pixel(&made, 0, 5, 7), [0x44, 0x55, 0x66, 255]);
        assert_eq!(pixel(&made, 0, 6, 7), [0x11, 0x22, 0x33, 255]);
        assert_eq!(pixel(&made, 0, 7, 7), [0; 4]);
        assert_eq!(pixel(&made, 1, 5, 7), [0, 0, 255, 128]);
        assert_eq!(pixel(&made, 2, 0, 0), [0x11, 0x22, 0x33, 255]);
        assert_eq!(made.0.height(0), 1.0);
        assert_eq!(made.0.top(), 319.0 / 64.0);
    }

    #[test]
    fn water_wins_at_the_height_of_the_ground() {
        let made = planes(
            &record(&[(LAND, [1, 2], 62, 1), (LIQUID, [1, 2], 62, 3)]),
            &PALETTE,
        );
        assert_eq!(made.0.heights, [62]);
        assert_eq!(pixel(&made, 0, 1, 2), [0, 0, 255, 128]);
    }

    #[test]
    fn a_map_with_nothing_on_it_has_no_planes() {
        for empty in [Record::new(0), record(&[])] {
            let (made, pixels) = planes(&empty, &PALETTE);
            assert!(made.heights.is_empty() && pixels.is_empty());
            assert_eq!(made.top(), 0.0);
        }
    }

    #[test]
    fn every_height_of_a_wild_map_has_a_place() {
        let mut wild = record(&[]);
        for at in 0..CELLS {
            wild.layers[LAND].heights[at] = (at * 16) as u16;
            wild.layers[LAND].colours[at] = 1;
        }
        let (made, pixels) = planes(&wild, &PALETTE);
        assert_eq!(made.heights.len(), 128);
        assert_eq!(made.heights.last(), Some(&HIGHEST));
        let [width, height] = made.size();
        assert_eq!(pixels.len(), (width * height * 4) as usize);
        let parts = (0..128).flat_map(|plane| made.corners(plane)).flatten();
        assert!(parts.into_iter().all(|edge| (0.0..1.0).contains(&edge)));
    }

    #[test]
    fn a_picture_lies_as_the_ground_does() {
        let made = Hologram {
            heights: vec![1, 2, 3],
            grid: [2, 2],
        };
        let near = |a: [f32; 2], b: [f32; 2]| (0..2).all(|i| (a[i] - b[i]).abs() < 0.001);
        for (corner, ground) in made.corners(1).into_iter().zip(GROUND) {
            assert!(near(corner, [0.5 + ground[0] / 2.0, ground[1] / 2.0]));
        }
    }
}
