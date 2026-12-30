//! How the world becomes a map (`MapDataBuilder`): which chunks a map still needs, which of them
//! comes next, and what a pixel shows of the columns under it.

use std::collections::BTreeSet;

use super::record::{
    blocks_per_pixel, cell, chunks, chunks_per_side, height, pixels_per_chunk, Record, GROUND,
    LIQUID, SIDE,
};

/// The colours a pixel may have, 0 for nothing.
const COLOURS: usize = 64;

// ---- progress --------------------------------------------------------------

/// One bit for each chunk of a map, set when it is drawn (`BitSet`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bits(Vec<u8>);

impl Bits {
    /// All clear, one for each chunk of a map of this scale.
    pub fn new(scale: u8) -> Self {
        Self(vec![0; chunks(scale).div_ceil(8)])
    }

    /// Saved bits. More than the largest map has are cut off.
    pub fn from_bytes(mut bytes: Vec<u8>) -> Self {
        bytes.truncate(chunks(super::record::MAX_SCALE).div_ceil(8));
        Self(bytes)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// False for a bit there is not.
    pub fn is_set(&self, bit: usize) -> bool {
        let byte = self.0.get(bit / 8);
        byte.is_some_and(|byte| byte & 1 << (bit % 8) != 0)
    }

    pub fn set(&mut self, bit: usize) {
        if let Some(byte) = self.0.get_mut(bit / 8) {
            *byte |= 1 << (bit % 8);
        }
    }

    /// `resizeIfNeeded`: bits too few for the map begin anew, others stay.
    pub fn fit(&mut self, scale: u8) {
        if self.0.len() < chunks(scale).div_ceil(8) {
            *self = Self::new(scale);
        }
    }
}

// ---- jobs ------------------------------------------------------------------

/// One chunk that is still to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub chunk: [i32; 2],
    /// The pixel of the chunk's corner, x and y.
    pub corner: [usize; 2],
    pub bit: usize,
}

/// `createJobs`: the chunks of a map whose bit is not set, in the order of the bits: along z, then
/// along x.
pub fn jobs(record: &Record, done: &Bits) -> Vec<Job> {
    let side = chunks_per_side(record.scale);
    let pixels = pixels_per_chunk(record.scale);
    let [first_x, first_z] = record.centre.map(|centre| (centre >> 4) - side as i32 / 2);
    let all = (0..side).flat_map(|x| (0..side).map(move |z| (x, z)));
    all.enumerate()
        .filter(|(bit, _)| !done.is_set(*bit))
        .map(|(bit, (x, z))| Job {
            chunk: [
                first_x.saturating_add(x as i32),
                first_z.saturating_add(z as i32),
            ],
            corner: [x * pixels, z * pixels],
            bit,
        })
        .collect()
}

/// `doNextChunk`: the job whose chunk's middle is nearest to the block `at`, of those that are
/// loaded. None when no chunk is.
pub fn next_job(
    mut jobs: Vec<Job>,
    at: [i32; 2],
    is_loaded: impl Fn([i32; 2]) -> bool,
) -> Option<Job> {
    jobs.sort_by_key(|job| {
        let off = [0, 1].map(|i| i64::from(job.chunk[i]) * 16 + 8 - i64::from(at[i]));
        off[0]
            .saturating_mul(off[0])
            .saturating_add(off[1].saturating_mul(off[1]))
    });
    jobs.into_iter().find(|job| is_loaded(job.chunk))
}

// ---- what a pixel shows ----------------------------------------------------

/// What a map sees of a block. The colours are the game's own for maps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seen {
    /// Air, a block without a colour, or one the settings hide.
    #[default]
    Nothing,
    Ground(u8),
    Liquid(u8),
}

/// The height and the colour of the ground of a column, and of the liquid over it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Column {
    pub ground: Option<(u16, u8)>,
    pub liquid: Option<(u16, u8)>,
}

/// Looks down a column, from the block `top` to the block `bottom`, until the ground.
pub fn column(top: i32, bottom: i32, seen: impl Fn(i32) -> Seen) -> Column {
    let mut found = Column::default();
    for y in (bottom..=top).rev() {
        match seen(y) {
            Seen::Nothing => {}
            Seen::Ground(colour) => {
                found.ground = Some((height(y), colour));
                break;
            }
            Seen::Liquid(colour) => {
                found.liquid.get_or_insert((height(y), colour));
            }
        }
    }
    found
}

/// Heights and colours of one pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pixel {
    pub ground: (u16, u8),
    pub liquid: (u16, u8),
}

