//! The air's own movement (`EntityHangGlider.getNoise`): where a glider rises.
//!
//! The original seeds its noise with the day of the year, not with the world: the same everywhere on
//! one real day, elsewhere on the next. The server names the day, so both sides agree.

use std::num::Wrapping;

/// Blocks of the world to one of the noise.
const WIDE: f32 = 20.0;
/// Above this a thermal reaches higher, and rain does not stop it.
const STRONG: f64 = 0.7;
const LOWEST: f64 = 70.0;
const HIGHEST: f64 = 136.0;
const STRONG_HIGHER: f64 = 100.0;
const DAY: i64 = 24_000;
/// What rain makes of the air.
const RAIN: f64 = -0.5;

/// `java.util.Random`.
struct Random(Wrapping<i64>);

impl Random {
    const FACTOR: i64 = 0x5_DEEC_E66D;
    const MASK: i64 = (1 << 48) - 1;

    fn new(seed: i64) -> Self {
        Self(Wrapping((seed ^ Self::FACTOR) & Self::MASK))
    }

    #[expect(clippy::cast_possible_truncation, reason = "as in Java")]
    fn next(&mut self, bits: u32) -> i32 {
        self.0 = (self.0 * Wrapping(Self::FACTOR) + Wrapping(11)) & Wrapping(Self::MASK);
        (self.0 .0 >> (48 - bits)) as i32
    }

    fn next_double(&mut self) -> f64 {
        let high = i64::from(self.next(26)) << 27;
        let all = high + i64::from(self.next(27));
        #[expect(clippy::cast_precision_loss, reason = "53 bits fit")]
        let all = all as f64;
        all / (1_i64 << 53) as f64
    }

    /// `nextInt(below)` for a `below` over 0.
    fn next_int(&mut self, below: i32) -> i32 {
        if below & (below - 1) == 0 {
            #[expect(clippy::cast_possible_truncation, reason = "less than `below`")]
            return ((i64::from(below) * i64::from(self.next(31))) >> 31) as i32;
        }
        loop {
            let bits = self.next(31);
            let value = bits % below;
            if bits
                .checked_sub(value)
                .and_then(|v| v.checked_add(below - 1))
                .is_some()
            {
                return value;
            }
        }
    }
}

/// The game's simplex noise in two dimensions.
#[derive(Clone, Debug)]
struct Layer([u8; 256]);

const TOWARDS: [[f64; 2]; 12] = [
    [1.0, 1.0],
    [-1.0, 1.0],
    [1.0, -1.0],
    [-1.0, -1.0],
    [1.0, 0.0],
    [-1.0, 0.0],
    [1.0, 0.0],
    [-1.0, 0.0],
    [0.0, 1.0],
    [0.0, -1.0],
    [0.0, 1.0],
    [0.0, -1.0],
];

impl Layer {
    fn new(random: &mut Random) -> Self {
        // Offsets the two-dimensional noise never uses.
        for _ in 0..3 {
            random.next_double();
        }
        let mut table: [u8; 256] = std::array::from_fn(|i| u8::try_from(i).unwrap_or(0));
        for i in 0..256_usize {
            let left = i32::try_from(256 - i).unwrap_or(1);
            let other = i + usize::try_from(random.next_int(left)).unwrap_or(0);
            table.swap(i, other);
        }
        Self(table)
    }

    fn table(&self, at: i64) -> i64 {
        let at = usize::try_from(at & 255).unwrap_or(0);
        i64::from(self.0[at])
    }

    /// Within -1 and 1.
    fn at(&self, x: f64, z: f64) -> f64 {
        let root = 3.0_f64.sqrt();
        let skew = 0.5 * (root - 1.0);
        let back = (3.0 - root) / 6.0;
        let along = (x + z) * skew;
        let (i, j) = (cell(x + along), cell(z + along));
        #[expect(clippy::cast_precision_loss, reason = "a cell of the world")]
        let (fi, fj) = (i as f64, j as f64);
        let shift = (fi + fj) * back;
        let (x0, z0) = (x - (fi - shift), z - (fj - shift));
        let (di, dj) = if x0 > z0 { (1, 0) } else { (0, 1) };
        #[expect(clippy::cast_precision_loss, reason = "0 or 1")]
        let (x1, z1) = (x0 - di as f64 + back, z0 - dj as f64 + back);
        let (x2, z2) = (x0 - 1.0 + 2.0 * back, z0 - 1.0 + 2.0 * back);
        let corner = |i: i64, j: i64, x: f64, z: f64| {
            let near = 0.5 - x * x - z * z;
            if near < 0.0 {
                return 0.0;
            }
            // The table is not wrapped after the first step in the original either: its second
            // half repeats the first.
            let towards = self.table((i & 255) + self.table(j)) % 12;
            let [a, b] = TOWARDS[usize::try_from(towards).unwrap_or(0)];
            near * near * near * near * (a * x + b * z)
        };
        let sum =
            corner(i, j, x0, z0) + corner(i + di, j + dj, x1, z1) + corner(i + 1, j + 1, x2, z2);
        70.0 * sum
    }
}

