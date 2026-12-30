//! Hungry chest (`BlockChestHungry`, `TileChestHungry`): what it swallows, its lid, its facing and its screen.

use std::sync::{Mutex, PoisonError};

pub const BLOCK: &str = "thaumrust_3:hungry_chest";
pub const TITLE: &str = "Hungry Chest";
pub const SLOTS: usize = 27;
/// The most one slot holds, whatever the item.
pub const SLOT_LIMIT: u32 = 64;

/// The screen: its size, and where the player's inventory starts.
pub const SCREEN: [f32; 2] = [176.0, 168.0];
pub const INVENTORY: [f32; 2] = [8.0, 85.0];

/// Where the slots are on the screen, in index order.
pub fn places() -> Vec<[f32; 2]> {
    (0u8..3)
        .flat_map(|row| (0u8..9).map(move |col| [col, row]))
        .map(|[col, row]| [8.0 + 18.0 * f32::from(col), 18.0 + 18.0 * f32::from(row)])
        .collect()
}

/// A stack in a slot, as an item that wants in sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    /// The same item with the same data.
    pub alike: bool,
    pub count: u32,
}

/// What a swallow changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Meal {
    /// The slots that change, with their new counts.
    pub slots: Vec<(usize, u32)>,
    /// What stays outside.
    pub left: u32,
}

impl Meal {
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

/// `Utils#mergeItemStackIntoInventory`: `count` items go onto the stacks alike, in slot order, and the rest into the
/// first empty slot. `max_stack` is the item's own.
pub fn swallow(slots: &[Option<Held>], count: u32, max_stack: u32) -> Meal {
    let max = max_stack.min(SLOT_LIMIT);
    let mut meal = Meal {
        slots: Vec::new(),
        left: count,
    };
    for (slot, held) in slots.iter().enumerate() {
        let Some(held) = held.filter(|held| held.alike) else {
            continue;
        };
        let moved = max.saturating_sub(held.count).min(meal.left);
        if moved > 0 {
            meal.slots.push((slot, held.count + moved));
            meal.left -= moved;
        }
    }
    let moved = meal.left.min(SLOT_LIMIT);
    let empty = slots.iter().position(Option::is_none);
    if let Some(slot) = empty.filter(|_| moved > 0) {
        meal.slots.push((slot, moved));
        meal.left -= moved;
    }
    meal
}

/// The box in which an item touches the chest at `pos`: the block's whole cell, a hair smaller, as
/// `Entity#doBlockCollisions` has it. An item on the lid is inside: the collision box ends a pixel lower.
pub fn touch_box(pos: [i32; 3]) -> [[f64; 3]; 2] {
    [0.001, 0.999].map(|edge| pos.map(|at| f64::from(at) + edge))
}

/// A sound: its name, volume and pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub name: &'static str,
    pub volume: f32,
    pub pitch: f32,
}

/// The sound of a swallow, from two random numbers in 0..1.
pub fn eating_sound(a: f32, b: f32) -> Sound {
    Sound {
        name: "minecraft:entity.generic.eat",
        volume: 0.25,
        pitch: (a - b) * 0.2 + 1.0,
    }
}

/// What the lid is heard doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LidNoise {
    Open,
    Close,
}

impl LidNoise {
    /// Its sound, from a random number in 0..1.
    pub fn sound(self, roll: f32) -> Sound {
        Sound {
            name: match self {
                Self::Open => "minecraft:block.chest.open",
                Self::Close => "minecraft:block.chest.close",
            },
            volume: 0.5,
            pitch: roll * 0.1 + 0.9,
        }
    }
}

const LID_STEP: f32 = 0.1;
/// Where a swallow lifts the lid to (block event 2 with 2, in tenths).
const BITE: f32 = 0.2;

/// The lid, on the server for its sounds and on each client for its drawing. 0 is closed, 1 open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lid {
    viewers: u32,
    /// The viewers the clients were last told of; only the server uses it.
    told: u32,
    angle: f32,
    previous: f32,
}

impl Lid {
    pub fn set_viewers(&mut self, viewers: u32) {
        self.viewers = viewers;
    }

    /// The number of viewers, once after each change of it: for the clients.
    pub fn news(&mut self) -> Option<u32> {
        let new = self.viewers != self.told;
        self.told = self.viewers;
        new.then_some(self.viewers)
    }

    /// A swallow: the lid snaps up, but never down.
    pub fn bite(&mut self) {
        self.angle = self.angle.max(BITE);
    }

