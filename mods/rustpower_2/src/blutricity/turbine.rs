//! Wind Turbine (`rustpower_2:wind_turbine`): `TileWindTurbine`, `ItemWindmill` and `EnvironLib`.
//!
//! The rotor in its one slot unfolds where there is room for it: a turbine stands on a machine
//! that faces up, a windmill hangs before one that faces sideways. It feels for walls one line of
//! air a second, turns with the wind and brakes itself above 110 V until it is below 100 V.

use crate::{BluePowerConductor, Direction, ItemStack};
use std::collections::HashMap;

/// The brakes close above this voltage and open again below the other.
pub const BRAKE_ABOVE: f64 = 110.0;
pub const RELEASE_BELOW: f64 = 100.0;
/// No power goes in above this voltage.
pub const FULL: f64 = 130.0;
/// Ticks of turning that wear a rotor by one.
pub const WEAR_TICKS: i32 = 6600;
/// How much a rotor stands.
pub const ROTOR_DURABILITY: u16 = 1000;
/// Ticks between two looks at the wind and the surroundings.
const LOOK_EVERY: u8 = 20;

/// A kind of rotor (`ItemWindmill.windmillType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotor {
    /// The wind turbine: it turns about an upright axis.
    Turbine,
    /// The windmill, on an axis that lies.
    Windmill,
}

impl Rotor {
    /// The rotor an item is.
    pub fn of(item: &str) -> Option<Self> {
        match item {
            "rustpower_2:wood_turbine" => Some(Self::Turbine),
            "rustpower_2:wood_windmill" => Some(Self::Windmill),
            _ => None,
        }
    }

    fn number(self) -> u8 {
        match self {
            Self::Turbine => 1,
            Self::Windmill => 2,
        }
    }

    fn numbered(n: u8) -> Option<Self> {
        [Self::Turbine, Self::Windmill]
            .into_iter()
            .find(|r| r.number() == n)
    }

    /// Whether it fits a machine whose front looks to `front` (`canFaceDirection`).
    pub fn fits(self, front: Direction) -> bool {
        match self {
            Self::Turbine => front == Direction::Up,
            Self::Windmill => !matches!(front, Direction::Up | Direction::Down),
        }
    }

    /// What is left of a worn out one (`getBrokenItem`): the iron of its core.
    pub fn broken(self) -> ItemStack {
        let count = match self {
            Self::Turbine => 3,
            Self::Windmill => 1,
        };
        ItemStack::new("minecraft:iron_ingot", count)
    }

    /// The blocks it takes up, from the machine (`getRelayBlockList`).
    pub fn room(self, front: Direction) -> Vec<[i32; 3]> {
        match self {
            Self::Turbine => (-3..=3)
                .flat_map(|x| (-3..=3).flat_map(move |z| (1..8).map(move |y| [x, y, z])))
                .collect(),
            Self::Windmill => {
                let (f, s) = (front.offset(), beside(front));
                (-8..=8)
                    .flat_map(|a| (-8..=8).map(move |y| [f[0] + a * s[0], y, f[2] + a * s[2]]))
                    .collect()
            }
        }
    }

    /// How many lines of air it feels along, and how far.
    fn lines(self) -> (usize, u8) {
        match self {
            Self::Turbine => (224, 10),
            Self::Windmill => (289, 20),
        }
    }

    /// Line `n`: its first block from the machine and the way it goes (`traceAir0`, `traceAir1`).
    fn line(self, n: usize, front: Direction) -> ([i32; 3], [i32; 3]) {
        let n = n as i32;
        match self {
            Self::Turbine => {
                let (y, a) = (1 + n / 28, n % 7 - 3);
                match n / 7 % 4 {
                    0 => ([a, y, -4], [0, 0, -1]),
                    1 => ([-4, y, a], [-1, 0, 0]),
                    2 => ([a, y, 4], [0, 0, 1]),
                    _ => ([4, y, a], [1, 0, 0]),
                }
            }
            Self::Windmill => {
                let (f, s) = (front.offset(), beside(front));
                let (y, a) = (n / 17, n % 17 - 8);
                ([2 * f[0] + a * s[0], y, 2 * f[2] + a * s[2]], f)
            }
        }
    }

