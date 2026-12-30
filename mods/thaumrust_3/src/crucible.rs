//! The crucible (`TileCrucible`): its water, its heat, and the aspects dissolved in it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::alembic::Alembic;
use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;
use crate::bellows::Facing;

pub const BLOCK: &str = "thaumrust_3:crucible";
/// The water that fills it, in mB. It heats only when full.
pub const CAPACITY_MB: u32 = 1000;
/// Heat stops rising from here on. The last step may pass it, as each bellows makes the steps larger.
pub const MAX_HEAT: i32 = 200;
/// It boils above this heat.
pub const BOILING_POINT: i32 = 150;

/// It holds this much of all aspects together. Of what is above, one point a tick leaks as flux.
pub const LEAKS_ABOVE: i32 = 500;

/// The sides whose alembics take what it spills, in the original's order.
pub const SPILL_SIDES: [Facing; 4] = [Facing::North, Facing::South, Facing::West, Facing::East];

pub const WATER_BUCKET: &str = "minecraft:water_bucket";
pub const BUCKET: &str = "minecraft:bucket";

/// The sound of a bucket poured in (`liquid.swim`).
pub const FILL_SOUND: &str = "minecraft:entity.generic.swim";
pub const FILL_VOLUME: f32 = 0.33;

/// The pitch of [`FILL_SOUND`] from two draws of 0 to 1.
pub fn fill_pitch(a: f32, b: f32) -> f32 {
    1.0 + (a - b) * 0.3
}

/// An item melts: at the item, and at the crucible.
pub const MELT_SOUND: &str = "thaumrust_3:bubble";
pub const BOIL_SOUND: &str = "thaumrust_3:spill";
/// An item without aspects comes back out.
pub const POP_SOUND: &str = "minecraft:entity.item.pickup";
/// It burns a creature.
pub const BURN_SOUND: &str = "minecraft:block.fire.extinguish";
pub const BURN_VOLUME: f32 = 0.4;
/// The volume of the other three.
pub const VOLUME: f32 = 0.2;
/// A bubble bursts on a boiling one.
pub const LAVA_POP: &str = "minecraft:block.lava.pop";

/// The pitch of [`MELT_SOUND`] from a draw of 0 to 1.
pub fn melt_pitch(a: f32) -> f32 {
    1.0 + a * 0.4
}

/// The pitch of [`BURN_SOUND`] from a draw of 0 to 1.
pub fn burn_pitch(a: f32) -> f32 {
    2.0 + a * 0.4
}

/// The pitch of [`POP_SOUND`] from two draws of 0 to 1.
pub fn pop_pitch(a: f32, b: f32) -> f32 {
    1.0 + (a - b) * 0.7
}

/// The volume and pitch of [`LAVA_POP`], every other time the game asks about the block, from draws of 0 to 1.
pub fn lava_pop([often, volume, pitch]: [f32; 3]) -> Option<(f32, f32)> {
    (often < 0.5).then_some((0.1 + volume * 0.1, 1.2 + pitch * 0.2))
}

/// The way an item without aspects is thrown out, from four draws of 0 to 1.
pub fn throw([a, b, c, d]: [f32; 4]) -> [f64; 3] {
    [(a - b) * 0.2, 0.35, (c - d) * 0.2].map(f64::from)
}

/// What a burn takes.
pub const BURN_DAMAGE: f32 = 1.0;
pub const BURN_KIND: &str = "minecraft:magic";
/// One burn in this many leaves 1 Flesh.
pub const FLESH_ONE_IN: i32 = 25;

/// Whether the crucible does not burn this kind of creature.
pub fn is_spared(kind: &str) -> bool {
    kind == "thaumrust_3:tallow_golem"
}

/// Counts what touches crucibles and does not melt. The original has one count for all of them, cold ones too.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Contacts(u32);

impl Contacts {
    pub const fn new() -> Self {
        Self(0)
    }

    /// One more; true for every tenth, which burns.
    pub fn touch(&mut self) -> bool {
        self.0 = (self.0 + 1) % 10;
        self.0 == 0
    }
}