    /// One tick (`TileChestHungry#g`).
    pub fn tick(&mut self) -> Option<LidNoise> {
        self.previous = self.angle;
        if self.viewers > 0 {
            self.angle = (self.angle + LID_STEP).min(1.0);
            return (self.previous == 0.0).then_some(LidNoise::Open);
        }
        self.angle = (self.angle - LID_STEP).max(0.0);
        (self.previous >= 0.5 && self.angle < 0.5).then_some(LidNoise::Close)
    }

    /// How far the lid is drawn open, eased as the renderer does: times a quarter turn. `partial` is the part of
    /// the tick that has passed.
    pub fn openness(&self, partial: f32) -> f32 {
        let shut = 1.0 - (self.previous + (self.angle - self.previous) * partial);
        1.0 - shut * shut * shut
    }

    /// Closed, with nothing left to move or to tell.
    fn rests(&self) -> bool {
        *self == Self::default()
    }
}

/// The lids that are not at rest, by place. `O` tells one chest from a later one at the same place. Nothing is saved.
pub struct Lids<K, O = ()>(Mutex<Vec<(K, O, Lid)>>);

impl<K, O> Default for Lids<K, O> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, O> Lids<K, O> {
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
}

impl<K: PartialEq, O: PartialEq> Lids<K, O> {
    /// Runs `f` on the lid at `key`; a closed one if none is kept, or only one of another owner.
    pub fn edit<R>(&self, key: K, owner: O, f: impl FnOnce(&mut Lid) -> R) -> R {
        let mut lids = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = lids.iter().position(|(at, _, _)| *at == key);
        let mut lid = match kept.map(|i| lids.swap_remove(i)) {
            Some((_, of, lid)) if of == owner => lid,
            _ => Lid::default(),
        };
        let out = f(&mut lid);
        if !lid.rests() {
            lids.push((key, owner, lid));
        }
        out
    }

    /// [`Lid::openness`] of the chest at `key`: for the renderer.
    pub fn openness(&self, key: &K, partial: f32) -> f32 {
        let lids = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let lid = lids.iter().find(|(at, _, _)| at == key);
        lid.map_or(0.0, |(_, _, lid)| lid.openness(partial))
    }
}