/// The game's quick floor: one lower at a whole number below or at 0.
#[expect(clippy::cast_possible_truncation, reason = "as in Java")]
fn cell(at: f64) -> i64 {
    if at > 0.0 {
        at as i64
    } else {
        at as i64 - 1
    }
}

/// The thermals of one day.
#[derive(Clone, Debug)]
pub struct Thermals {
    day: i32,
    layers: [Layer; 2],
}

/// The air around a player, as the game says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    pub at: [f64; 3],
    /// The world's time of day; it may count on over the days.
    pub time: i64,
    pub overworld: bool,
    pub raining: bool,
    /// Whether anything falls from the sky in this biome when it rains; snow counts.
    pub wet_biome: bool,
}

impl Thermals {
    /// `day` is the day of the year, 1 to 366.
    pub fn new(day: i32) -> Self {
        let mut random = Random::new(day.into());
        let layers = [Layer::new(&mut random), Layer::new(&mut random)];
        Self { day, layers }
    }

    pub fn day(&self) -> i32 {
        self.day
    }

    /// The noise over a place, within -0.75 and 0.75.
    #[expect(clippy::cast_possible_truncation, reason = "as in Java")]
    pub fn over(&self, x: f64, z: f64) -> f64 {
        let [x, z] = [x, z].map(|v| f64::from(v as f32 / WIDE));
        let [fine, wide] = &self.layers;
        (fine.at(x, z) + wide.at(x / 2.0, z / 2.0) * 2.0) / 4.0
    }

    /// How the air moves around a player: up above 0, down below.
    pub fn noise(&self, air: &Air) -> f64 {
        noise(self.over(air.at[0], air.at[2]), air)
    }
}

/// The noise `over` a place, as it is in this height, at this time and in this weather.
fn noise(over: f64, air: &Air) -> f64 {
    if !air.overworld {
        return 0.0;
    }
    let strong = over > STRONG;
    if air.raining && !strong {
        return if air.wet_biome { RAIN } else { 0.0 };
    }
    over * height(air.at[1], strong) * daylight(air.time)
}

fn height(y: f64, strong: bool) -> f64 {
    let higher = if strong { STRONG_HIGHER } else { 0.0 };
    let from_below = ((y - LOWEST).max(0.0) / 40.0).min(1.0);
    let from_above = ((HIGHEST + higher - y).max(0.0) / (26.0 + higher / 4.0)).min(1.0);
    from_below * from_above
}

fn daylight(time: i64) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "less than a day")]
    let time = time.rem_euclid(DAY) as f64;
    let morning = (time / 1000.0).min(1.0);
    let evening = ((12_000.0 - time).max(0.0) / 1000.0).min(1.0);
    morning * evening
}