/// How big the stacks are that `count` items leave in.
pub fn stacks(count: u32, max: u32) -> impl Iterator<Item = u32> {
    let max = max.max(1);
    (0..count.div_ceil(max)).map(move |at| max.min(count - at * max))
}

/// What a crucible made comes out here, by the middle of the item.
pub fn outlet(pos: [i32; 3]) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    [x + 0.5, y + 0.71, z + 0.5]
}

/// Spills aspects into the alembics on the four sides, in the order of [`SPILL_SIDES`]: first into those that hold
/// the aspect, then into any that take it. The rest becomes flux.
#[must_use = "the rest is flux"]
pub fn spill_into(alembics: &mut [Alembic], mut spilled: AspectList) -> AspectList {
    for topping_up in [true, false] {
        for alembic in &mut *alembics {
            for (aspect, amount) in spilled.clone().iter() {
                if aspect == Aspect::Unknown || (topping_up && alembic.amount(aspect) <= 0) {
                    continue;
                }
                let rest = alembic.add(aspect, amount);
                spilled.reduce(aspect, amount - rest);
            }
        }
    }
    spilled
}

/// Whether a block directly below heats the crucible: the original's fire and lava materials.
pub fn is_heat_source(block: &str) -> bool {
    matches!(
        block,
        "minecraft:lava" | "minecraft:fire" | "minecraft:soul_fire"
    )
}

/// What a crucible keeps. Pipes fill the engine's tank, which [`tick`](Self::tick) follows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crucible {
    heat: i32,
    /// Full of water, whatever liquid it was filled with.
    full: bool,
    water_mb: u32,
    aspects: AspectList,
    /// Something took aspects out of it: the rest spills at its next tick.
    spills_next: bool,
    /// Counts the stacks it melted, so that a client sees that it boils up.
    melted: u32,
}

impl Crucible {
    pub fn heat(&self) -> i32 {
        self.heat
    }

    pub fn is_full(&self) -> bool {
        self.full
    }

    /// The liquid in it, up to [`CAPACITY_MB`].
    pub fn water_mb(&self) -> u32 {
        self.water_mb
    }

    /// Whether it melts what falls in and hurts who stands in it.
    pub fn is_boiling(&self) -> bool {
        self.full && self.heat > BOILING_POINT
    }

    pub fn aspects(&self) -> &AspectList {
        &self.aspects
    }

    /// All its aspects together.
    pub fn total(&self) -> i32 {
        let amounts = self.aspects.iter().map(|(_, amount)| amount);
        amounts.fold(0, i32::saturating_add)
    }

    /// Melts a stack of `count` items with these aspects each.
    pub fn melt(&mut self, each: &AspectList, count: u32) {
        let count = i32::try_from(count).unwrap_or(i32::MAX);
        for (aspect, amount) in each.iter() {
            self.add(aspect, amount.saturating_mul(count));
        }
        self.melted = self.melted.wrapping_add(1);
    }

    /// Adds an aspect. There is no cap.
    pub fn add(&mut self, aspect: Aspect, amount: i32) {
        let room = i32::MAX - self.aspects.amount(aspect).max(0);
        if amount > 0 {
            self.aspects.add(aspect, amount.min(room));
        }
    }

    /// Takes the whole amount, and what is left spills at the next tick; or takes nothing and answers false.
    #[must_use = "nothing was taken if this is false"]
    pub fn take(&mut self, aspect: Aspect, amount: i32) -> bool {
        let taken = amount >= 0 && self.aspects.reduce(aspect, amount);
        self.spills_next |= taken;
        taken
    }

    /// Whether [`spill`](Self::spill) is due.
    pub fn spills_next(&self) -> bool {
        self.spills_next
    }

    /// Empties it, dry and cold, and returns the aspects that were in it. The water of one that never was full
    /// stays, as in the original.
    #[must_use = "the aspects go into alembics or become flux"]
    pub fn spill(&mut self) -> AspectList {
        if self.full {
            self.water_mb = 0;
        }
        self.full = false;
        self.heat = 0;
        self.spills_next = false;
        std::mem::take(&mut self.aspects)
    }

