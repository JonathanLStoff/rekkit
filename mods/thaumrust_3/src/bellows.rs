//! The arcane bellows: where they go, what they serve, how they hurry a furnace, and how the bag pumps.
//!
//! The crucible and the infernal furnace count the bellows around them themselves.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

pub const BLOCK: &str = "thaumrust_3:arcane_bellows";
const FURNACE: &str = "minecraft:furnace";
const CRUCIBLE: &str = "thaumrust_3:crucible";
const INFERNAL_FURNACE: &str = "thaumrust_3:infernal_furnace";

/// The property of the infernal furnace's state that says which piece of it a block is.
pub const PART: &str = "part";
const CORE: &str = "0";
const BARS: &str = "10";

/// What a block is to the bellows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cell {
    Furnace,
    Crucible,
    /// The middle of an infernal furnace.
    Core,
    /// The bars in its front.
    Bars,
    #[default]
    Other,
}

impl Cell {
    /// `part` is the block's [`PART`], if it has one.
    pub fn of(block: &str, part: Option<&str>) -> Self {
        match (block, part) {
            (FURNACE, _) => Self::Furnace,
            (CRUCIBLE, _) => Self::Crucible,
            (INFERNAL_FURNACE, Some(CORE)) => Self::Core,
            (INFERNAL_FURNACE, Some(BARS)) => Self::Bars,
            _ => Self::Other,
        }
    }
}

/// A side the bellows can look to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    North,
    South,
    West,
    East,
}

impl Facing {
    /// In the order they are tried.
    pub const ALL: [Self; 4] = [Self::North, Self::South, Self::West, Self::East];

    /// The value of the state property `facing`.
    pub fn name(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::West => "west",
            Self::East => "east",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.name() == name)
    }

    /// The side that points along `step`; none for up and down.
    pub fn from_step(step: [i32; 3]) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.step() == step)
    }

    pub fn step(self) -> [i32; 3] {
        match self {
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
            Self::East => [1, 0, 0],
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
    }

    /// The place `blocks` away from `pos` on this side.
    pub fn from(self, pos: [i32; 3], blocks: i32) -> [i32; 3] {
        let step = self.step();
        std::array::from_fn(|axis| pos[axis] + step[axis] * blocks)
    }
}

/// Whether bellows at `pos` that look to `facing` have something to serve there: they may be placed so, and
/// fall off when it is no longer true.
pub fn holds(world: impl Fn([i32; 3]) -> Cell, pos: [i32; 3], facing: Facing) -> bool {
    match world(facing.from(pos, 1)) {
        Cell::Furnace | Cell::Crucible => true,
        Cell::Bars => false,
        Cell::Core | Cell::Other => world(facing.from(pos, 2)) == Cell::Core,
    }
}

/// Where bellows placed at `pos` turn to, whichever block was clicked; none if there is nothing to serve.
pub fn turn(world: impl Fn([i32; 3]) -> Cell, pos: [i32; 3]) -> Option<Facing> {
    Facing::ALL.into_iter().find(|side| {
        world(side.from(pos, 2)) == Cell::Core
            || matches!(world(side.from(pos, 1)), Cell::Furnace | Cell::Crucible)
    })
}

/// What a click with the bellows in hand does, before the clicked block hears of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// Nothing at all: they do not go there, and the block is not used either.
    Refused,
    /// They are placed, and the block is not used.
    Place,
    /// The block may answer first.
    Normal,
}

/// A click on the block at `clicked`, on its side `face` (none for the top and the bottom).
pub fn click(world: impl Fn([i32; 3]) -> Cell, clicked: [i32; 3], face: Option<Facing>) -> Click {
    let Some(face) = face else {
        return Click::Refused;
    };
    if !holds(&world, face.from(clicked, 1), face.opposite()) {
        Click::Refused
    } else if world(clicked) == Cell::Furnace {
        Click::Place
    } else {
        Click::Normal
    }
}

/// Every how many ticks a furnace gets one more tick of progress.
const PERIOD: i32 = 3;

/// Counts one tick of bellows on a furnace; true when the furnace is due a push.
pub fn due(delay: &mut i32) -> bool {
    *delay += 1;
    let due = *delay >= PERIOD;
    if due {
        *delay = 0;
    }
    due
}

/// The progress of a furnace after a push; none if it is not cooking or about to finish anyway.
pub fn pushed(progress: i32) -> Option<i32> {
    (1..199).contains(&progress).then_some(progress + 1)
}

const HIGH: f32 = 1.0;
const LOW: f32 = 0.35;
const DOWN: f32 = 0.075;
const UP: f32 = 0.025;

/// The wheeze at the top of a stroke.
pub const WHEEZE: &str = "minecraft:entity.ghast.shoot";
pub const WHEEZE_VOLUME: f32 = 0.033;

