//! What goes on in an apiary, a bee house and an alveary (`BeekeepingLogic`).

use super::{Bee, Caste, Modifier, Trouble, World, effects, flowers, slot};
use crate::genetics::{below, unit};
use crate::trees::Tree;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};

pub const QUEEN: usize = 0;
pub const DRONE: usize = 1;
pub const PRODUCTS: std::ops::Range<usize> = 2..9;
pub const FRAMES: std::ops::Range<usize> = 9..12;
/// Ticks until a princess and a drone are a queen.
const BREEDING: i32 = 100;
/// Ticks between two rounds of products.
const CYCLE: i32 = 550;
/// Ticks a check of the bees' troubles holds.
const CHECK: u8 = 10;
/// The flower found is looked at again once in so many ticks.
const FLOWER_CHECK: i64 = 128;
/// Cycles after which pollen no leaf took is lost.
const POLLINATIONS: u8 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Apiary,
    BeeHouse,
    Alveary,
}

impl Kind {
    pub const fn modifier(self) -> Modifier {
        match self {
            Self::Apiary => Modifier {
                production: 0.1,
                ..Modifier::NONE
            },
            Self::BeeHouse => Modifier {
                production: 0.25,
                mutation: 0.0,
                lifespan: 3.0,
                flowering: 3.0,
                decay: 0.0,
                ..Modifier::NONE
            },
            Self::Alveary => Modifier {
                territory: 2.0,
                ..Modifier::NONE
            },
        }
    }

    pub const fn slots(self) -> usize {
        match self {
            Self::Alveary => PRODUCTS.end,
            Self::Apiary | Self::BeeHouse => FRAMES.end,
        }
    }

    /// What a pipe or a player may put in a slot.
    pub fn accepts(self, slot: usize, item: &str) -> bool {
        match slot {
            QUEEN => matches!(Caste::of(item), Some(Caste::Queen | Caste::Princess)),
            DRONE => Caste::of(item) == Some(Caste::Drone),
            _ => self == Self::Apiary && FRAMES.contains(&slot) && frame(item).is_some(),
        }
    }
}

/// (cycles it lasts, genetic decay) of a frame.
pub fn frame(item: &str) -> Option<(u16, f32)> {
    match item {
        "forestry:frame_untreated" => Some((80, 0.9)),
        "forestry:frame_impregnated" => Some((240, 0.4)),
        "forestry:frame_proven" => Some((720, 0.3)),
        _ => None,
    }
}

/// Reads and writes the bee in an item: its saved form is the game side's.
pub trait Hatchery {
    fn read(&self, item: &Held) -> Option<(Caste, Bee)>;
    fn write(&self, caste: Caste, bee: &Bee) -> Held;
    /// One of a product, with the stack size the game gives it.
    fn product(&self, item: &str) -> Held;
}

/// A housing's own state; its items are the engine's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Housing {
    /// Ticks of breeding, or the queen's health.
    pub progress: i32,
    pub most: i32,
    pub throttle: i32,
    pub active: bool,
    pub troubles: Vec<Trouble>,
    /// What keeps the queen herself from working, looked at once in `CHECK` ticks.
    own_troubles: Vec<Trouble>,
    check: u8,
    /// Bees that found no room yet.
    spawn: Vec<Held>,
    flower: Option<[i32; 3]>,
    flower_wait: i32,
    memory: effects::Memory,
    /// Pollen the bees carry, and how often they looked for a leaf to take it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pollen: Option<Tree>,
    pollinations: u8,
    #[serde(skip)]
    pub slots: Vec<Option<Held>>,
}

impl Housing {
    /// The gauge of a screen, `full` pixels high.
    pub fn gauge(&self, full: i32) -> i32 {
        if self.most <= 0 {
            return 0;
        }
        (self.progress.clamp(0, self.most) * 100 / self.most) * full / 100
    }

    /// The housing's modifier with the frames in it.
    pub fn framed(&self, kind: Kind) -> Modifier {
        if kind != Kind::Apiary {
            return kind.modifier();
        }
        let frames = self.slots.iter().skip(FRAMES.start).flatten();
        let frames = frames.filter_map(|item| frame(&item.item_id));
        frames.fold(kind.modifier(), |modifier, (_, decay)| {
            modifier.framed(decay)
        })
    }

