use crate::age::spec::{AgeSpec, BlockKind, BlockRef, Gradient, Stop, AIR};

pub const DANGLING: i32 = 50;
pub const GRADIENT_TICKS: f32 = 12000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Wavelength,
    Phase,
    Angle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cond {
    AtLeast(f32),
    Below(f32),
}

impl Cond {
    pub fn holds(self, value: f32) -> bool {
        match self {
            Cond::AtLeast(limit) => value >= limit,
            Cond::Below(limit) => value < limit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shift {
    pub when: Cond,
    pub add: f32,
}

#[derive(Debug)]
pub struct AgeBuilder {
    pub spec: AgeSpec,
    colour: Option<[f32; 3]>,
    gradient: Option<Gradient>,
    sunset: Option<Gradient>,
    wavelength: Option<f32>,
    phase: Option<f32>,
    angle: Option<f32>,
    blocks: Vec<BlockRef>,
    biomes: Vec<String>,
    rng: u64,
}

impl AgeBuilder {
    pub fn new(seed: i64) -> Self {
        Self {
            spec: AgeSpec {
                seed,
                ..AgeSpec::default()
            },
            colour: None,
            gradient: None,
            sunset: None,
            wavelength: None,
            phase: None,
            angle: None,
            blocks: Vec::new(),
            biomes: Vec::new(),
            rng: seed as u64,
        }
    }

    fn next_bits(&mut self) -> u64 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) >> 40
    }

    pub fn unit(&mut self) -> f32 {
        self.next_bits() as f32 / 16_777_216.0
    }

    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_bits() * u64::from(n)) >> 24) as u32
    }

    pub fn add_instability(&mut self, amount: i32) {
        self.spec.instability += amount;
    }

    pub fn add_instability_by_count(&mut self, id: &str, cost: fn(usize) -> i32) {
        let count = self.occurrences(id) + 1;
        self.spec.instability += cost(count);
    }

    pub fn occurrences(&self, id: &str) -> usize {
        self.spec
            .symbols
            .iter()
            .filter(|s| s.as_str() == id)
            .count()
    }

    fn slot(&mut self, key: Key) -> &mut Option<f32> {
        match key {
            Key::Wavelength => &mut self.wavelength,
            Key::Phase => &mut self.phase,
            Key::Angle => &mut self.angle,
        }
    }

    pub fn push_value(&mut self, key: Key, own: f32, lift: Option<Shift>, fold: Option<Shift>) {
        let value = match self.slot(key).take() {
            None => own,
            Some(prev) => {
                let start = match lift {
                    Some(shift) if shift.when.holds(prev) => own + shift.add,
                    _ => own,
                };
                let mean = (start + prev) / 2.0;
                match fold {
                    Some(shift) if shift.when.holds(mean) => mean + shift.add,
                    _ => mean,
                }
            }
        };
        *self.slot(key) = Some(value);
    }

    pub fn take_value(&mut self, key: Key) -> Option<f32> {
        self.slot(key).take()
    }

    pub fn take_value_or_random(&mut self, key: Key, random: fn(f32) -> f32) -> f32 {
        match self.slot(key).take() {
            Some(value) => value,
            None => {
                let r = self.unit();
                random(r)
            }
        }
    }

    pub fn push_colour(&mut self, own: [f32; 3]) {
        self.colour = Some(match self.colour.take() {
            None => own,
            Some(prev) => [
                (prev[0] + own[0]) / 2.0,
                (prev[1] + own[1]) / 2.0,
                (prev[2] + own[2]) / 2.0,
            ],
        });
    }

    pub fn take_colour(&mut self) -> Option<[f32; 3]> {
        self.colour.take()
    }

    pub fn push_gradient(&mut self) {
        let factor = self.wavelength.take().unwrap_or(1.0);
        let mut gradient = self.gradient.take().unwrap_or_default();
        if let Some(colour) = self.colour.take() {
            gradient.stops.push(Stop {
                colour,
                ticks: factor * GRADIENT_TICKS,
            });
        }
        self.gradient = Some(gradient);
    }

    pub fn take_gradient(&mut self) -> Option<Gradient> {
        self.gradient.take()
    }

    pub fn push_sunset(&mut self) {
        let colour = self.colour.take();
        let mut gradient = self.gradient.take().unwrap_or_default();
        if gradient.stops.is_empty() {
            if let Some(colour) = colour {
                gradient.stops.push(Stop {
                    colour,
                    ticks: GRADIENT_TICKS,
                });
            }
        }
        let mut sunset = self.sunset.take().unwrap_or_default();
        sunset.stops.extend(gradient.stops);
        self.sunset = Some(sunset);
    }

    pub fn take_sunset(&mut self) -> Option<Gradient> {
        self.sunset.take()
    }

    pub fn push_block(&mut self, block: BlockRef) {
        self.blocks.push(block);
    }

    pub fn push_no_sea(&mut self) {
        self.push_block(BlockRef::new(AIR, 0, &[BlockKind::Sea]));
    }

    pub fn take_block(&mut self, kind: BlockKind) -> Option<BlockRef> {
        let at = self.blocks.iter().position(|block| block.allows(kind))?;
        Some(self.blocks.remove(at))
    }

    pub fn push_biome(&mut self, id: &str) {
        self.biomes.push(id.to_string());
    }

    pub fn take_biomes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.biomes)
    }

    pub fn biome_count(&self) -> usize {
        self.biomes.len()
    }

    pub fn keep_biomes(&mut self, count: usize) {
        self.biomes.truncate(count);
    }

    pub fn clear_modifiers(&mut self) {
        self.colour = None;
        self.gradient = None;
        self.sunset = None;
        self.wavelength = None;
        self.phase = None;
        self.angle = None;
        self.blocks.clear();
    }

    pub fn finish(mut self) -> AgeSpec {
        let values = [
            self.colour.is_some(),
            self.gradient.is_some(),
            self.sunset.is_some(),
            self.wavelength.is_some(),
            self.phase.is_some(),
            self.angle.is_some(),
        ]
        .into_iter()
        .filter(|&pending| pending)
        .count() as i32;
        let blocks = self.blocks.len() as i32;
        self.spec.instability += DANGLING * (values + blocks);
        self.spec
    }
}