    /// One tick's leak: a point of one of its aspects, each as likely, if it holds more than [`LEAKS_ABOVE`].
    /// `below` draws from 0 up to its bound.
    pub fn leak(&mut self, below: impl FnOnce(i32) -> i32) -> Option<Aspect> {
        if self.total() <= LEAKS_ABOVE {
            return None;
        }
        let kinds = i32::try_from(self.aspects.len()).ok()?;
        let at = usize::try_from(below(kinds)).ok()?;
        let (aspect, _) = self.aspects.iter().nth(at)?;
        self.aspects.reduce(aspect, 1);
        Some(aspect)
    }

    /// How high the fluid stands in the block: 0.7 when full, and up to 0.3 more for the aspects.
    pub fn fluid_height(&self) -> f32 {
        let mut base = 0.7;
        if !self.full && self.water_mb > 0 {
            base = base / CAPACITY_MB as f32 * self.water_mb as f32;
        }
        let height = base + self.total() as f32 / LEAKS_ABOVE as f32 * 0.3;
        // Never exactly the top of the block, where the two would flicker.
        if height > 1.0 {
            1.001
        } else if height == 1.0 {
            0.9999
        } else {
            height
        }
    }

    /// The colours of its aspects.
    pub fn colours(&self) -> Vec<u32> {
        let aspects = self.aspects.iter();
        aspects.map(|(aspect, _)| aspect.color()).collect()
    }

    /// Makes it hold this much of one aspect. There is no cap: above 500 it leaks.
    pub fn set_aspect(&mut self, aspect: Aspect, amount: i32) {
        self.aspects.reduce(aspect, self.aspects.amount(aspect));
        if amount > 0 {
            self.aspects.add(aspect, amount);
        }
    }

    /// A bucket fills it at once, however much was in it; false if it is full already.
    #[must_use = "a full one leaves the bucket as it is"]
    pub fn pour_bucket(&mut self) -> bool {
        let poured = !self.full;
        if poured {
            self.fill_up();
        }
        poured
    }

    fn fill_up(&mut self) {
        self.full = true;
        self.water_mb = CAPACITY_MB;
    }

    /// One tick with `tank_mb` in the tank. The world is asked only when the answer matters: whether a heat
    /// source is below, and how many bellows stand on the four sides. True if the clients must hear of it: the
    /// water changed, or it began or stopped boiling.
    pub fn tick(
        &mut self,
        tank_mb: u32,
        heated: impl FnOnce() -> bool,
        bellows: impl FnOnce() -> i32,
    ) -> bool {
        let (was_full, was_boiling, water_before) = (self.full, self.is_boiling(), self.water_mb);
        if self.full {
            if !heated() {
                self.heat = (self.heat - 1).max(0);
            } else if self.heat < MAX_HEAT {
                self.heat += 1 + 2 * bellows();
            }
        } else if tank_mb >= CAPACITY_MB {
            self.fill_up();
        } else {
            self.water_mb = tank_mb;
        }
        (was_full, was_boiling, water_before) != (self.full, self.is_boiling(), self.water_mb)
    }
}

// What a client shows of it.

/// Where froth lies on the fluid, from two draws of 0 to 1.
pub fn froth(pos: [i32; 3], height: f32, [east, south]: [f32; 2]) -> [f64; 3] {
    over(pos, [0.2 + east * 0.6, height, 0.2 + south * 0.6])
}

/// Where froth runs over the rim, one on each side, from four draws of 0 to 1.
pub fn overflow(pos: [i32; 3], [a, b, c, d]: [f32; 4]) -> [[f64; 3]; 4] {
    [[0.0, 1.0, a], [1.0, 1.0, b], [c, 1.0, 0.0], [d, 1.0, 1.0]].map(|off| over(pos, off))
}

/// A bubble shows at one tick in this many.
pub const BUBBLE_ONE_IN: i32 = 6;
/// The bubble's place is drawn below this, twice.
pub const BUBBLE_PLACES: i32 = 22;