/// The side the front looks to when placed by a player who looks along `yaw`: at the player.
pub fn front(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// The front of a chest placed from steeply above or below. The original stores up or down, drawn like south.
pub const STEEP_FRONT: &str = "south";

/// Whether a player whose feet are at `feet` places a block at `pos` from steeply above or below (the piston's rule).
pub fn steep(feet: [f64; 3], pos: [i32; 3]) -> bool {
    let [x, y, z] = pos.map(f64::from);
    let eyes = feet[1] + 1.82;
    let near = (feet[0] - x).abs() < 2.0 && (feet[2] - z).abs() < 2.0;
    near && (eyes - y > 2.0 || eyes < y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alike(count: u32) -> Option<Held> {
        Some(Held { alike: true, count })
    }

    fn other(count: u32) -> Option<Held> {
        Some(Held {
            alike: false,
            count,
        })
    }

    fn meal(slots: &[(usize, u32)], left: u32) -> Meal {
        Meal {
            slots: slots.to_vec(),
            left,
        }
    }

    #[test]
    fn swallows_onto_stacks_alike_before_the_first_empty_slot() {
        let slots = [None, other(3), alike(60), None, alike(62)];
        assert_eq!(swallow(&slots, 3, 64), meal(&[(2, 63)], 0));
        assert_eq!(
            swallow(&slots, 10, 64),
            meal(&[(2, 64), (4, 64), (0, 4)], 0)
        );
    }

    #[test]
    fn leaves_what_does_not_fit() {
        let full = [other(64), alike(64)];
        assert!(swallow(&full, 5, 64).is_empty());
        assert_eq!(swallow(&full, 5, 64).left, 5);
        assert_eq!(swallow(&[other(1), alike(60)], 10, 64), meal(&[(1, 64)], 6));
    }

    #[test]
    fn stack_sizes_cap_each_slot() {
        assert_eq!(swallow(&[alike(1), None], 1, 1), meal(&[(1, 1)], 0));
        assert_eq!(
            swallow(&[alike(15), None], 3, 16),
            meal(&[(0, 16), (1, 2)], 0)
        );
        // An item that a data pack stacks higher still stops at the chest's 64.
        assert_eq!(
            swallow(&[alike(60), None], 80, 99),
            meal(&[(0, 64), (1, 64)], 12)
        );
    }

    #[test]
    fn an_item_on_the_lid_touches_and_one_beside_does_not() {
        let [low, high] = touch_box([0, 5, -1]);
        assert!(high[1] > 5.9375 && high[1] < 6.0);
        assert!(low[2] > -1.0 && high[2] < 0.0);
    }

    #[test]
    fn eats_with_a_quiet_sound() {
        let sound = eating_sound(0.75, 0.25);
        assert_eq!(sound.name, "minecraft:entity.generic.eat");
        assert_eq!(sound.volume, 0.25);
        assert!((sound.pitch - 1.1).abs() < 1e-6);
    }

    #[test]
    fn a_swallow_snaps_the_lid_to_a_fifth_and_it_falls_silently() {
        let mut lid = Lid::default();
        lid.bite();
        assert_eq!(lid.angle, 0.2);
        assert_eq!(lid.tick(), None);
        assert!((lid.angle - 0.1).abs() < 1e-6);
        assert_eq!(lid.tick(), None);
        assert_eq!(lid.tick(), None);
        assert!(lid.rests());
        // An open lid does not snap down.
        lid.angle = 0.7;
        lid.bite();
        assert_eq!(lid.angle, 0.7);
    }

    #[test]
    fn the_lid_moves_a_tenth_a_tick_with_the_chest_sounds() {
        let mut lid = Lid::default();
        lid.set_viewers(1);
        let noises: Vec<_> = (0..12).map(|_| lid.tick()).collect();
        assert_eq!(noises[0], Some(LidNoise::Open));
        assert!(noises[1..].iter().all(Option::is_none));
        assert_eq!(lid.angle, 1.0);
        lid.set_viewers(0);
        let noises: Vec<_> = (0..12).map(|_| lid.tick()).collect();
        let closing = noises.iter().flatten().collect::<Vec<_>>();
        assert_eq!(closing, [&LidNoise::Close]);
        assert_eq!(lid.angle, 0.0);

        let open = LidNoise::Open.sound(0.5);
        assert_eq!(
            (open.name, open.volume),
            ("minecraft:block.chest.open", 0.5)
        );
        assert!((open.pitch - 0.95).abs() < 1e-6);
        let close = LidNoise::Close.sound(0.0);
        assert_eq!(
            (close.name, close.pitch),
            ("minecraft:block.chest.close", 0.9)
        );
    }

    #[test]
    fn the_lid_is_drawn_eased_between_ticks() {
        let mut lid = Lid::default();
        assert_eq!(lid.openness(0.5), 0.0);
        lid.set_viewers(1);
        lid.tick();
        assert!((lid.openness(1.0) - (1.0 - 0.9f32.powi(3))).abs() < 1e-6);
        assert!((lid.openness(0.5) - (1.0 - 0.95f32.powi(3))).abs() < 1e-6);
    }

    #[test]
    fn viewers_are_told_once_a_change() {
        let mut lid = Lid::default();
        assert_eq!(lid.news(), None);
        lid.set_viewers(2);
        assert_eq!(lid.news(), Some(2));
        assert_eq!(lid.news(), None);
        lid.set_viewers(0);
        assert_eq!(lid.news(), Some(0));
    }

    #[test]
    fn lids_are_kept_while_they_move_and_belong_to_one_chest() {
        let lids = Lids::new();
        lids.edit(1, 'a', Lid::bite);
        assert!(lids.openness(&1, 1.0) > 0.0);
        assert_eq!(lids.openness(&2, 1.0), 0.0);
        // Another chest at the same place starts closed.
        lids.edit(1, 'b', |lid| assert!(lid.rests()));
        assert!(lids.0.lock().unwrap().is_empty());
        lids.edit(1, 'b', Lid::bite);
        for _ in 0..3 {
            lids.edit(1, 'b', Lid::tick);
        }
        assert!(lids.0.lock().unwrap().is_empty());
    }

    #[test]
    fn the_front_looks_at_the_player() {
        let fronts = [0.0, 90.0, 180.0, -90.0, 360.0].map(front);
        assert_eq!(fronts, ["north", "east", "south", "west", "north"]);
        assert!(!steep([0.5, 0.0, 1.5], [0, 0, 0]));
        assert!(steep([0.5, 1.0, 1.5], [0, 0, 0]));
        assert!(!steep([0.5, 1.0, 2.5], [0, 0, 0]));
        assert!(steep([0.5, 0.0, 0.5], [0, 2, 0]));
    }

    #[test]
    fn the_slots_are_the_chest_screens() {
        let places = places();
        assert_eq!(places.len(), SLOTS);
        assert_eq!((places[0], places[10]), ([8.0, 18.0], [26.0, 36.0]));
        assert_eq!(places[26], [152.0, 54.0]);
    }
}
