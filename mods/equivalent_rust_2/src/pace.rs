//! Time pacing shared by collectors and relays: the time factor, the side order, slot access and the World devices reach out to.

use rekkit_core::side::Direction;

use crate::item::{Item, Slots};

/// `sendEnergy` order: +y, -y, +z, -z, +x, -x.
pub const ENERGY_SIDES: [Direction; 6] = [
    Direction::Up,
    Direction::Down,
    Direction::South,
    Direction::North,
    Direction::East,
    Direction::West,
];

/// `getWOFTReciprocal`: `(1 / factor) * (machineFactor / 16)`; the default machineFactor is 16 (EEMaps), so the scale is 1.
pub fn reciprocal(factor: f32) -> f32 {
    1.0 / factor
}

/// The time factor: 0.9 per pedestal (at least 0.1) times 0.9 per watching player.
pub fn factor(pedestals: u32, watches: i32) -> f32 {
    let pedestal = 0.9_f32
        .powi(i32::try_from(pedestals).unwrap_or(i32::MAX))
        .max(0.1);
    pedestal * 0.9_f32.powi(watches)
}

/// How many of the energy sides pass `keep`, as a divisor.
pub fn sides_where(mut keep: impl FnMut(Direction) -> bool) -> i32 {
    i32::try_from(ENERGY_SIDES.into_iter().filter(|&side| keep(side)).count()).unwrap_or(0)
}

/// What a device asks of its surroundings; `amount` is what the neighbour's receive gets.
pub trait World {
    /// Whether the neighbour on `side` would take `amount` (no change).
    fn accepts(&mut self, side: Direction, amount: i32) -> bool;
    /// Gives `amount` to the neighbour on `side`; true when it took it.
    fn send(&mut self, side: Direction, amount: i32) -> bool;
    /// The bonus the neighbour on `side` adds to what it is sent (its relayBonus; 0 if none).
    fn neighbour_bonus(&mut self, side: Direction) -> i32;
    /// Whether the neighbour on `side` is a relay (relays never send to relays).
    fn is_relay(&mut self, side: Direction) -> bool;
    /// `tryDropInChest`: true when an adjacent chest took the item.
    fn to_chest(&mut self, item: Item) -> bool;
    /// Drops the item into the world.
    fn drop(&mut self, item: Item);
}

/// The item in slot `i`, if any.
pub fn slot(slots: &Slots, i: usize) -> Option<&Item> {
    slots.get(i).and_then(Option::as_ref)
}

/// The item in slot `i`, mutably, if any.
pub fn slot_mut(slots: &mut Slots, i: usize) -> Option<&mut Item> {
    slots.get_mut(i).and_then(Option::as_mut)
}

/// Empties slot `i` and returns what was in it.
pub fn take_slot(slots: &mut Slots, i: usize) -> Option<Item> {
    slots.get_mut(i).and_then(Option::take)
}

/// Sets slot `i`; a slot outside the device is left alone (the caller checks the length first).
pub fn set_slot(slots: &mut Slots, i: usize, item: Option<Item>) {
    if let Some(cell) = slots.get_mut(i) {
        *cell = item;
    }
}

/// A copy of slot `i` when `simulate`, else the slot's item taken out.
pub fn take_copy(slots: &mut Slots, i: usize, simulate: bool) -> Option<Item> {
    let cell = slots.get_mut(i)?;
    if simulate {
        cell.clone()
    } else {
        cell.take()
    }
}

/// The klein points of the star in a slot, 0 when the slot holds no star.
pub fn klein_points(item: Option<&Item>) -> i32 {
    item.filter(|held| held.star().is_some())
        .map_or(0, |held| held.points)
}

/// A bar for a star in a slot: points * scale / capacity, 0 when the slot holds no star.
pub fn klein_bar(item: Option<&Item>, scale: i32) -> i32 {
    let Some((held, star)) = item.and_then(|held| Some((held, held.star()?))) else {
        return 0;
    };
    let bar = i64::from(held.points) * i64::from(scale) / i64::from(star.capacity());
    i32::try_from(bar).unwrap_or(scale)
}
