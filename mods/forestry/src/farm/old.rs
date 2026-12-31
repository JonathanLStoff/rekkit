//! The 1.4.7 planters and harvesters: one machine that tends a field round it.

use super::templates::*;
use super::*;

/// What a machine stores, takes at a time and works at, in RF (1 MJ is 10 RF).
#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub capacity: i32,
    pub max_in: i32,
    pub work: i32,
}

/// How often a machine with power works, in ticks.
pub const EVERY: i64 = 5;
/// Cells of a plan a planter looks at in one turn (`Config.planterThrottle`).
const PLANTER_THROTTLE: usize = 10;
/// Cells of its box a harvester looks at in one turn (`Config.harvesterThrottle`).
const HARVESTER_THROTTLE: usize = 200;

pub const SOIL: std::ops::Range<usize> = 0..4;
pub const GERMLINGS: std::ops::Range<usize> = 4..8;
pub const WASTE: std::ops::Range<usize> = 8..12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planter {
    Saplings,
    Seeds,
    Rubber,
    Herbaceous,
    Bog,
    Mushroom,
    Netherwarts,
}

/// One plane of a plan and where its corner is from the machine.
#[derive(Clone, Copy)]
struct Plan(&'static [&'static str], Pos);

impl Plan {
    fn len(self) -> usize {
        self.0.len() * self.0[0].len()
    }

    /// The mark and the place of a cell, for a machine at `at`.
    fn cell(self, at: Pos, i: usize) -> (u8, Pos) {
        let wide = self.0[0].len();
        let (x, z) = (i / wide, i % wide);
        let place = add(add(at, self.1), [x as i32, 0, z as i32]);
        (self.0[x].as_bytes()[z], place)
    }
}

/// Where a planter is in its plans.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tended {
    site: usize,
    soil: usize,
    plants: usize,
}

impl Planter {
    pub const POWER: Power = Power {
        capacity: 5000,
        max_in: 300,
        work: 300,
    };

