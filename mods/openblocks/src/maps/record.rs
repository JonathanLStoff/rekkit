use super::squeeze::{squeeze, unsqueeze};

pub const SIDE: usize = 64;
pub const CELLS: usize = SIDE * SIDE;
pub const MAX_SCALE: u8 = 4;
pub const GROUND_ALPHA: i8 = -1;
pub const LIQUID_ALPHA: i8 = -128;
pub const GROUND: usize = 0;
pub const LIQUID: usize = 1;

const COLOURS: u8 = 64;
const MOST_LAYERS: usize = 8;
const LONGEST_NAME: usize = 1024;
const VERSION: u8 = 1;
const LAYER: usize = 1 + 3 * CELLS;

pub fn scale(saved: i64) -> u8 {
    saved.clamp(0, i64::from(MAX_SCALE)) as u8
}

pub fn blocks_per_pixel(scale: u8) -> usize {
    1 << scale.min(MAX_SCALE)
}

pub fn pixels_per_chunk(scale: u8) -> usize {
    16 / blocks_per_pixel(scale)
}

pub fn chunks_per_side(scale: u8) -> usize {
    SIDE / pixels_per_chunk(scale)
}

pub fn chunks(scale: u8) -> usize {
    chunks_per_side(scale).pow(2)
}

pub fn blocks_per_side(scale: u8) -> usize {
    SIDE * blocks_per_pixel(scale)
}

pub fn chunk_corner(at: i32) -> i32 {
    at >> 4 << 4
}

pub fn coverage(centre: i32, scale: u8) -> [i32; 2] {
    let half = blocks_per_side(scale) as i32 / 2;
    [centre.saturating_sub(half), centre.saturating_add(half - 1)]
}

pub fn cell(x: usize, y: usize) -> usize {
    y * SIDE + x
}

pub fn height(y: i32) -> u16 {
    y.clamp(0, u16::MAX.into()) as u16
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub alpha: i8,
    pub heights: Vec<u16>,
    pub colours: Vec<u8>,
}