/// The day of the year, 1 to 366, so many seconds after the start of 1970 (UTC).
pub fn day_of_year(seconds: u64) -> i32 {
    let mut days = seconds / 86_400;
    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let long = if leap { 366 } else { 365 };
        if days < long {
            return i32::try_from(days + 1).unwrap_or(1);
        }
        days -= long;
        year += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: Air = Air {
        at: [0.0, 110.0, 0.0],
        time: 6000,
        overworld: true,
        raining: false,
        wet_biome: true,
    };

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn the_random_is_javas() {
        // `new Random(42)`: nextInt(10) gives 0, 3, 8, 4, 0; `new Random(0)`: nextInt(16) and
        // nextDouble.
        let mut random = Random::new(42);
        let five: Vec<i32> = (0..5).map(|_| random.next_int(10)).collect();
        assert_eq!(five, [0, 3, 8, 4, 0]);
        assert!(near(Random::new(0).next_double(), 0.730_967_787_376_657));
        assert_eq!(Random::new(0).next_int(16), 11);
    }

    #[test]
    fn a_layers_table_has_each_number_once() {
        let mut table = Layer::new(&mut Random::new(200)).0;
        table.sort_unstable();
        assert!(table.iter().enumerate().all(|(i, &v)| i == usize::from(v)));
    }

    #[test]
    fn the_noise_is_smooth_and_within_its_bounds() {
        let thermals = Thermals::new(200);
        let (mut low, mut high) = (0.0_f64, 0.0_f64);
        for x in -200..200 {
            for z in -50..50 {
                let (x, z) = (f64::from(x) * 5.0, f64::from(z) * 5.0);
                let here = thermals.over(x, z);
                low = low.min(here);
                high = high.max(here);
                assert!((here - thermals.over(x + 0.1, z)).abs() < 0.03, "{x} {z}");
            }
        }
        assert!(low > -0.76 && high < 0.76, "{low} {high}");
        assert!(low < -0.5 && high > 0.5, "{low} {high}");
    }

    #[test]
    fn the_noise_is_the_same_as_when_written_a_second_time() {
        // From a copy in another language, laid out as the game's own code is.
        for (day, x, z, noise) in [
            (1, 0.5, 0.5, 0.027_071_336_578),
            (1, 1234.5, -777.25, -0.270_032_429_845),
            (200, -3000.0, 42.0, 0.000_051_890_045),
            (364, 10_043.5, 1024.5, 0.149_237_228_145),
        ] {
            assert!(near(Thermals::new(day).over(x, z), noise), "{day} {x} {z}");
        }
    }

    #[test]
    fn another_day_has_other_thermals() {
        let [a, b] = [1, 2].map(|day| Thermals::new(day).over(100.0, 100.0));
        assert!((a - b).abs() > 1e-6);
        assert_eq!(a, Thermals::new(1).over(100.0, 100.0));
    }

    #[test]
    fn it_begins_at_70_is_full_at_110_and_ends_at_136() {
        for (y, part) in [
            (69.0, 0.0),
            (70.0, 0.0),
            (90.0, 0.5),
            (110.0, 1.0),
            (123.0, 0.5),
            (136.0, 0.0),
            (236.0, 0.0),
        ] {
            assert!(near(height(y, false), part), "{y}");
        }
    }

    #[test]
    fn a_strong_one_reaches_a_hundred_higher() {
        for (y, part) in [(110.0, 1.0), (136.0, 1.0), (185.0, 1.0), (236.0, 0.0)] {
            assert!(near(height(y, true), part), "{y}");
        }
        assert!(near(height(210.5, true), 0.5));
    }

    #[test]
    fn it_lasts_from_morning_to_evening() {
        for (time, part) in [
            (0, 0.0),
            (999, 0.999),
            (1000, 1.0),
            (11_000, 1.0),
            (11_500, 0.5),
            (12_000, 0.0),
            (23_999, 0.0),
            (24_000 * 7 + 6000, 1.0),
        ] {
            assert!(near(daylight(time), part), "{time}");
        }
    }

    #[test]
    fn rain_presses_down_where_it_falls_but_not_on_a_strong_one() {
        let rain = Air {
            raining: true,
            ..NOON
        };
        let dry = Air {
            wet_biome: false,
            ..rain
        };
        assert_eq!(noise(0.5, &rain), -0.5);
        assert_eq!(noise(0.5, &dry), 0.0);
        assert_eq!(noise(STRONG, &rain), -0.5);
        assert!(near(noise(0.71, &rain), 0.71));
        // It counts at night and near the ground too: it is not multiplied.
        let night = Air {
            at: [0.0; 3],
            time: 18_000,
            ..rain
        };
        assert_eq!(noise(0.5, &night), -0.5);
    }

    #[test]
    fn there_is_none_outside_the_overworld() {
        let nether = Air {
            overworld: false,
            raining: true,
            ..NOON
        };
        assert_eq!(noise(0.74, &nether), 0.0);
        assert!(near(noise(0.6, &NOON), 0.6));
    }

    #[test]
    fn the_day_of_the_year() {
        const DAY: u64 = 86_400;
        assert_eq!(day_of_year(0), 1);
        assert_eq!(day_of_year(364 * DAY), 365);
        assert_eq!(day_of_year(365 * DAY), 1);
        // The last day of 1972, a leap year, and the first of 2000 and of 2027.
        assert_eq!(day_of_year(1095 * DAY + 86_399), 366);
        assert_eq!(day_of_year(946_684_800), 1);
        assert_eq!(day_of_year(1_798_761_600), 1);
    }
}