/// `BlockCount.average`: the columns under a pixel as one. The liquid shows only where more than
/// half of them have some.
pub fn average(columns: &[Column]) -> Pixel {
    let grounds: Vec<_> = columns.iter().filter_map(|column| column.ground).collect();
    let liquids: Vec<_> = columns.iter().filter_map(|column| column.liquid).collect();
    let mut pixel = Pixel {
        // A column without ground counts as one of height 0.
        ground: (mean(&grounds, columns.len()), commonest(&grounds)),
        ..Pixel::default()
    };
    if liquids.len() > columns.len() / 2 {
        pixel.liquid = (mean(&liquids, liquids.len()), commonest(&liquids));
    }
    pixel
}

fn mean(found: &[(u16, u8)], count: usize) -> u16 {
    let sum: usize = found.iter().map(|(height, _)| usize::from(*height)).sum();
    u16::try_from(sum / count.max(1)).unwrap_or(u16::MAX)
}

/// The lowest of the commonest colours; 0 if there is none.
fn commonest(found: &[(u16, u8)]) -> u8 {
    let mut counts = [0; COLOURS];
    for (_, colour) in found {
        if let Some(count) = counts.get_mut(usize::from(*colour)) {
            *count += 1;
        }
    }
    let mut best = 0;
    for (colour, count) in counts.iter().enumerate() {
        if *count > counts[best] {
            best = colour;
        }
    }
    best as u8
}

/// `ChunkJob.mapChunk`: draws a chunk into a record. `column` gives a column by its x and z in the
/// chunk, 0 to 15.
pub fn draw_chunk(record: &mut Record, job: &Job, column: impl Fn(usize, usize) -> Column) {
    // A record that was missing has none yet; the original fails here.
    record.two_layers();
    let blocks = blocks_per_pixel(record.scale);
    let pixels = pixels_per_chunk(record.scale);
    let mut under = Vec::with_capacity(blocks * blocks);
    for x in 0..pixels {
        for y in 0..pixels {
            under.clear();
            let all = (0..blocks * blocks).map(|i| (i / blocks, i % blocks));
            under.extend(all.map(|(dx, dz)| column(x * blocks + dx, y * blocks + dz)));
            let pixel = average(&under);
            let [map_x, map_y] = [job.corner[0] + x, job.corner[1] + y];
            if map_x >= SIDE || map_y >= SIDE {
                continue;
            }
            let at = cell(map_x, map_y);
            for (layer, (height, colour)) in [(GROUND, pixel.ground), (LIQUID, pixel.liquid)] {
                record.layers[layer].heights[at] = height;
                record.layers[layer].colours[at] = colour;
            }
        }
    }
}

// ---- hidden blocks ---------------------------------------------------------