/// Where an aspect's bubble bursts, from two draws below [`BUBBLE_PLACES`].
pub fn bubble(pos: [i32; 3], height: f32, draws: [i32; 2]) -> [f64; 3] {
    let [x, z] = draws.map(|draw| (5 + draw) as f32 / 32.0 + 1.0 / 64.0);
    over(pos, [x, 0.05 + height, z])
}

/// A colour's red, green and blue, each 0 to 1.
pub fn rgb(colour: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((colour >> shift) & 0xFF) as f32 / 255.0)
}

fn over(pos: [i32; 3], off: [f32; 3]) -> [f64; 3] {
    std::array::from_fn(|i| f64::from(pos[i]) + f64::from(off[i]))
}

/// The crucibles a client has drawn lately: only these make bubbles.
#[derive(Debug, Default)]
pub struct Watched(BTreeMap<[i32; 3], Watch>);

#[derive(Debug)]
struct Watch {
    crucible: Crucible,
    /// The stacks it had melted at the last tick.
    melted: u32,
    /// Ticks since it was drawn.
    age: u32,
}

/// A crucible stays watched for this many ticks after it was drawn.
const LINGER: u32 = 20;

/// A watched crucible at one tick.
#[derive(Debug, PartialEq)]
pub struct Shown {
    pub pos: [i32; 3],
    pub crucible: Crucible,
    /// It melted something since the last tick.
    pub melts: bool,
}

impl Watched {
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// One is drawn. It is read only once a tick, as this comes with every frame.
    pub fn drawn(&mut self, pos: [i32; 3], read: impl FnOnce() -> Crucible) {
        match self.0.get_mut(&pos) {
            Some(watch) if watch.age == 0 => {}
            Some(watch) => {
                watch.crucible = read();
                watch.age = 0;
            }
            None => {
                let crucible = read();
                let watch = Watch {
                    melted: crucible.melted,
                    crucible,
                    age: 0,
                };
                self.0.insert(pos, watch);
            }
        }
    }

    pub fn get(&self, pos: [i32; 3]) -> Option<&Crucible> {
        self.0.get(&pos).map(|watch| &watch.crucible)
    }