/// The pitch of a wheeze, from two random numbers in 0..1.
pub fn wheeze_pitch(a: f32, b: f32) -> f32 {
    0.5 + (a - b) * 0.2
}

/// The bag of one pair of bellows, on the client only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pump {
    /// How full the bag is, from about 0.35 to 1.
    pub inflation: f32,
    rising: bool,
}

impl Pump {
    /// A bag that starts somewhere in its stroke; `random` is in 0..1.
    pub fn new(random: f32) -> Self {
        Self {
            inflation: LOW + random * 0.55,
            rising: false,
        }
    }

    /// Moves the bag by one tick; true when it wheezes.
    pub fn tick(&mut self) -> bool {
        if self.inflation > LOW && !self.rising {
            self.inflation -= DOWN;
        }
        if self.inflation <= LOW && !self.rising {
            self.rising = true;
        }
        if self.inflation < HIGH && self.rising {
            self.inflation += UP;
        }
        let full = self.inflation >= HIGH && self.rising;
        if full {
            self.rising = false;
        }
        full
    }
}

/// The pumps a client sees, by place. `O` tells one pair of bellows from a later one at the same place.
pub struct Pumps<K, O>(Mutex<BTreeMap<K, (O, Pump)>>);

impl<K, O> Default for Pumps<K, O> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, O> Pumps<K, O> {
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }
}