    /// Puts one stack among the products; all of it, or none if `whole`. True if some of it went in.
    fn add(&mut self, stack: &Held, whole: bool) -> bool {
        let mut left = stack.count;
        let mut after = self.slots.clone();
        for slot in after.iter_mut().take(PRODUCTS.end).skip(PRODUCTS.start) {
            if let Some(there) = slot
                && there.can_merge(stack)
            {
                let more = left.min(there.max_stack_size.saturating_sub(there.count));
                there.count += more;
                left -= more;
            }
        }
        for slot in after.iter_mut().take(PRODUCTS.end).skip(PRODUCTS.start) {
            if left > 0 && slot.is_none() {
                let count = left.min(stack.max_stack_size);
                *slot = Some(Held {
                    count,
                    ..stack.clone()
                });
                left -= count;
            }
        }
        let fits = left == 0 || (!whole && left < stack.count);
        if fits {
            self.slots = after;
        }
        fits
    }

    fn take(&mut self, slot: usize) {
        if let Some(Some(stack)) = self.slots.get_mut(slot) {
            stack.count = stack.count.saturating_sub(1);
            if stack.count == 0 {
                self.slots[slot] = None;
            }
        }
    }

    fn stop(&mut self, trouble: Trouble) {
        self.troubles.push(trouble);
        self.active = false;
    }

    /// One tick. `modifier` is the housing's with its frames or an alveary's parts.
    pub fn tick(
        &mut self,
        kind: Kind,
        modifier: &Modifier,
        world: &mut dyn World,
        nest: &dyn Hatchery,
        rng: &mut XorShift64,
    ) {
        self.troubles.clear();
        self.slots.resize(kind.slots(), None);
        while let Some(bee) = self.spawn.last().cloned() {
            if !self.add(&bee, true) {
                self.troubles.push(Trouble::NoSpace);
                break;
            }
            self.spawn.pop();
        }
        let resident = self.slots[QUEEN].as_ref().and_then(|item| nest.read(item));
        match resident {
            Some((Caste::Princess, princess)) => self.breed(princess, nest),
            Some((Caste::Queen, queen)) if queen.health <= 0 => {
                self.die(&queen, modifier, world, nest, rng);
                self.progress = 0;
                self.stop(Trouble::NoQueen);
            }
            Some((Caste::Queen, queen)) => self.work(kind, queen, modifier, world, nest, rng),
            _ => {
                self.progress = 0;
                self.stop(Trouble::NoQueen);
            }
        }
    }

    fn breed(&mut self, mut princess: Bee, nest: &dyn Hatchery) {
        self.active = false;
        let drone = self.slots[DRONE].as_ref().and_then(|item| nest.read(item));
        let Some((Caste::Drone, drone)) = drone else {
            self.troubles.push(Trouble::NoDrone);
            return;
        };
        if !self.troubles.is_empty() {
            return;
        }
        self.most = BREEDING;
        if self.progress < BREEDING {
            self.progress += 1;
            return;
        }
        princess.mate = Some(drone.genome);
        self.take(DRONE);
        self.slots[QUEEN] = Some(nest.write(Caste::Queen, &princess));
        self.progress = princess.health;
        self.most = princess.max;
        self.check = 0;
        self.flower = None;
        self.flower_wait = 0;
        self.memory = effects::Memory::default();
    }

    /// A dead queen leaves her children; one that never mated is a princess again.
    fn die(
        &mut self,
        queen: &Bee,
        modifier: &Modifier,
        world: &mut dyn World,
        nest: &dyn Hatchery,
        rng: &mut XorShift64,
    ) {
        self.slots[QUEEN] = None;
        if queen.mate.is_none() {
            self.spawn.push(nest.write(Caste::Princess, queen));
            return;
        }
        let born = queen.offspring(rng, world, modifier);
        self.spawn
            .extend(born.iter().map(|(caste, bee)| nest.write(*caste, bee)));
    }

    fn work(
        &mut self,
        kind: Kind,
        mut queen: Bee,
        modifier: &Modifier,
        world: &mut dyn World,
        nest: &dyn Hatchery,
        rng: &mut XorShift64,
    ) {
        if self.check == 0 {
            self.own_troubles = queen.troubles(world);
            self.check = CHECK;
        }
        self.check -= 1;
        self.troubles.extend(self.own_troubles.iter().copied());
        if !self.has_flower(&queen, modifier, world) {
            self.troubles.push(Trouble::NoFlower);
        }
        self.active = self.troubles.is_empty();
        self.progress = queen.health;
        self.most = queen.max;
        if !self.active {
            return;
        }
        effects::run(&queen, &mut self.memory, world, modifier, false, rng);
        self.throttle += 1;
        if self.throttle < CYCLE {
            return;
        }
        self.throttle = 0;
        for item in queen.produce(rng, world, modifier) {
            // What does not fit is lost, as in the original.
            self.add(&nest.product(item), false);
        }
        if kind == Kind::Apiary {
            self.wear();
        }
        plant(&queen, modifier, world, rng);
        self.pollinate(&queen, modifier, world, rng);
        queen.age(rng, modifier.lifespan);
        self.progress = queen.health;
        self.slots[QUEEN] = Some(nest.write(Caste::Queen, &queen));
    }