    /// One tick: forgets those that no longer stand or were not drawn for a while, and returns the others.
    pub fn tick(&mut self, stands: impl Fn([i32; 3]) -> bool) -> Vec<Shown> {
        self.0
            .retain(|&pos, watch| watch.age < LINGER && stands(pos));
        let shown = self.0.iter_mut().map(|(&pos, watch)| {
            watch.age += 1;
            let now = watch.crucible.melted;
            Shown {
                pos,
                crucible: watch.crucible.clone(),
                melts: std::mem::replace(&mut watch.melted, now) != now,
            }
        });
        shown.collect()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(amounts: &[(Aspect, i32)]) -> AspectList {
        amounts.iter().copied().collect()
    }

    #[test]
    fn a_stack_melts_whole_and_without_a_cap() {
        let mut crucible = full();
        let each = list(&[(Aspect::Rock, 2), (Aspect::Fire, 1)]);
        crucible.melt(&each, 64);
        crucible.melt(&each, 400);
        let melted = list(&[(Aspect::Rock, 928), (Aspect::Fire, 464)]);
        assert_eq!(crucible.aspects(), &melted);
        assert_eq!(crucible.total(), 1392);
        crucible.melt(&list(&[(Aspect::Rock, i32::MAX)]), 64);
        assert_eq!(crucible.total(), i32::MAX);
    }

    #[test]
    fn above_500_one_point_a_tick_leaks_of_any_aspect() {
        let mut crucible = full();
        crucible.set_aspect(Aspect::Fire, 270);
        crucible.set_aspect(Aspect::Water, 232);
        let held: Vec<_> = crucible.aspects().iter().collect();
        for (at, (aspect, _)) in held.into_iter().enumerate() {
            let leaked = crucible.leak(|bound| {
                assert_eq!(bound, 2);
                at as i32
            });
            assert_eq!(leaked, Some(aspect));
        }
        assert_eq!(crucible.total(), 500);
        assert_eq!(crucible.leak(|_| panic!("500 stay")), None);
        // Leaking is not taking: nothing spills.
        assert!(!crucible.spills_next());
    }

    #[test]
    fn taking_is_all_or_nothing_and_spills_the_rest_later() {
        let mut crucible = full();
        crucible.set_aspect(Aspect::Fire, 9);
        assert!(!crucible.take(Aspect::Fire, 10));
        assert!(!crucible.take(Aspect::Water, 1));
        assert!(!crucible.take(Aspect::Fire, -1));
        assert!(!crucible.spills_next());
        assert!(crucible.take(Aspect::Fire, 4));
        assert!(crucible.spills_next());
        assert_eq!(crucible.spill(), list(&[(Aspect::Fire, 5)]));
        assert_eq!(crucible, Crucible::default());
    }

    #[test]
    fn a_spill_leaves_the_water_of_one_that_never_was_full() {
        let mut crucible = Crucible::default();
        crucible.tick(400, || false, || 0);
        assert!(crucible.spill().is_empty());
        assert_eq!(crucible.water_mb(), 400);
    }

    #[test]
    fn it_tops_up_the_same_aspect_before_it_fills_an_empty_alembic() {
        let mut alembics = [Alembic::default(), Alembic::holding(Aspect::Fire, 10)];
        let left = spill_into(&mut alembics, list(&[(Aspect::Fire, 30)]));
        assert_eq!(alembics, [Alembic::holding(Aspect::Fire, 16); 2]);
        assert_eq!(left, list(&[(Aspect::Fire, 8)]));
    }

    #[test]
    fn an_alembic_takes_one_aspect_and_never_an_unknown_one() {
        let mut alembics = [Alembic::default()];
        let spilled = list(&[(Aspect::Unknown, 3), (Aspect::Fire, 2), (Aspect::Water, 4)]);
        let left = spill_into(&mut alembics, spilled.clone());
        let (aspect, amount) = alembics[0].contents().unwrap();
        assert_ne!(aspect, Aspect::Unknown);
        assert_eq!(spilled.amount(aspect), amount);
        assert_eq!((left.amount(aspect), left.len()), (0, 2));
        assert_eq!(left.amount(Aspect::Unknown), 3);
        assert_eq!(spill_into(&mut [], spilled.clone()), spilled);
    }

    #[test]
    fn every_tenth_contact_burns_all_but_tallow_golems() {
        let mut contacts = Contacts::new();
        let burns: Vec<_> = (1..=30).filter(|_| contacts.touch()).collect();
        assert_eq!(burns, [10, 20, 30]);
        assert!(is_spared("thaumrust_3:tallow_golem"));
        assert!(!is_spared("thaumrust_3:clay_golem"));
        assert!(!is_spared("minecraft:villager"));
    }

    #[test]
    fn what_it_makes_leaves_in_whole_stacks() {
        assert_eq!(stacks(130, 64).collect::<Vec<_>>(), [64, 64, 2]);
        assert_eq!(stacks(64, 64).collect::<Vec<_>>(), [64]);
        assert_eq!(stacks(2, 1).collect::<Vec<_>>(), [1, 1]);
        assert_eq!(stacks(0, 64).count(), 0);
        assert_eq!(stacks(1, 0).count(), 1);
        assert_eq!(outlet([1, 2, -3]), [1.5, 2.71, -2.5]);
    }

    #[test]
    fn the_fluid_rises_with_water_and_aspects() {
        let mut crucible = Crucible::default();
        crucible.tick(500, || false, || 0);
        assert!((crucible.fluid_height() - 0.35).abs() < 1e-6);
        assert!(crucible.pour_bucket());
        assert_eq!(crucible.fluid_height(), 0.7);
        crucible.set_aspect(Aspect::Fire, 250);
        assert!((crucible.fluid_height() - 0.85).abs() < 1e-6);
        crucible.set_aspect(Aspect::Fire, 900);
        assert_eq!(crucible.fluid_height(), 1.001);
        assert_eq!(crucible.colours(), [Aspect::Fire.color()]);
    }

    #[test]
    fn throws_and_sounds_stay_in_their_ranges() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert_eq!(throw([0.5; 4]), [0.0, f64::from(0.35_f32), 0.0]);
        let [east, _, south] = throw([1.0, 0.0, 0.0, 1.0]);
        assert_eq!((east, south), (f64::from(0.2_f32), f64::from(-0.2_f32)));
        assert!(close(melt_pitch(0.0), 1.0) && close(melt_pitch(1.0), 1.4));
        assert!(close(burn_pitch(0.0), 2.0) && close(burn_pitch(1.0), 2.4));
        assert!(close(pop_pitch(0.0, 1.0), 0.3) && close(pop_pitch(1.0, 0.0), 1.7));
        assert_eq!(lava_pop([0.5, 0.0, 0.0]), None);
        let (volume, pitch) = lava_pop([0.4, 1.0, 0.0]).unwrap();
        assert!(close(volume, 0.2) && close(pitch, 1.2));
    }