    /// Power and speed in wind of `wind` with `clear` blocks of air felt around it.
    fn turns(self, wind: i32, clear: i32) -> (i32, i32) {
        let (power, slow) = match self {
            Self::Turbine => (2 * wind * clear / 2240, 20000),
            Self::Windmill => (wind * clear / 5780, 5000),
        };
        let speed = i64::from(power) * i64::from(power) / slow;
        (power, speed.min(i64::from(i32::MAX)) as i32)
    }
}

/// One step sideways of `front`.
fn beside(front: Direction) -> [i32; 3] {
    let [x, _, z] = front.offset();
    [-z, 0, x]
}

fn hash(key: i64) -> f64 {
    let mut k = (!key).wrapping_add(key << 21);
    k ^= (k as u64 >> 24) as i64;
    k = k.wrapping_add(k << 3).wrapping_add(k << 8);
    k ^= (k as u64 >> 14) as i64;
    k = k.wrapping_add(k << 2).wrapping_add(k << 4);
    k ^= (k as u64 >> 28) as i64;
    k = k.wrapping_add(k << 31);
    // The low 52 bits as a fraction.
    (k & 0x000F_FFFF_FFFF_FFFF) as f64 / (1_u64 << 52) as f64
}

/// `FractalLib.noise1D`: 0 to 1, smooth along `at`.
fn noise(seed: i64, at: f64, rough: f64, octaves: i32) -> f64 {
    (0..octaves).fold(0.5, |sum, i| {
        let p = at * f64::from(1 << (octaves - i));
        let whole = p.floor() as i64;
        let near = 0.5 + 0.5 * (std::f64::consts::PI * (p - p.floor())).cos();
        let v = near * hash(seed + whole) + (1.0 - near) * hash(seed + whole + 1);
        (1.0 - rough) * sum + rough * v
    })
}

/// The wind at height `y` (`EnvironLib.getWindSpeed`) in ten thousandths: it comes and goes, is
/// stronger higher up and in bad weather, and half as strong under a roof of bedrock.
pub fn wind(time: i64, y: i32, sky: bool, rain: bool, thunder: bool) -> i32 {
    if !sky {
        return 5000;
    }
    let calm = noise(2_576_710, time as f64 * 1.0e-4, f64::from(0.6_f32), 5);
    let mut wind = (1.6 * (calm - 0.5) + 0.5).max(0.0) * f64::from(y.max(0)).sqrt() / 16.0;
    if thunder {
        wind *= 4.0;
    } else if rain {
        wind = 0.5 + 0.5 * wind;
    }
    (10000.0 * wind) as i32
}

/// State of a `TileWindTurbine`; what it holds is the caller's.
#[derive(Debug, Clone, PartialEq)]
pub struct TileWindTurbine {
    pub cond: BluePowerConductor,
    /// The rotor that is unfolded.
    pub blades: Option<Rotor>,
    pub brakes: bool,
    pub power: i32,
    pub speed: i32,
    pub wind: i32,
    /// Ticks of turning until the rotor wears.
    pub wear: i32,
    /// The air felt along each line, and the line that is next.
    rays: Vec<u8>,
    tracer: usize,
    wait: u8,
}

impl Default for TileWindTurbine {
    fn default() -> Self {
        Self::new()
    }
}

impl TileWindTurbine {
    pub fn new() -> Self {
        Self {
            cond: BluePowerConductor::new(4.0),
            blades: None,
            brakes: false,
            power: 0,
            speed: 0,
            wind: 0,
            wear: 0,
            rays: Vec::new(),
            tracer: 0,
            wait: 5,
        }
    }

    fn fold(&mut self) {
        self.blades = None;
        self.speed = 0;
        self.rays.clear();
    }

    /// One tick with `slot` in the machine, whose front looks to `front`. `air` tells whether a
    /// block, from the machine, is empty, and `wind` how it blows.
    pub fn tick(
        &mut self,
        slot: &mut Option<ItemStack>,
        front: Direction,
        air: impl Fn([i32; 3]) -> bool,
        wind: impl Fn() -> i32,
    ) {
        self.turn(slot, front);
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = LOOK_EVERY - 1;
        let holds = slot.as_ref().and_then(|s| Rotor::of(&s.item_id));
        let room = |r: Rotor| r.room(front).into_iter().all(&air);
        match self.blades {
            None => {
                self.blades = holds.filter(|&r| r.fits(front) && room(r));
            }
            // The original's blades are blocks nothing can be put in; ours make way.
            Some(r) if !room(r) => self.fold(),
            Some(_) => {}
        }
        if self.cond.voltage > BRAKE_ABOVE {
            self.brakes = true;
        } else if self.cond.voltage < RELEASE_BELOW {
            self.brakes = false;
        }
        self.wind = wind();
        if let Some(rotor) = self.blades {
            let clear = self.rays.iter().map(|&n| i32::from(n)).sum();
            (self.power, self.speed) = rotor.turns(self.wind, clear);
            self.feel(rotor, front, air);
        }
    }