    /// `PollenHandler.doPollination`: fetches pollen, then takes it to another leaf.
    fn pollinate(
        &mut self,
        queen: &Bee,
        modifier: &Modifier,
        world: &mut dyn World,
        rng: &mut XorShift64,
    ) {
        // `isAcceptedPollinatable`: every tree is a plant of the plains.
        let kind = queen.genome.name(slot::FLOWERS);
        if matches!(kind, "flowersNether" | "flowersCacti") {
            return;
        }
        let chance = queen.genome.int(slot::FLOWERING) as f32 * modifier.flowering;
        if self.pollen.is_none() {
            self.pollinations = 0;
            if below(rng, 100) >= chance.round() as i32 {
                return;
            }
            let found = (0..20).find_map(|_| {
                let at = nearby(queen, modifier, world.pos(), rng);
                world.pollen_at(at)
            });
            self.pollen = found.filter(|pollen| !world.sift(pollen));
        }
        let Some(pollen) = &self.pollen else {
            return;
        };
        self.pollinations += 1;
        let done = below(rng, 100) < chance as i32
            && (0..30).any(|_| {
                let at = nearby(queen, modifier, world.pos(), rng);
                world.pollinate(at, pollen)
            });
        if done || self.pollinations >= POLLINATIONS {
            self.pollen = None;
        }
    }

    /// Each frame wears by a cycle, and is gone when it is worn out.
    fn wear(&mut self) {
        for slot in self.slots.iter_mut().skip(FRAMES.start) {
            let Some(item) = slot else { continue };
            let Some((lasts, _)) = frame(&item.item_id) else {
                continue;
            };
            item.damage += 1;
            if item.damage >= lasts {
                *slot = None;
            }
        }
    }

    fn has_flower(&mut self, queen: &Bee, modifier: &Modifier, world: &dyn World) -> bool {
        let kind = queen.genome.name(slot::FLOWERS);
        let area = queen.genome.area(slot::TERRITORY);
        let area = area.map(|side| (side as f32 * modifier.territory * 3.0) as i32);
        let at = world.pos();
        let low: [i32; 3] = std::array::from_fn(|i| at[i] - area[i] / 2);
        let high: [i32; 3] = std::array::from_fn(|i| low[i] + area[i]);
        if let Some(flower) = self.flower {
            // Each housing in a tick of its own.
            let turn = i64::from(at[0] * 31 + at[1] * 17 + at[2] * 7);
            if (world.time() + turn).rem_euclid(FLOWER_CHECK) != 0 {
                return true;
            }
            let inside = (0..3).all(|i| (low[i]..=high[i]).contains(&flower[i]));
            if inside && flowers::accepts(kind, &world.block(flower)) {
                return true;
            }
            self.flower = None;
            self.flower_wait = 0;
        }
        if self.flower_wait > 0 {
            self.flower_wait -= 1;
            return false;
        }
        self.flower = world.find_flower(kind, low, high);
        self.flower_wait = CYCLE;
        self.flower.is_some()
    }
}

/// Somewhere in the queen's territory round her housing at `pos`.
fn nearby(queen: &Bee, modifier: &Modifier, [x, y, z]: [i32; 3], rng: &mut XorShift64) -> [i32; 3] {
    let area = queen.genome.area(slot::TERRITORY);
    let [w, h, d] = area.map(|side| (side as f32 * modifier.territory * 3.0) as i32);
    let mut along = |side: i32| (unit(rng) * side as f32) as i32;
    let (dx, dy, dz) = (along(w), along(h), along(d));
    [x + dx - w / 2, y + dy - h / 4, z + dz - d / 2]
}

/// Now and then the bees plant a flower of their kind (`Bee.plantFlowerRandom`).
fn plant(queen: &Bee, modifier: &Modifier, world: &mut dyn World, rng: &mut XorShift64) {
    let chance = queen.genome.int(slot::FLOWERING) as f32 * modifier.flowering;
    if below(rng, 100) >= chance.round() as i32 {
        return;
    }
    for _ in 0..10 {
        let at = nearby(queen, modifier, world.pos(), rng);
        if flowers::plant(world, queen.genome.name(slot::FLOWERS), at, rng) {
            return;
        }
    }
}
