use super::logic::{Kind, Logic, Way, brick};
use super::*;
use crate::circuits::Board;
use crate::machines::scaled;
use std::ops::Range;

pub const RESOURCES: Range<usize> = 0..6;
pub const GERMLINGS: Range<usize> = 6..12;
pub const PRODUCTS: Range<usize> = 12..20;
pub const FERTILIZER: usize = 20;
pub const CAN: usize = 21;
pub const SLOTS: usize = 22;

pub const TANK: u32 = 10_000;

pub const GEARBOX: (i32, i32) = (scaled(10_000), scaled(200));
pub const FERTILIZER_ITEM: &str = "forustry:fertilizer_compound";

pub const FERTILIZER_VALUE: i32 = 1000;
const FERTILIZER_LOW: i32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Basic,
    Band,
    Gearbox,
    Hatch,
    Valve,
    Control,
}

impl Part {
    pub const ALL: [Self; 6] = [
        Self::Basic,
        Self::Band,
        Self::Gearbox,
        Self::Hatch,
        Self::Valve,
        Self::Control,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Basic => "farm_basic",
            Self::Band => "farm_band",
            Self::Gearbox => "farm_gearbox",
            Self::Hatch => "farm_hatch",
            Self::Valve => "farm_valve",
            Self::Control => "farm_control",
        }
    }

    pub fn of(block: &str) -> Option<Self> {
        let name = block.strip_prefix("forustry:")?;
        Self::ALL.into_iter().find(|part| part.name() == name)
    }

    fn plain(self) -> bool {
        matches!(self, Self::Basic | Self::Band)
    }
}