    #[test]
    fn bubbles_and_froth_are_on_the_fluid_and_the_rim() {
        assert_eq!(froth([1, 2, 3], 0.5, [0.0; 2])[1], 2.5);
        let [west, east, north, south] = overflow([0; 3], [0.25, 0.5, 0.75, 0.0]);
        assert_eq!((west, east), ([0.0, 1.0, 0.25], [1.0, 1.0, 0.5]));
        assert_eq!((north, south), ([0.75, 1.0, 0.0], [0.0, 1.0, 1.0]));
        let [x, _, z] = bubble([0; 3], 0.7, [0, BUBBLE_PLACES - 1]);
        assert_eq!((x, z), (0.171_875, 0.828_125));
        assert_eq!(rgb(0xFF_0033), [1.0, 0.0, 0.2]);
    }

    #[test]
    fn a_client_sees_each_melting_once_and_forgets_what_it_does_not_draw() {
        let mut watched = Watched::new();
        let melts = |watched: &mut Watched| watched.tick(|_| true)[0].melts;
        let mut crucible = full();
        crucible.melt(&list(&[(Aspect::Fire, 1)]), 1);
        watched.drawn([0; 3], || crucible.clone());
        watched.drawn([0; 3], || panic!("read in this tick already"));
        assert!(!melts(&mut watched), "that was before it came into view");
        crucible.melt(&list(&[(Aspect::Fire, 1)]), 1);
        watched.drawn([0; 3], || crucible.clone());
        assert!(melts(&mut watched));
        assert!(!melts(&mut watched));
        assert_eq!(watched.get([0; 3]), Some(&crucible));
        let lingers = (0..100).take_while(|_| !watched.tick(|_| true).is_empty());
        assert_eq!(lingers.count(), 18);
        watched.drawn([0; 3], || crucible.clone());
        assert!(watched.tick(|_| false).is_empty());
    }

    fn full() -> Crucible {
        let mut crucible = Crucible::default();
        assert!(crucible.pour_bucket());
        crucible
    }

    /// Ticks until it boils.
    fn ticks_to_boil(crucible: &mut Crucible, bellows: i32) -> u32 {
        for ticks in 1..=MAX_HEAT as u32 {
            let told = crucible.tick(CAPACITY_MB, || true, || bellows);
            assert_eq!(told, crucible.is_boiling());
            if told {
                return ticks;
            }
        }
        panic!("it never boils");
    }

    #[test]
    fn it_boils_after_151_ticks_and_sooner_with_bellows() {
        for (bellows, ticks) in [(0, 151), (1, 51), (2, 31), (3, 22), (4, 17)] {
            assert_eq!(
                ticks_to_boil(&mut full(), bellows),
                ticks,
                "{bellows} bellows"
            );
        }
    }