impl<K: Ord, O: PartialEq> Pumps<K, O> {
    /// Ticks the pump at `key`; true when it wheezes. One not yet kept for this owner starts at `random`, and
    /// then those whose owner is no longer `alive` are forgotten.
    pub fn tick(
        &self,
        key: K,
        owner: O,
        alive: impl Fn(&O) -> bool,
        random: impl FnOnce() -> f32,
    ) -> bool {
        let mut pumps = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, pump)) = pumps.get_mut(&key).filter(|(of, _)| *of == owner) {
            return pump.tick();
        }
        pumps.retain(|_, (of, _)| alive(of));
        let mut pump = Pump::new(random());
        let wheezes = pump.tick();
        pumps.insert(key, (owner, pump));
        wheezes
    }

    /// How full the bag at `key` is: for the renderer. Full before its first tick.
    pub fn inflation(&self, key: &K) -> f32 {
        let pumps = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        pumps.get(key).map_or(HIGH, |(_, pump)| pump.inflation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [5, 60, -3];

    fn world(cells: Vec<([i32; 3], Cell)>) -> impl Fn([i32; 3]) -> Cell {
        move |pos| {
            let found = cells.iter().find(|(at, _)| *at == pos);
            found.map_or(Cell::Other, |(_, cell)| *cell)
        }
    }

    #[test]
    fn blocks_are_told_apart() {
        assert_eq!(Cell::of("minecraft:furnace", None), Cell::Furnace);
        assert_eq!(Cell::of("minecraft:blast_furnace", None), Cell::Other);
        assert_eq!(Cell::of("thaumrust_3:crucible", None), Cell::Crucible);
        assert_eq!(Cell::of(INFERNAL_FURNACE, Some("0")), Cell::Core);
        assert_eq!(Cell::of(INFERNAL_FURNACE, Some("10")), Cell::Bars);
        assert_eq!(Cell::of(INFERNAL_FURNACE, Some("4")), Cell::Other);
        assert_eq!(Cell::of("minecraft:stone", Some("0")), Cell::Other);
    }

    #[test]
    fn sides_go_by_name() {
        for side in Facing::ALL {
            assert_eq!(Facing::from_name(side.name()), Some(side));
            assert_eq!(Facing::from_step(side.step()), Some(side));
            assert_eq!(side.opposite().from(side.from(POS, 2), 2), POS);
        }
        assert_eq!(Facing::from_name("up"), None);
        assert_eq!(Facing::from_step([0, 1, 0]), None);
    }

    #[test]
    fn they_turn_to_each_side_and_take_the_first_of_several() {
        let mut cells = Vec::new();
        // From the last side tried to the first: each new one wins over those before it.
        for side in Facing::ALL.into_iter().rev() {
            for cell in [Cell::Furnace, Cell::Crucible] {
                let alone = world(vec![(side.from(POS, 1), cell)]);
                assert_eq!(turn(alone, POS), Some(side));
            }
            cells.push((side.from(POS, 1), Cell::Furnace));
            assert_eq!(turn(world(cells.clone()), POS), Some(side));
        }
        assert_eq!(turn(world(vec![]), POS), None);
    }

    #[test]
    fn an_infernal_furnace_is_served_from_two_blocks_away() {
        let side = Facing::West;
        let core = (side.from(POS, 2), Cell::Core);
        assert_eq!(turn(world(vec![core]), POS), Some(side));
        assert!(holds(world(vec![core]), POS, side));
        let bars = world(vec![core, (side.from(POS, 1), Cell::Bars)]);
        assert!(!holds(bars, POS, side), "not through its bars");
        let beside = world(vec![(side.from(POS, 1), Cell::Core)]);
        assert!(!holds(beside, POS, side));
    }

    #[test]
    fn they_hold_only_to_what_they_look_at() {
        let furnace = world(vec![(Facing::East.from(POS, 1), Cell::Furnace)]);
        for side in Facing::ALL {
            assert_eq!(holds(&furnace, POS, side), side == Facing::East);
        }
    }

    #[test]
    fn a_click_places_them_on_a_furnace_and_nowhere_useless() {
        let north = Some(Facing::North);
        let furnace = world(vec![(POS, Cell::Furnace)]);
        assert_eq!(click(&furnace, POS, north), Click::Place);
        assert_eq!(click(&furnace, POS, None), Click::Refused);
        let crucible = world(vec![(POS, Cell::Crucible)]);
        assert_eq!(click(crucible, POS, north), Click::Normal);
        assert_eq!(click(world(vec![]), POS, north), Click::Refused);
        let core = world(vec![(Facing::South.from(POS, 1), Cell::Core)]);
        assert_eq!(click(core, POS, north), Click::Normal);
    }

    /// Ticks to smelt so many items with so many bellows on the furnace.
    fn smelt(bellows: usize, items: usize) -> usize {
        let mut delays = vec![0; bellows];
        let (mut progress, mut done, mut ticks) = (0, 0, 0);
        while done < items {
            ticks += 1;
            progress += 1;
            if progress == 200 {
                progress = 0;
                done += 1;
            }
            for delay in &mut delays {
                if due(delay) {
                    progress = pushed(progress).unwrap_or(progress);
                }
            }
        }
        ticks
    }

    #[test]
    fn a_coal_smelts_ten_items_with_one_and_thirteen_with_two() {
        const COAL: usize = 1600;
        for (bellows, items) in [(0, 8), (1, 10), (2, 13)] {
            assert!(smelt(bellows, items) <= COAL, "{bellows}");
            assert!(smelt(bellows, items + 1) > COAL, "{bellows}");
        }
        assert!((149..=151).contains(&smelt(1, 1)));
        assert!((119..=121).contains(&smelt(2, 1)));
    }

    #[test]
    fn only_a_furnace_at_work_is_pushed() {
        assert_eq!(pushed(0), None);
        assert_eq!(pushed(1), Some(2));
        assert_eq!(pushed(198), Some(199));
        assert_eq!(pushed(199), None);
    }

    #[test]
    fn the_bag_falls_fast_rises_slowly_and_wheezes_at_the_top() {
        let mut pump = Pump {
            inflation: HIGH,
            rising: false,
        };
        assert!(!pump.tick());
        assert!((pump.inflation - 0.925).abs() < 1e-5);
        let mut last = pump.inflation;
        let mut wheezes = Vec::new();
        for tick in 0..200 {
            let wheezed = pump.tick();
            let step = pump.inflation - last;
            // The tick at the bottom goes down and up.
            let steps = [-DOWN, UP, UP - DOWN];
            assert!(steps.iter().any(|s| (s - step).abs() < 1e-5), "{step}");
            assert!((LOW - DOWN..HIGH + UP).contains(&pump.inflation));
            if wheezed {
                assert!(pump.inflation >= HIGH);
                wheezes.push(tick);
            }
            last = pump.inflation;
        }
        // About 9 ticks down and 26 up.
        assert!(wheezes.len() >= 5);
        for pair in wheezes.windows(2) {
            assert!((33..=38).contains(&(pair[1] - pair[0])), "{wheezes:?}");
        }
    }

    #[test]
    fn a_new_bag_starts_in_its_stroke() {
        assert_eq!(Pump::new(0.0).inflation, LOW);
        assert!((Pump::new(1.0).inflation - 0.9).abs() < 1e-6);
        assert!((wheeze_pitch(0.5, 0.5) - 0.5).abs() < 1e-6);
        assert!((wheeze_pitch(1.0, 0.0) - 0.7).abs() < 1e-6);
    }

    #[test]
    fn a_pump_belongs_to_its_block_and_is_forgotten_after_it() {
        let pumps = Pumps::new();
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        assert!(near(pumps.inflation(&1), 1.0));
        pumps.tick(1, 'a', |_| true, || 1.0);
        assert!(near(pumps.inflation(&1), 0.825));
        pumps.tick(1, 'a', |_| true, || unreachable!());
        assert!(near(pumps.inflation(&1), 0.75));
        pumps.tick(1, 'b', |_| true, || 1.0);
        assert!(near(pumps.inflation(&1), 0.825), "a new block");
        pumps.tick(2, 'c', |of| *of != 'b', || 1.0);
        assert!(near(pumps.inflation(&1), 1.0), "forgotten");
        assert!(near(pumps.inflation(&2), 0.825));
    }
}