pub fn shape(low: Pos, part: &dyn Fn(Pos) -> Option<Part>) -> Option<[i32; 2]> {
    let run = |step: Pos| {
        (0..=5)
            .take_while(|&i| part(add(low, step.map(|s| s * i))).is_some())
            .count() as i32
    };
    let (wide, long) = (run([1, 0, 0]), run([0, 0, 1]));
    if !(3..=5).contains(&wide) || !(3..=5).contains(&long) || run([0, 1, 0]) != 4 {
        return None;
    }
    let mut geared = false;
    for x in -1..=wide {
        for y in -1..=4 {
            for z in -1..=long {
                let out = [
                    x == -1 || x == wide,
                    y == -1 || y == 4,
                    z == -1 || z == long,
                ];
                let outside = out.iter().filter(|out| **out).count();
                if outside > 1 {
                    continue;
                }
                let found = part(add(low, [x, y, z]));
                if outside == 1 {
                    if found.is_some() {
                        return None;
                    }
                    continue;
                }
                let found = found?;
                let shell = x == 0 || x == wide - 1 || y == 0 || y == 3 || z == 0 || z == long - 1;
                if (!shell || y == 2) && !found.plain() {
                    return None;
                }
                geared |= found == Part::Gearbox;
            }
        }
    }
    geared.then_some([wide, long])
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Row {
    from: Pos,
    extent: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trouble {
    Power,
    Space,
    Fertilizer,
    Farmland,
    Water,
}

impl Trouble {
    pub const ALL: [Self; 5] = [
        Self::Power,
        Self::Space,
        Self::Fertilizer,
        Self::Farmland,
        Self::Water,
    ];

    pub fn text(self) -> &'static str {
        match self {
            Self::Power => "No Power",
            Self::Space => "No space in inventory",
            Self::Fertilizer => "No Fertilizer",
            Self::Farmland => "No Farmland",
            Self::Water => "No Water",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Hydration {
    delay: i32,
    dry: i32,
}

impl Default for Hydration {
    fn default() -> Self {
        Self { delay: 100, dry: 0 }
    }
}

type Turns = Vec<(Pos, i32)>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Farm {
    pub low: Pos,
    pub size: [i32; 2],
    #[serde(skip)]
    pub slots: Vec<Option<Held>>,
    #[serde(skip)]
    pub water: u32,

    #[serde(skip)]
    pub board: Option<Board>,
    pub fertilizer: i32,
    hydration: Hydration,
    unpowered: i32,
    pub troubles: Vec<Trouble>,
    harvesting: bool,
    steps: u32,
    rows: [Vec<Row>; 4],
    crops: Vec<Crop>,

    provider: usize,
    waiting: Vec<Held>,
    dug: [Vec<Held>; 4],

    turns: [Turns; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub temperature: f32,
    pub humidity: f32,
}

pub fn factors(climate: Climate, dry: i32) -> [f32; 3] {
    [
        climate.temperature.max(0.8),
        (1.0 / climate.humidity).min(2.0),
        (dry as f32 / 24_000.0).clamp(0.5, 15.0),
    ]
}

impl Farm {
    pub fn with(board: Option<Board>) -> Self {
        Self {
            board,
            ..Self::default()
        }
    }

    pub fn logics(&self) -> [Logic; 4] {
        let plain = Logic {
            kind: Kind::Arboreal,
            manual: false,
        };
        std::array::from_fn(|side| {
            let circuit = self.board.as_ref().and_then(|board| board.circuits[side]);
            circuit.and_then(|circuit| circuit.farm()).unwrap_or(plain)
        })
    }

    pub fn dry(&self) -> i32 {
        self.hydration.dry
    }

    pub(super) fn find(&self, slots: Range<usize>, item: &str) -> Option<usize> {
        slots.into_iter().find(|&slot| {
            let stack = self.slots[slot].as_ref();
            stack.is_some_and(|stack| stack.item_id == item)
        })
    }

    pub(super) fn produce_of(&mut self, way: Way) -> &mut Vec<Held> {
        &mut self.dug[way as usize]
    }

    pub(super) fn turn(&mut self, from: Pos, extent: i32, planting: bool) -> i32 {
        let turns = &mut self.turns[usize::from(planting)];
        let at = turns.iter().position(|(start, _)| *start == from);
        let at = at.unwrap_or_else(|| {
            turns.push((from, 0));
            turns.len() - 1
        });
        let mut i = turns[at].1;
        if i > extent {
            i = 0;
        }
        turns[at].1 = i + 1;
        i
    }

    fn centre(&self) -> Pos {
        add(self.low, [self.size[0] / 2, 1, self.size[1] / 2])
    }

    fn allowed(&self) -> i32 {
        const FARM_SIZE: i32 = 2;
        self.size[0].max(self.size[1]) * FARM_SIZE + 1
    }

    pub(super) fn reach(&self) -> (Pos, Pos) {
        let wide = 7 + self.allowed() * 2;
        let low = add(self.centre(), [-(wide / 2), -2, -(wide / 2)]);
        (low, add(low, [wide, 13, wide]))
    }

    pub fn accepts(&self, world: &dyn World, slot: usize, item: &str) -> bool {
        let logics = self.logics();
        match slot {
            0..6 => logics.iter().any(|logic| logic.accepts_resource(item)),
            6..12 => logics
                .iter()
                .any(|logic| logic.accepts_germling(world, item)),
            FERTILIZER => item == FERTILIZER_ITEM,
            CAN => crate::machines::recipes::contents(item)
                .is_some_and(|(fluid, _)| fluid.fluid_id == WATER),
            _ => false,
        }
    }

    pub fn tick(&mut self, raining: bool, powered: bool) {
        let hydration = &mut self.hydration;
        if !raining {
            hydration.delay = 100;
            hydration.dry = hydration.dry.saturating_add(1);
        } else if hydration.delay > 0 {
            hydration.delay -= 1;
        } else {
            hydration.dry = 0;
        }
        self.unpowered = if powered { 0 } else { self.unpowered + 1 };
        self.set(Trouble::Power, self.unpowered > 5);
    }

    fn set(&mut self, trouble: Trouble, on: bool) {
        self.troubles.retain(|had| *had != trouble);
        if on {
            self.troubles.push(trouble);
        }
    }

    fn survey(&mut self, world: &dyn World) {
        let allowed = self.allowed();
        let base = self.low[1] + 1;
        let high = [
            self.low[0] + self.size[0] - 1,
            self.low[2] + self.size[1] - 1,
        ];
        for way in Way::ALL {
            let corner = match way {
                Way::North => [high[0], base, self.low[2]],
                Way::West => [self.low[0], base, self.low[2]],
                Way::South => [self.low[0], base, high[1]],
                Way::East => [high[0], base, high[1]],
            };
            let ground = |at: Pos| {
                let heights = (-3..=2).rev().map(|up| add(at, [0, up, 0]));
                heights.into_iter().find(|&at| brick(world, at))
            };
            let along = way.along();
            let width = match way {
                Way::North | Way::South => self.size[0],
                _ => self.size[1],
            };
            let mut rows = Vec::new();
            if let Some(first) = ground(add(corner, way.step(1))) {
                for i in 0..allowed {
                    let at = add(first, way.step(i));
                    if !brick(world, at) {
                        break;
                    }

                    let limit = allowed + width - i - 1;
                    let extent = (0..limit)
                        .take_while(|&j| brick(world, add(at, along.step(j))))
                        .count() as i32;
                    rows.push(Row {
                        from: add(at, [0, 1, 0]),
                        extent,
                    });
                }
            }
            self.rows[way as usize] = rows;
        }
    }

    pub fn work(&mut self, world: &mut dyn World, climate: Climate, stopped: [bool; 4]) -> bool {
        if self.steps.is_multiple_of(20) || self.rows.iter().all(Vec::is_empty) {
            self.survey(world);
        }
        self.steps = self.steps.wrapping_add(1);

        if let Some(top) = self.waiting.last().cloned() {
            let mut left = top;

            let mut products = self.slots[PRODUCTS].to_vec();
            stow(&mut products, &mut left);
            let fits = left.count == 0;
            if fits {
                self.slots[PRODUCTS].clone_from_slice(&products);
                self.waiting.pop();
            }
            self.set(Trouble::Space, !fits);
            return fits;
        }
        self.set(Trouble::Space, false);

        if self.fertilizer <= FERTILIZER_LOW
            && let fed = &mut self.slots[FERTILIZER]
            && fed
                .as_ref()
                .is_some_and(|fed| fed.item_id == FERTILIZER_ITEM)
        {
            use_one(fed);
            self.fertilizer += FERTILIZER_VALUE;
        }
        self.set(Trouble::Fertilizer, self.fertilizer <= 0);
        if self.fertilizer <= 0 {
            return false;
        }

        let logics = self.logics();
        let hydration: f32 = factors(climate, self.hydration.dry).iter().product();
        if let Some(crop) = self.crops.last().cloned() {
            let logic = logics[self.provider];
            let (food, water) = (logic.fertilizer(), logic.water(hydration));
            self.set(Trouble::Fertilizer, self.fertilizer < food);
            self.set(Trouble::Water, self.water < water);
            if self.fertilizer < food || self.water < water {
                return false;
            }
            self.crops.pop();
            if let Some(harvested) = crop.harvest(world) {
                self.fertilizer -= food;
                self.water -= water;
                for mut stack in harvested {
                    if logics
                        .iter()
                        .any(|logic| logic.accepts_germling(world, &stack.item_id))
                    {
                        stow(&mut self.slots[GERMLINGS], &mut stack);
                    }
                    stow(&mut self.slots[PRODUCTS], &mut stack);
                    if stack.count > 0 {
                        self.waiting.push(stack);
                    }
                }
            }
            return true;
        }

        let mut worked = false;
        let (mut farmland, mut fed, mut watered) = (false, true, true);
        for way in Way::ALL {
            let side = way as usize;
            if stopped[side] {
                continue;
            }
            let logic = logics[side];
            for mut stack in logic.collect(self, world, way) {
                worked = true;
                let item = &stack.item_id;
                if logics.iter().any(|l| l.accepts_germling(world, item)) {
                    stow(&mut self.slots[GERMLINGS], &mut stack);
                }
                if logics.iter().any(|l| l.accepts_resource(&stack.item_id)) {
                    stow(&mut self.slots[RESOURCES], &mut stack);
                }
                stow(&mut self.slots[PRODUCTS], &mut stack);
                if stack.count > 0 {
                    self.waiting.push(stack);
                }
            }
            let rows = self.rows[side].clone();
            if self.harvesting {
                worked = false;
                for row in &rows {
                    let crops = logic.harvest(self, &*world, way, row.from, row.extent);
                    if !crops.is_empty() {
                        self.crops = crops;
                        self.provider = side;
                        worked = true;
                        break;
                    }
                }
            } else {
                let (food, water) = (logic.fertilizer(), logic.water(hydration));
                for row in rows.iter().take_while(|row| row.extent > 0) {
                    farmland = true;
                    if self.fertilizer >= food
                        && self.water >= water
                        && logic.cultivate(self, world, way, row.from, row.extent)
                    {
                        self.fertilizer = (self.fertilizer - food).max(0);
                        self.water = self.water.saturating_sub(water);
                        worked = true;
                    }
                }
                fed = self.fertilizer >= food;
                watered = self.water >= water;
            }
            if worked {
                break;
            }
        }
        if !self.harvesting {
            self.set(Trouble::Farmland, !farmland);
            self.set(Trouble::Fertilizer, !fed);
            self.set(Trouble::Water, !watered);
        }
        self.harvesting = !self.harvesting;
        worked
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gearbox {
    delay: i32,
    failed: i32,
    turned: i32,
}

impl Gearbox {
    const TURNS: i32 = 4;
    const ENERGY: i32 = 200;

    pub fn tick(&mut self, energy: &mut i32, clock: i64) -> bool {
        if *energy <= 0 {
            return false;
        }
        if self.delay > 0 {
            self.delay -= 1;
            return false;
        }
        let turn = Self::ENERGY / Self::TURNS;
        if self.turned < Self::TURNS && *energy >= turn {
            *energy -= turn;
            self.turned += 1;
        }
        self.turned >= Self::TURNS && clock % 5 == 0
    }

    pub fn done(&mut self, worked: bool) {
        if worked {
            self.turned = 0;
            self.failed = 0;
        } else {
            self.delay = (10 * self.failed).min(120);
            self.failed += 1;
        }
    }
}