    #[test]
    fn heat_stops_at_200_or_with_the_step_that_passes_it() {
        for (bellows, most) in [(0, 200), (1, 201), (2, 200), (3, 203), (4, 207)] {
            let mut crucible = full();
            for _ in 0..300 {
                crucible.tick(CAPACITY_MB, || true, || bellows);
            }
            assert_eq!(crucible.heat(), most, "{bellows} bellows");
        }
    }

    #[test]
    fn without_its_source_it_boils_on_for_a_while_and_cools_to_0() {
        let mut crucible = full();
        for _ in 0..250 {
            crucible.tick(CAPACITY_MB, || true, || 0);
        }
        for left in (0..MAX_HEAT).rev() {
            let told = crucible.tick(CAPACITY_MB, || false, || panic!("not asked"));
            assert_eq!(crucible.heat(), left);
            assert_eq!(crucible.is_boiling(), left > BOILING_POINT);
            assert_eq!(told, left == BOILING_POINT);
        }
        assert!(!crucible.tick(CAPACITY_MB, || false, || 0));
        assert_eq!(crucible.heat(), 0);
        assert!(crucible.is_full());
        assert_eq!(ticks_to_boil(&mut crucible, 0), 151);
    }

    #[test]
    fn it_heats_only_once_full() {
        let mut crucible = Crucible::default();
        let asked = || -> bool { panic!("not asked") };
        assert!(!crucible.tick(0, asked, || 0));
        assert!(crucible.tick(999, asked, || 0));
        assert!(!crucible.tick(999, asked, || 0));
        assert_eq!((crucible.water_mb(), crucible.is_full()), (999, false));
        // The tick that fills it does not heat it yet.
        assert!(crucible.tick(1000, asked, || 0));
        assert_eq!((crucible.water_mb(), crucible.is_full()), (1000, true));
        assert_eq!(crucible.heat(), 0);
        assert!(!crucible.tick(1000, || true, || 0));
        assert_eq!(crucible.heat(), 1);
    }

    #[test]
    fn a_bucket_fills_what_is_not_full() {
        let mut crucible = Crucible::default();
        crucible.tick(400, || false, || 0);
        assert!(crucible.pour_bucket());
        assert_eq!((crucible.water_mb(), crucible.is_full()), (1000, true));
        assert!(!crucible.pour_bucket());
    }

    #[test]
    fn only_lava_and_fire_heat_it() {
        for block in ["minecraft:lava", "minecraft:fire", "minecraft:soul_fire"] {
            assert!(is_heat_source(block), "{block}");
        }
        for block in [
            "minecraft:magma_block",
            "minecraft:stone",
            "thaumrust_3:nitor",
        ] {
            assert!(!is_heat_source(block), "{block}");
        }
    }

    #[test]
    fn a_save_keeps_everything() {
        let mut crucible = full();
        ticks_to_boil(&mut crucible, 1);
        crucible.set_aspect(Aspect::Fire, 700);
        crucible.set_aspect(Aspect::Magic, 3);
        let saved = serde_json::to_string(&crucible).unwrap();
        let read: Crucible = serde_json::from_str(&saved).unwrap();
        assert_eq!(read, crucible);
        assert!(read.is_boiling());
    }

    #[test]
    fn setting_an_aspect_replaces_only_that_one() {
        let mut crucible = Crucible::default();
        crucible.set_aspect(Aspect::Fire, 9);
        crucible.set_aspect(Aspect::Magic, 3);
        crucible.set_aspect(Aspect::Fire, 5);
        assert_eq!(crucible.aspects().amount(Aspect::Fire), 5);
        crucible.set_aspect(Aspect::Fire, 0);
        let left: Vec<_> = crucible.aspects().iter().collect();
        assert_eq!(left, [(Aspect::Magic, 3)]);
    }

    #[test]
    fn the_fill_pitch_is_within_0_3_of_1() {
        assert_eq!(fill_pitch(0.5, 0.5), 1.0);
        assert_eq!(fill_pitch(1.0, 0.0), 1.3);
        assert_eq!(fill_pitch(0.0, 1.0), 0.7);
    }
}