    /// Wears the rotor and puts its power in.
    fn turn(&mut self, slot: &mut Option<ItemStack>, front: Direction) {
        let Some(rotor) = self.blades else {
            return;
        };
        let held = slot
            .as_mut()
            .filter(|s| Rotor::of(&s.item_id) == Some(rotor));
        let Some(item) = held.filter(|_| rotor.fits(front)) else {
            return self.fold();
        };
        if self.wear <= 0 {
            item.damage += 1;
            if item.damage > ROTOR_DURABILITY {
                *slot = Some(rotor.broken());
                return self.fold();
            }
            self.wear += WEAR_TICKS;
        }
        if self.brakes {
            return;
        }
        self.wear -= 1;
        if self.cond.voltage <= FULL {
            self.cond.apply_power(f64::from(self.power / 5));
        }
    }

    /// Feels along the next line of air.
    fn feel(&mut self, rotor: Rotor, front: Direction, air: impl Fn([i32; 3]) -> bool) {
        let (lines, far) = rotor.lines();
        self.rays.resize(lines, 0);
        self.tracer %= lines;
        let (from, way) = rotor.line(self.tracer, front);
        let free = (0..far).take_while(|&n| {
            let n = i32::from(n);
            air(std::array::from_fn(|i| from[i] + n * way[i]))
        });
        self.rays[self.tracer] = free.count() as u8;
        self.tracer = (self.tracer + 1) % lines;
    }

    /// Everything but the conductor's part, which its owner stores.
    pub fn from_nbt(nbt: &HashMap<String, String>) -> Self {
        fn read<T: std::str::FromStr>(nbt: &HashMap<String, String>, key: &str) -> Option<T> {
            nbt.get(key).and_then(|v| v.parse().ok())
        }
        let blades = read(nbt, "wmt").and_then(Rotor::numbered);
        // A letter for each line, from `a` for no air.
        let rays = nbt.get("rays").map(String::as_str).unwrap_or_default();
        let rays: Vec<u8> = rays
            .bytes()
            .map(|b| b.saturating_sub(b'a').min(20))
            .collect();
        let whole = blades.is_some_and(|r| r.lines().0 == rays.len());
        Self {
            blades,
            brakes: read(nbt, "brakes") == Some(1),
            power: read(nbt, "power").unwrap_or(0),
            speed: read(nbt, "speed").unwrap_or(0),
            wind: read(nbt, "wind").unwrap_or(0),
            wear: read(nbt, "proptick").unwrap_or(0),
            rays: if whole { rays } else { Vec::new() },
            tracer: read(nbt, "tracer").unwrap_or(0),
            wait: read(nbt, "wait").unwrap_or(5),
            ..Self::new()
        }
    }