/// The blocks the setting `cartographer.blockBlacklist` hides, by id, and what is wrong with it.
/// The game writes its ids small, the setting's own examples do not. The numbers blocks had once
/// (`id:3`) name nothing any more.
pub fn hidden_blocks(setting: &[String]) -> (BTreeSet<String>, Vec<String>) {
    let mut hidden = BTreeSet::new();
    let mut wrong = Vec::new();
    for entry in setting {
        match entry.split_once(':') {
            Some((name, block)) if !name.is_empty() && !block.is_empty() && name != "id" => {
                hidden.insert(entry.to_lowercase());
            }
            _ => wrong.push(format!(
                "'{entry}' in cartographer.blockBlacklist is no block's id"
            )),
        }
    }
    (hidden, wrong)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(scale: u8, x: i32, z: i32) -> Record {
        let mut record = Record::new(scale);
        record.reset("minecraft:overworld", x, z);
        record
    }

    fn ground(height: u16, colour: u8) -> Column {
        Column {
            ground: Some((height, colour)),
            liquid: None,
        }
    }

    fn sea(height: u16, top: u16) -> Column {
        Column {
            ground: Some((height, 2)),
            liquid: Some((top, 12)),
        }
    }

    #[test]
    fn jobs_come_in_the_order_of_the_bits() {
        let all = jobs(&map(0, 5, -5), &Bits::new(0));
        assert_eq!(all.len(), 16);
        assert_eq!(
            all[0],
            Job {
                chunk: [-2, -3],
                corner: [0, 0],
                bit: 0
            }
        );
        assert_eq!(
            all[1],
            Job {
                chunk: [-2, -2],
                corner: [0, 16],
                bit: 1
            }
        );
        assert_eq!(
            all[15],
            Job {
                chunk: [1, 0],
                corner: [48, 48],
                bit: 15
            }
        );
        let largest = jobs(&map(4, 0, 0), &Bits::new(4));
        assert_eq!(largest.len(), 4096);
        assert_eq!(
            largest[4095],
            Job {
                chunk: [31, 31],
                corner: [63, 63],
                bit: 4095
            }
        );
    }

    #[test]
    fn mapping_goes_on_with_the_bits_that_are_clear() {
        let mut done = Bits::new(0);
        (0..15).for_each(|bit| done.set(bit));
        let saved = Bits::from_bytes(done.bytes().to_vec());
        let left = jobs(&map(0, 0, 0), &saved);
        assert_eq!(left.iter().map(|job| job.bit).collect::<Vec<_>>(), [15]);
        done.set(15);
        assert!(jobs(&map(0, 0, 0), &done).is_empty());
    }

    #[test]
    fn bits_too_few_begin_anew_and_others_stay() {
        let mut bits = Bits::new(0);
        bits.set(3);
        bits.set(9999);
        bits.fit(0);
        assert!(bits.is_set(3) && !bits.is_set(4) && !bits.is_set(9999));
        bits.fit(2);
        assert_eq!(bits, Bits::new(2));
        assert_eq!(Bits::from_bytes(vec![0; 9999]).bytes().len(), 512);
    }

    #[test]
    fn the_nearest_loaded_chunk_comes_first() {
        let all = jobs(&map(0, 0, 0), &Bits::new(0));
        let near = |loaded: fn([i32; 2]) -> bool| {
            next_job(all.clone(), [20, 3], loaded).map(|job| job.chunk)
        };
        assert_eq!(near(|_| true), Some([1, 0]));
        assert_eq!(near(|chunk| chunk != [1, 0]), Some([1, -1]));
        assert_eq!(near(|_| false), None);
        assert_eq!(next_job(vec![], [0, 0], |_| true), None);
    }

    #[test]
    fn a_column_ends_at_its_ground() {
        let world = |y| match y {
            70 => Seen::Liquid(12),
            60 => Seen::Liquid(4),
            50 => Seen::Ground(11),
            40 => Seen::Liquid(12),
            _ => Seen::Nothing,
        };
        let found = column(319, -64, world);
        assert_eq!(
            found,
            Column {
                ground: Some((50, 11)),
                liquid: Some((70, 12))
            }
        );
        assert_eq!(column(49, 41, world), Column::default());
        // Liquid without any ground below, and ground deeper than the original's world.
        assert_eq!(
            column(45, 0, world),
            Column {
                ground: None,
                liquid: Some((40, 12))
            }
        );
        let deep = column(319, -64, |y| {
            if y == -50 {
                Seen::Ground(6)
            } else {
                Seen::Nothing
            }
        });
        assert_eq!(deep, ground(0, 6));
        let high = column(319, -64, |_| Seen::Ground(8));
        assert_eq!(high, ground(319, 8));
    }

    #[test]
    fn the_ground_is_the_mean_height_and_the_commonest_colour() {
        let four = [
            ground(10, 7),
            ground(11, 3),
            ground(11, 7),
            Column::default(),
        ];
        assert_eq!(average(&four).ground, (8, 7));
        let tie = [ground(1, 9), ground(1, 9), ground(1, 4), ground(1, 4)];
        assert_eq!(average(&tie).ground, (1, 4));
        assert_eq!(average(&[Column::default()]), Pixel::default());
    }

    #[test]
    fn liquid_shows_when_more_than_half_has_it() {
        let half = [sea(50, 62), sea(50, 62), ground(70, 1), ground(70, 1)];
        assert_eq!(average(&half).liquid, (0, 0));
        let more = [sea(50, 62), sea(50, 62), sea(50, 65), ground(70, 1)];
        assert_eq!(
            average(&more),
            Pixel {
                ground: (55, 2),
                liquid: (63, 12)
            }
        );
        assert_eq!(average(&[sea(50, 62)]).liquid, (62, 12));
    }

    #[test]
    fn a_chunk_goes_to_its_own_pixels() {
        let mut record = map(1, 0, 0);
        record.layers.clear();
        let job = jobs(&map(1, 0, 0), &Bits::new(1))[9];
        assert_eq!((job.chunk, job.corner), ([-3, -3], [8, 8]));
        draw_chunk(&mut record, &job, |x, z| ground(x as u16, z as u8 / 2 + 1));
        let layer = &record.layers[GROUND];
        assert_eq!(
            layer.colours.iter().filter(|colour| **colour != 0).count(),
            64
        );
        // The pixel's x goes with the world's x, its y with z.
        assert_eq!(layer.heights[cell(8 + 7, 8)], 14);
        assert_eq!(layer.colours[cell(8, 8 + 7)], 8);
        assert_eq!(layer.colours[cell(7, 8)], 0);
        assert_eq!(record.layers[LIQUID].colours, vec![0; 4096]);
    }

    #[test]
    fn hidden_blocks_are_ids() {
        let setting = ["Natura:Cloud", "id:3", "stone", ":x"].map(String::from);
        let (hidden, wrong) = hidden_blocks(&setting);
        assert_eq!(hidden.into_iter().collect::<Vec<_>>(), ["natura:cloud"]);
        assert_eq!(wrong.len(), 3);
    }
}