impl Layer {
    pub fn new(alpha: i8) -> Self {
        Self {
            alpha,
            heights: vec![0; CELLS],
            colours: vec![0; CELLS],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub dimension: String,
    pub centre: [i32; 2],
    pub scale: u8,
    pub layers: Vec<Layer>,
}

impl Record {
    pub fn new(scale: u8) -> Self {
        Self {
            scale: scale.min(MAX_SCALE),
            ..Self::default()
        }
    }

    pub fn reset(&mut self, dimension: &str, x: i32, z: i32) {
        self.centre = [x, z].map(chunk_corner);
        self.dimension = dimension.into();
        self.two_layers();
    }

    pub fn two_layers(&mut self) {
        self.layers.truncate(2);
        for alpha in [GROUND_ALPHA, LIQUID_ALPHA].iter().skip(self.layers.len()) {
            self.layers.push(Layer::new(*alpha));
        }
        self.layers[GROUND].alpha = GROUND_ALPHA;
        self.layers[LIQUID].alpha = LIQUID_ALPHA;
    }

    pub fn coverage(&self) -> [[i32; 2]; 2] {
        self.centre.map(|centre| coverage(centre, self.scale))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut raw = vec![VERSION, self.scale];
        for part in self.centre {
            raw.extend(part.to_be_bytes());
        }
        let name = self.dimension.as_bytes();
        let name = name.get(..LONGEST_NAME).unwrap_or(name);
        raw.extend((name.len() as u16).to_be_bytes());
        raw.extend(name);
        raw.push(self.layers.len().min(MOST_LAYERS) as u8);
        for layer in self.layers.iter().take(MOST_LAYERS) {
            raw.push(layer.alpha as u8);
            raw.extend(layer.heights.iter().map(|height| (height >> 8) as u8));
            raw.extend(layer.heights.iter().map(|height| *height as u8));
            raw.extend(&layer.colours);
        }
        squeeze(&raw)
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let most = 64 + LONGEST_NAME + MOST_LAYERS * LAYER;
        let raw = unsqueeze(bytes, most)?;
        let (&[version, saved, centre @ .., long, short], rest) = raw.split_first_chunk::<12>()?;
        if version != VERSION {
            return None;
        }
        let part = |at: usize| Some(i32::from_be_bytes(*centre.get(at..)?.first_chunk()?));
        let centre = [part(0)?, part(4)?].map(chunk_corner);
        let (name, rest) = rest.split_at_checked(u16::from_be_bytes([long, short]).into())?;
        let (&count, layers) = rest.split_first()?;
        if usize::from(count) > MOST_LAYERS || layers.len() != usize::from(count) * LAYER {
            return None;
        }
        Some(Self {
            dimension: str::from_utf8(name).ok()?.into(),
            centre,
            scale: saved.min(MAX_SCALE),
            layers: layers.as_chunks().0.iter().map(layer).collect(),
        })
    }
}

fn layer(raw: &[u8; LAYER]) -> Layer {
    let (alpha, planes) = (raw[0], &raw[1..]);
    let (high, rest) = planes.split_at(CELLS);
    let (low, colours) = rest.split_at(CELLS);
    let heights = high.iter().zip(low);
    Layer {
        alpha: alpha as i8,
        heights: heights
            .map(|(high, low)| u16::from_be_bytes([*high, *low]))
            .collect(),
        colours: colours
            .iter()
            .map(|colour| if *colour < COLOURS { *colour } else { 0 })
            .collect(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State<T> {
    Invalid,
    Empty,
    Stub,
    Valid(T),
}

impl<T> State<T> {
    pub fn valid(self) -> Option<T> {
        match self {
            Self::Valid(record) => Some(record),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sizes_of_every_scale() {
        for (scale, pixel, per_chunk, side, all, blocks) in [
            (0, 1, 16, 4, 16, 64),
            (1, 2, 8, 8, 64, 128),
            (2, 4, 4, 16, 256, 256),
            (3, 8, 2, 32, 1024, 512),
            (4, 16, 1, 64, 4096, 1024),
        ] {
            assert_eq!(blocks_per_pixel(scale), pixel);
            assert_eq!(pixels_per_chunk(scale), per_chunk);
            assert_eq!(chunks_per_side(scale), side);
            assert_eq!(chunks(scale), all);
            assert_eq!(blocks_per_side(scale), blocks);
            let half = blocks as i32 / 2;
            assert_eq!(coverage(-16, scale), [-16 - half, -16 + half - 1]);
        }
        assert_eq!(chunks(200), 4096);
        assert_eq!([-5, 0, 3, 4, 300].map(scale), [0, 0, 3, 4, 4]);
    }

    #[test]
    fn deep_ground_is_0_and_high_ground_stays() {
        assert_eq!(
            [-64, -1, 0, 255, 256, 319].map(height),
            [0, 0, 0, 255, 256, 319]
        );
    }

    #[test]
    fn a_new_record_has_no_layers_and_a_reset_one_two() {
        let mut record = Record::new(9);
        assert_eq!((record.scale, record.layers.len()), (4, 0));
        record.reset("minecraft:the_nether", -1, 31);
        assert_eq!(record.centre, [-16, 16]);
        assert_eq!(record.dimension, "minecraft:the_nether");
        let alphas: Vec<_> = record.layers.iter().map(|layer| layer.alpha).collect();
        assert_eq!(alphas, [-1, -128]);
        assert_eq!(record.coverage(), [[-528, 495], [-496, 527]]);
    }

    #[test]
    fn a_reset_keeps_what_was_drawn() {
        let mut record = Record::new(0);
        record.reset("minecraft:overworld", 0, 0);
        record.layers[LIQUID].colours[cell(3, 2)] = 12;
        record.reset("minecraft:overworld", 100, 100);
        assert_eq!(record.layers[LIQUID].colours[131], 12);
        assert_eq!(record.centre, [96, 96]);
    }

    fn drawn() -> Record {
        let mut record = Record::new(2);
        record.reset("minecraft:overworld", -200, 5000);
        for at in 0..CELLS {
            record.layers[GROUND].heights[at] = (at % 320) as u16;
            record.layers[GROUND].colours[at] = (at % 62) as u8;
        }
        record.layers[LIQUID].heights[7] = 62;
        record
    }

    #[test]
    fn a_record_is_read_as_it_was_written() {
        for record in [Record::new(3), Record::default(), drawn()] {
            assert_eq!(Record::from_bytes(&record.to_bytes()), Some(record));
        }
    }

    #[test]
    fn a_damaged_record_is_none() {
        let bytes = drawn().to_bytes();
        for end in (0..bytes.len()).step_by(97) {
            assert_eq!(Record::from_bytes(&bytes[..end]), None);
        }
        let mut raw = unsqueeze(&bytes, 1 << 20).unwrap();
        raw.push(0);
        assert_eq!(Record::from_bytes(&squeeze(&raw)), None);
        raw.pop();
        raw[0] = 9;
        assert_eq!(Record::from_bytes(&squeeze(&raw)), None);
    }

    #[test]
    fn odd_values_are_put_right() {
        let mut raw = unsqueeze(&drawn().to_bytes(), 1 << 20).unwrap();
        raw[1] = 77;
        raw[5] = 0x0F;
        *raw.last_mut().unwrap() = 255;
        let record = Record::from_bytes(&squeeze(&raw)).unwrap();
        assert_eq!(record.scale, 4);
        assert_eq!(record.centre[0] % 16, 0);
        assert_eq!(record.layers[LIQUID].colours[CELLS - 1], 0);
    }

    #[test]
    fn only_a_valid_state_has_a_record() {
        assert_eq!(State::Valid(1).valid(), Some(1));
        for none in [State::Invalid, State::Empty, State::<i32>::Stub] {
            assert_eq!(none.valid(), None);
        }
    }
}