    pub const ALL: [Self; 7] = [
        Self::Saplings,
        Self::Seeds,
        Self::Rubber,
        Self::Herbaceous,
        Self::Bog,
        Self::Mushroom,
        Self::Netherwarts,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Saplings => "planter_saplings",
            Self::Seeds => "planter_seeds",
            Self::Rubber => "planter_rubber",
            Self::Herbaceous => "planter_herbaceous",
            Self::Bog => "planter_bog",
            Self::Mushroom => "planter_mushroom",
            Self::Netherwarts => "planter_netherwarts",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Saplings => "Arboretum",
            Self::Seeds => "Farm",
            Self::Rubber => "Rubber Farm",
            Self::Herbaceous => "Pumpkin Farm",
            Self::Bog => "Peat Bog",
            Self::Mushroom => "Mushroom Farm",
            Self::Netherwarts => "Netherwart Farm",
        }
    }

    /// The slots its screen shows, in the order of their places there.
    pub fn shown(self) -> Vec<usize> {
        match self {
            Self::Seeds | Self::Netherwarts => (0..8).collect(),
            Self::Bog => SOIL.chain(WASTE).collect(),
            _ => (0..12).collect(),
        }
    }

    /// The item it lays, the block that makes, and what it digs out for it.
    fn soil(self) -> (&'static str, &'static str, &'static str) {
        const SAND: &str = "minecraft:sand";
        match self {
            Self::Saplings | Self::Rubber => (HUMUS, HUMUS, SAND),
            Self::Seeds | Self::Herbaceous => (DIRT, FARMLAND, DIRT),
            Self::Bog => (BOG, BOG, DIRT),
            Self::Mushroom => ("minecraft:mycelium", "minecraft:mycelium", DIRT),
            Self::Netherwarts => ("minecraft:soul_sand", "minecraft:soul_sand", DIRT),
        }
    }

    /// What it hands out for a block it dug away.
    fn disposal(self) -> &'static str {
        match self {
            Self::Bog | Self::Mushroom => DIRT,
            _ => "minecraft:sand",
        }
    }

    fn ground(self) -> Plan {
        match self {
            Self::Saplings | Self::Rubber | Self::Mushroom => Plan(&SAPLING_SOIL, [-6, 0, -6]),
            Self::Seeds | Self::Bog => Plan(&FARM_SOIL, [-7, 0, -7]),
            Self::Herbaceous => Plan(&PUMPKIN_SOIL, [-6, -1, -6]),
            Self::Netherwarts => Plan(&WART_SOIL, [-7, 0, -7]),
        }
    }

    fn plants(self) -> Option<Plan> {
        Some(match self {
            Self::Saplings | Self::Rubber | Self::Mushroom => Plan(&SAPLING_PLANTS, [-6, 1, -6]),
            Self::Seeds => Plan(&WHEAT_PLANTS, [-7, 1, -7]),
            Self::Herbaceous => Plan(&PUMPKIN_PLANTS, [-6, 0, -6]),
            Self::Netherwarts => Plan(&WART_PLANTS, [-7, 1, -7]),
            Self::Bog => return None,
        })
    }

    /// (the box it clears first, its corner, whether a cell of it is left alone).
    fn site(self) -> (Pos, Pos, fn(i32, i32) -> bool) {
        fn marked(plane: &[&str], x: i32, z: i32) -> bool {
            plane[x as usize].as_bytes()[z as usize] == b'-'
        }
        match self {
            Self::Saplings | Self::Rubber => ([15, 10, 15], [-7, 0, -7], |x, z| {
                marked(&ARBORETUM_SITE, x, z)
            }),
            Self::Mushroom => ([17, 10, 17], [-8, 0, -8], |x, z| {
                (5..12).contains(&x) && (5..12).contains(&z)
            }),
            Self::Herbaceous => ([13, 7, 13], [-6, -1, -6], |x, z| {
                (5..8).contains(&x) && (5..8).contains(&z)
            }),
            _ => ([15, 6, 15], [-7, 0, -7], |x, z| marked(&FARM_SITE, x, z)),
        }
    }

    /// `sapling`: whether the item is one.
    pub fn takes(self, slot: usize, item: &str, sapling: bool) -> bool {
        if SOIL.contains(&slot) {
            return item == self.soil().0;
        }
        GERMLINGS.contains(&slot)
            && match self {
                Self::Saplings => sapling,
                Self::Rubber => item == RUBBER_SAPLING,
                Self::Seeds => matches!(
                    item,
                    "minecraft:wheat_seeds" | "minecraft:potato" | "minecraft:carrot"
                ),
                Self::Herbaceous => {
                    matches!(item, "minecraft:pumpkin_seeds" | "minecraft:melon_seeds")
                }
                Self::Mushroom => {
                    matches!(item, "minecraft:brown_mushroom" | "minecraft:red_mushroom")
                }
                Self::Netherwarts => item == "minecraft:nether_wart",
                Self::Bog => false,
            }
    }

    /// The slots a pipe at a side reaches: soil below, germlings on top, waste round it.
    pub fn side(side: rekkit_core::side::Direction) -> std::ops::Range<usize> {
        use rekkit_core::side::Direction;
        match side {
            Direction::Down => SOIL,
            Direction::Up => GERMLINGS,
            _ => WASTE,
        }
    }

    /// One turn (`Planter.doWork`); it costs `POWER.work` whatever comes of it.
    pub fn work(
        self,
        world: &mut dyn World,
        at: Pos,
        slots: &mut [Option<Held>],
        cleared: &mut bool,
        tended: &mut Tended,
    ) {
        if !*cleared {
            *cleared = self.clear(world, at, &mut tended.site);
            return;
        }
        self.irrigate(world, at);
        if !self.lay(world, at, slots, &mut tended.soil) {
            self.plant(world, at, slots, &mut tended.plants);
        }
    }

    /// Takes the next block off the site; true when there is none left.
    fn clear(self, world: &mut dyn World, at: Pos, next: &mut usize) -> bool {
        let ([wide, high, long], corner, kept) = self.site();
        while *next < (wide * high * long) as usize {
            let i = *next as i32;
            *next += 1;
            let cell = [i / long % wide, i / (long * wide), i % long];
            let place = add(add(at, corner), cell);
            if place == at || kept(cell[0], cell[2]) || air(world, place) {
                continue;
            }
            if world.unbreakable(place) || world.block(place).starts_with("forestry:harvester_") {
                continue;
            }
            for stack in world.drops(place) {
                world.spawn(place, stack);
            }
            world.destroy(place);
            return false;
        }
        *next = 0;
        true
    }

    fn irrigate(self, world: &mut dyn World, at: Pos) {
        let plan = self.ground();
        let (_, ground, waste) = self.soil();
        let dry = (0..plan.len()).find_map(|i| {
            let (mark, place) = plan.cell(at, i);
            let banks = [[-1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1]];
            let banked = |side: &Pos| {
                let block = world.block(add(place, *side));
                block == ground || block == waste
            };
            let wanted = mark == b'w' && world.block(place) != WATER;
            (wanted && banks.iter().all(banked)).then_some(place)
        });
        if let Some(place) = dry {
            world.set(place, WATER, &[("level", "0")]);
        }
    }

    /// Lays one block of soil; false when it laid none.
    fn lay(
        self,
        world: &mut dyn World,
        at: Pos,
        slots: &mut [Option<Held>],
        next: &mut usize,
    ) -> bool {
        let plan = self.ground();
        let (item, ground, waste) = self.soil();
        for _ in 0..PLANTER_THROTTLE {
            if *next >= plan.len() {
                *next = 0;
                return false;
            }
            let (mark, place) = plan.cell(at, *next);
            let above = add(place, [0, 1, 0]);
            let free = air(world, above) || world.block(above) == "minecraft:snow";
            if mark != b'g' || world.unbreakable(place) || world.block(place) == ground || !free {
                *next += 1;
                continue;
            }
            let block = world.block(place);
            let slot = SOIL.clone().find(|&slot| {
                let soil = slots[slot].as_ref();
                soil.is_some_and(|soil| soil.item_id == item)
            });
            let dug = block == waste
                || (waste == DIRT
                    && matches!(block.as_str(), "minecraft:grass_block" | "minecraft:gravel"));
            // `collectSand`: it is dug out even with no soil to put there.
            if dug {
                stow(&mut slots[WASTE], &mut self.waste(world));
                world.set(place, "minecraft:air", &[]);
            }
            let laid = slot.is_some_and(|slot| {
                let set = world.set(place, ground, &[]);
                if set {
                    use_one(&mut slots[slot]);
                }
                set
            });
            if laid {
                *next += 1;
            }
            return laid;
        }
        false
    }

    fn waste(self, world: &dyn World) -> Held {
        let item = self.disposal();
        Held::new(item, 1).with_max_stack(world.max_stack(item))
    }

    fn plant(self, world: &mut dyn World, at: Pos, slots: &mut [Option<Held>], next: &mut usize) {
        let Some(plan) = self.plants() else {
            return;
        };
        let ground = self.soil().1;
        for _ in 0..PLANTER_THROTTLE {
            if *next >= plan.len() {
                *next = 0;
                return;
            }
            let (mark, place) = plan.cell(at, *next);
            *next += 1;
            if mark != b's' || !air(world, place) || world.block(add(place, [0, -1, 0])) != ground {
                continue;
            }
            for slot in GERMLINGS {
                let seed = slots[slot].as_ref().map(|stack| stack.item_id.clone());
                if let Some((block, properties)) = seed.and_then(|seed| sown(world, &seed))
                    && world.set(place, &block, properties)
                {
                    use_one(&mut slots[slot]);
                    return;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harvester {
    Sapling,
    Seeds,
    Rubber,
    Herbaceous,
    Peat,
    Cacti,
    Mushroom,
    Reeds,
    Netherwart,
}

/// Where a harvester is in its box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Swung {
    at: usize,
    /// The next block of a tree it is taking down.
    next: Option<Pos>,
}

pub const HARVEST: std::ops::Range<usize> = 0..4;
pub const WINDFALL: std::ops::Range<usize> = 4..8;

impl Harvester {
    pub const POWER: Power = Power {
        capacity: 5000,
        max_in: 400,
        work: 400,
    };

    pub const ALL: [Self; 9] = [
        Self::Sapling,
        Self::Seeds,
        Self::Rubber,
        Self::Herbaceous,
        Self::Peat,
        Self::Cacti,
        Self::Mushroom,
        Self::Reeds,
        Self::Netherwart,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sapling => "harvester_sapling",
            Self::Seeds => "harvester_seeds",
            Self::Rubber => "harvester_rubber",
            Self::Herbaceous => "harvester_herbaceous",
            Self::Peat => "harvester_peat",
            Self::Cacti => "harvester_cacti",
            Self::Mushroom => "harvester_mushroom",
            Self::Reeds => "harvester_reeds",
            Self::Netherwart => "harvester_netherwart",
        }
    }

    /// Whether what it cut and what fell come out of different sides.
    pub fn sided(self) -> bool {
        matches!(self, Self::Sapling | Self::Rubber)
    }

    /// Whether a pipe on a side may take from a slot.
    pub fn gives(self, side: rekkit_core::side::Direction, slot: usize) -> bool {
        use rekkit_core::side::Direction;
        let level = !matches!(side, Direction::Down | Direction::Up);
        !self.sided() || level == HARVEST.contains(&slot)
    }

    fn high(self) -> usize {
        match self {
            Self::Peat | Self::Cacti | Self::Reeds => 6,
            _ => 13,
        }
    }

    fn crop(self, world: &dyn World, at: Pos) -> Option<Crop> {
        let block = world.block(at);
        let stalk = |plant: &str| (0..3).all(|down| world.block(add(at, [0, -down, 0])) == plant);
        let ready = match self {
            Self::Sapling => world.tagged(at, "minecraft:leaves"),
            Self::Rubber => wet_hole(world, at).is_some(),
            Self::Seeds => {
                block != "minecraft:nether_wart" && block != "minecraft:cocoa" && ripe(world, at)
            }
            Self::Netherwart => block == "minecraft:nether_wart" && ripe(world, at),
            Self::Herbaceous => matches!(block.as_str(), "minecraft:pumpkin" | "minecraft:melon"),
            Self::Mushroom => matches!(
                block.as_str(),
                "minecraft:brown_mushroom_block" | "minecraft:red_mushroom_block"
            ),
            Self::Peat => peat(world, at),
            Self::Cacti => stalk("minecraft:cactus"),
            Self::Reeds => stalk("minecraft:sugar_cane"),
        };
        ready.then(|| Crop::new(world, at))
    }

    fn windfall(self, world: &dyn World, item: &str) -> bool {
        match self {
            Self::Sapling => {
                item == "minecraft:apple" || world.item_tagged(item, "minecraft:saplings")
            }
            Self::Rubber => matches!(item, RUBBER_SAPLING | RESIN),
            _ => false,
        }
    }

    /// One turn (`Harvester.doWork`); it costs `POWER.work` whatever comes of it.
    pub fn work(
        self,
        world: &mut dyn World,
        at: Pos,
        slots: &mut [Option<Held>],
        finished: &mut bool,
        swung: &mut Swung,
    ) {
        const WIDE: usize = 21;
        if let Some(next) = swung.next.take() {
            if let Some(crop) = self.crop(world, next) {
                self.cut(world, crop, slots, swung);
            }
            return;
        }
        if *finished {
            *finished = false;
            swung.at = 0;
        }
        for _ in 0..HARVESTER_THROTTLE {
            let i = swung.at;
            if i >= WIDE * WIDE * self.high() {
                *finished = true;
                break;
            }
            swung.at += 1;
            let cell = [i / WIDE % WIDE, i / (WIDE * WIDE), i % WIDE].map(|v| v as i32);
            let place = add(add(at, [-10, -2, -10]), cell);
            if let Some(crop) = self.crop(world, place) {
                self.cut(world, crop, slots, swung);
                break;
            }
        }
        self.gather(world, at, slots);
    }

    fn cut(self, world: &mut dyn World, crop: Crop, slots: &mut [Option<Held>], swung: &mut Swung) {
        let at = crop.at;
        for mut stack in crop.harvest(world).unwrap_or_default() {
            stow(&mut slots[HARVEST], &mut stack);
        }
        // A tree or a giant mushroom is followed up, then down.
        if matches!(self, Self::Sapling | Self::Mushroom) {
            let near = [add(at, [0, 1, 0]), add(at, [0, -1, 0])];
            swung.next = near
                .into_iter()
                .find(|&near| self.crop(world, near).is_some());
        }
    }

    fn gather(self, world: &mut dyn World, at: Pos, slots: &mut [Option<Held>]) {
        if !self.sided() {
            return;
        }
        let low = add(at, [-10, -2, -10]);
        for (id, stack) in world.loose(low, add(low, [21, self.high() as i32, 21])) {
            if !self.windfall(world, &stack.item_id) {
                continue;
            }
            let mut after = slots[WINDFALL].to_vec();
            let mut left = stack;
            stow(&mut after, &mut left);
            if left.count == 0 && world.pick_up(id) {
                slots[WINDFALL].clone_from_slice(&after);
            }
        }
    }
}