    pub fn to_nbt(&self, nbt: &mut HashMap<String, String>) {
        let mut put = |key: &str, value: String| nbt.insert(key.into(), value);
        put("wmt", self.blades.map_or(0, Rotor::number).to_string());
        put("brakes", i32::from(self.brakes).to_string());
        put("power", self.power.to_string());
        put("speed", self.speed.to_string());
        put("wind", self.wind.to_string());
        put("proptick", self.wear.to_string());
        put("tracer", self.tracer.to_string());
        put("wait", self.wait.to_string());
        put(
            "rays",
            self.rays.iter().map(|&n| char::from(b'a' + n)).collect(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rotor(id: &str) -> Option<ItemStack> {
        Some(ItemStack::new(id, 1))
    }

    fn run(
        t: &mut TileWindTurbine,
        slot: &mut Option<ItemStack>,
        front: Direction,
        ticks: usize,
        air: impl Fn([i32; 3]) -> bool,
    ) {
        for _ in 0..ticks {
            t.tick(slot, front, &air, || 5000);
        }
    }

    #[test]
    fn a_rotor_unfolds_where_it_fits() {
        for (id, front, unfolds) in [
            ("rustpower_2:wood_turbine", Direction::Up, true),
            ("rustpower_2:wood_turbine", Direction::North, false),
            ("rustpower_2:wood_windmill", Direction::Up, false),
            ("rustpower_2:wood_windmill", Direction::East, true),
            ("minecraft:stick", Direction::Up, false),
        ] {
            let (mut t, mut slot) = (TileWindTurbine::new(), rotor(id));
            run(&mut t, &mut slot, front, 30, |_| true);
            assert_eq!(t.blades.is_some(), unfolds, "{id} {front:?}");
        }
        let (mut t, mut slot) = (TileWindTurbine::new(), rotor("rustpower_2:wood_windmill"));
        run(&mut t, &mut slot, Direction::East, 30, |p| p != [1, -8, 8]);
        assert_eq!(t.blades, None, "no room");
    }

    #[test]
    fn it_makes_what_the_air_allows() {
        let (mut t, mut slot) = (TileWindTurbine::new(), rotor("rustpower_2:wood_windmill"));
        run(&mut t, &mut slot, Direction::East, 289 * 20 + 40, |_| true);
        assert_eq!((t.power, t.speed), (5000, 5000));
        assert!(t.brakes && t.cond.voltage > BRAKE_ABOVE, "nothing takes it");
        // A wall ten blocks off halves it.
        let mut t = TileWindTurbine::new();
        run(&mut t, &mut slot, Direction::East, 289 * 20 + 40, |p| {
            p[0] < 12
        });
        assert_eq!(t.power, 2500);
        let (mut t, mut slot) = (TileWindTurbine::new(), rotor("rustpower_2:wood_turbine"));
        run(&mut t, &mut slot, Direction::Up, 224 * 20 + 40, |_| true);
        assert_eq!((t.power, t.speed), (10000, 5000));
    }

    #[test]
    fn the_lines_start_past_the_blades() {
        for (r, front) in [
            (Rotor::Turbine, Direction::Up),
            (Rotor::Windmill, Direction::North),
            (Rotor::Windmill, Direction::West),
        ] {
            let room = r.room(front);
            for n in 0..r.lines().0 {
                let (at, way) = r.line(n, front);
                assert!(!room.contains(&at), "{r:?} {n}");
                let back = std::array::from_fn(|i| at[i] - way[i]);
                // The upper lines of the turbine pass over its blades.
                assert!(room.contains(&back) || back[1] > 7, "{r:?} {n}");
            }
        }
    }

    #[test]
    fn a_worn_rotor_leaves_its_core() {
        let mut item = ItemStack::new("rustpower_2:wood_turbine", 1);
        item.damage = ROTOR_DURABILITY - 1;
        let (mut t, mut slot) = (TileWindTurbine::new(), Some(item));
        run(&mut t, &mut slot, Direction::Up, 30, |_| true);
        assert_eq!(slot.as_ref().map(|s| s.damage), Some(ROTOR_DURABILITY));
        t.wear = 0;
        run(&mut t, &mut slot, Direction::Up, 1, |_| true);
        assert_eq!(slot, Some(ItemStack::new("minecraft:iron_ingot", 3)));
        assert_eq!(t.blades, None);
    }

    #[test]
    fn the_wind_comes_and_goes() {
        let day: Vec<i32> = (0..240)
            .map(|h| wind(h * 1000, 100, true, false, false))
            .collect();
        let (low, high) = (day.iter().min().unwrap(), day.iter().max().unwrap());
        assert!(
            *low >= 0 && *high <= 8125 && high - low > 2000,
            "{low} {high}"
        );
        assert_eq!(wind(7, 100, false, true, true), 5000);
        assert!(wind(7, 200, true, false, false) >= wind(7, 60, true, false, false));
        assert!(wind(7, 60, true, true, false) >= 5000);
    }

    #[test]
    fn it_keeps_its_state() {
        let (mut t, mut slot) = (TileWindTurbine::new(), rotor("rustpower_2:wood_windmill"));
        run(&mut t, &mut slot, Direction::South, 500, |_| true);
        let mut nbt = HashMap::new();
        t.to_nbt(&mut nbt);
        let mut back = TileWindTurbine::from_nbt(&nbt);
        back.cond = t.cond.clone();
        assert_eq!(back, t);
    }
}
