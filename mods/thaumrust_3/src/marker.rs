//! Markers: what golems look for. Each loaded marker is on a list with the containers, water and jars it
//! touches; the golems' goals ask the list by place and colour.
//!
//! The usual way: take the markers around the golem from the glue (`glue::blocks::marker::around`), then
//! - to walk: [`containers`], [`jars`], [`nearest_water`];
//! - to work, once there: [`containers_beside`], [`jars_beside`], [`water_beside`].
//!
//! Distances are from the golem's feet, squared, to the middle of a block; to water, to its low corner, as in
//! the original. A colour is 0 to 15, white first; [`ANY`] fits every marker.

use rekkit_core::side::Direction;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The markers' names without namespace, by colour.
pub const NAMES: [&str; 16] = [
    "white_marker",
    "orange_marker",
    "magenta_marker",
    "light_blue_marker",
    "yellow_marker",
    "lime_marker",
    "pink_marker",
    "gray_marker",
    "light_gray_marker",
    "cyan_marker",
    "purple_marker",
    "blue_marker",
    "brown_marker",
    "green_marker",
    "red_marker",
    "black_marker",
];

/// The colour of a golem that takes any marker.
pub const ANY: i8 = -1;

/// The jar golems fill; the brain in a jar is not one.
pub const JAR: &str = "thaumrust_3:warded_jar";

/// Furnaces have different slots on each side: only a marker above or below one marks it.
const FURNACES: [&str; 3] = [
    "minecraft:furnace",
    "minecraft:blast_furnace",
    "minecraft:smoker",
];

/// Ticks between two looks at the neighbours when none of them changed.
const RENEW_TICKS: u32 = 100;
/// Water in a tank counts from one bucket, in mB.
pub const WATER_NEEDED: u64 = 1000;
/// No golem looks for markers further than this, in blocks.
pub const LOOK: f64 = 40.0;

const CONTAINER_MARKER_SQ: f64 = 10.0;
const MARKER_SQ: f64 = 8.0;
const REACH_SQ: f64 = 5.0;
const WATER_REACH_SQ: f64 = 6.0;

pub type Pos = [i32; 3];

/// The colour of a marker block, None for any other block.
pub fn color_of(block: &str) -> Option<u8> {
    let name = block.strip_prefix("thaumrust_3:")?;
    let color = NAMES.iter().position(|marker| *marker == name)?;
    u8::try_from(color).ok()
}

pub fn fits(marker: u8, golem: i8) -> bool {
    golem == ANY || i8::try_from(marker) == Ok(golem)
}

/// Whether a marker on `side` of this container marks it.
pub fn marks_side(block: &str, side: Direction) -> bool {
    !FURNACES.contains(&block) || matches!(side, Direction::Down | Direction::Up)
}

pub fn beside(pos: Pos, side: Direction) -> Pos {
    let step = side.offset();
    std::array::from_fn(|i| pos[i] + step[i])
}

/// The side of `block` that a marker at `marker` touches, which is the side a golem uses.
pub fn touched(marker: Pos, block: Pos) -> Option<Direction> {
    let side = Direction::ALL
        .into_iter()
        .find(|side| beside(marker, *side) == block)?;
    Some(side.opposite())
}

/// What a block next to a marker is to golems.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Role {
    pub container: bool,
    pub water: bool,
    pub jar: bool,
}

/// What a marker touches, in the order down, up, north, south, west, east.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Neighbours {
    pub containers: Vec<Pos>,
    pub water: Vec<Pos>,
    pub jars: Vec<Pos>,
}

impl Neighbours {
    /// `role` answers for the block at a place, which lies in that direction from the marker.
    pub fn look(marker: Pos, mut role: impl FnMut(Pos, Direction) -> Role) -> Self {
        let mut found = Self::default();
        for side in Direction::ALL {
            let at = beside(marker, side);
            let role = role(at, side);
            for (is, list) in [
                (role.container, &mut found.containers),
                (role.water, &mut found.water),
                (role.jar, &mut found.jars),
            ] {
                if is {
                    list.push(at);
                }
            }
        }
        found
    }
}

/// A marker in the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    pub pos: Pos,
    pub color: u8,
    pub near: Neighbours,
}

// The list.

#[derive(Debug, Default)]
struct Entry {
    age: u32,
    /// A neighbour changed, or it is new.
    due: bool,
    near: Neighbours,
}

/// The loaded markers, by dimension. A marker comes on it with its first tick, and leaves it when a golem's
/// look finds its place unloaded or without a marker. Nothing of it is saved.
pub struct Markers<D>(Mutex<Option<HashMap<D, HashMap<Pos, Entry>>>>);

impl<D> Default for Markers<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D> Markers<D> {
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    fn lock(&self) -> MutexGuard<'_, Option<HashMap<D, HashMap<Pos, Entry>>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The server stopped: another world may come next.
    pub fn clear(&self) {
        *self.lock() = None;
    }

    /// A neighbour of the marker at `pos` changed. In every dimension: a look too many does no harm.
    pub fn changed(&self, pos: Pos) {
        for here in self.lock().iter_mut().flat_map(HashMap::values_mut) {
            if let Some(entry) = here.get_mut(&pos) {
                entry.due = true;
            }
        }
    }
}

impl<D: Eq + Hash> Markers<D> {
    /// A marker's tick, which puts it on the list. True: look at its neighbours now and [`Self::set`] them.
    pub fn tick(&self, dimension: D, pos: Pos) -> bool {
        let mut all = self.lock();
        let here = all.get_or_insert_default().entry(dimension).or_default();
        let entry = here.entry(pos).or_insert_with(|| Entry {
            due: true,
            ..Entry::default()
        });
        entry.age = entry.age.wrapping_add(1);
        std::mem::take(&mut entry.due) || entry.age.is_multiple_of(RENEW_TICKS)
    }

    pub fn set(&self, dimension: &D, pos: Pos, near: Neighbours) {
        let mut all = self.lock();
        let here = all.as_mut().and_then(|all| all.get_mut(dimension));
        if let Some(entry) = here.and_then(|here| here.get_mut(&pos)) {
            entry.near = near;
        }
    }

    /// The markers within [`LOOK`] of `from`, nearest first. `color` answers what marker stands at a place
    /// now; where it answers None, the marker is gone and leaves the list.
    pub fn around(
        &self,
        dimension: &D,
        from: [f64; 3],
        mut color: impl FnMut(Pos) -> Option<u8>,
    ) -> Vec<Marker> {
        let mut near: Vec<(Pos, Neighbours)> = {
            let all = self.lock();
            let here = all.as_ref().and_then(|all| all.get(dimension));
            here.into_iter()
                .flatten()
                .filter(|(pos, _)| middle_sq(from, **pos) <= LOOK * LOOK)
                .map(|(pos, entry)| (*pos, entry.near.clone()))
                .collect()
        };
        near.sort_by(|(a, _), (b, _)| {
            let order = middle_sq(from, *a).total_cmp(&middle_sq(from, *b));
            order.then_with(|| a.cmp(b))
        });
        // Asked without the lock: the answer comes from the engine.
        let mut gone = Vec::new();
        let mut found = Vec::new();
        for (pos, near) in near {
            match color(pos) {
                Some(color) => found.push(Marker { pos, color, near }),
                None => gone.push(pos),
            }
        }
        if !gone.is_empty() {
            let mut all = self.lock();
            if let Some(here) = all.as_mut().and_then(|all| all.get_mut(dimension)) {
                here.retain(|pos, _| !gone.contains(pos));
            }
        }
        found
    }
}

// The golems' questions.

fn sq(from: [f64; 3], to: [f64; 3]) -> f64 {
    (0..3).map(|i| (to[i] - from[i]).powi(2)).sum()
}

/// From a golem's feet to the middle of a block, squared.
pub fn middle_sq(from: [f64; 3], block: Pos) -> f64 {
    sq(from, block.map(|c| f64::from(c) + 0.5))
}

/// To the block's low corner, which the original measures for water.
fn corner_sq(from: [f64; 3], block: Pos) -> f64 {
    sq(from, block.map(f64::from))
}

/// How far a golem finds marked containers; `perceptive` with the perception core. Its spectacles do not
/// matter here, but do for the walk there ([`walk_range`]).
pub fn container_range(perceptive: bool) -> f64 {
    if perceptive { 32.0 } else { 24.0 }
}

/// How far a golem walks to marked water, jars and containers.
pub fn walk_range(perceptive: bool, spectacles: bool) -> f64 {
    match (perceptive, spectacles) {
        (true, false) => 32.0,
        (false, false) => 20.0,
        // Times 1.2, whole blocks.
        (true, true) => 38.0,
        (false, true) => 24.0,
    }
}

/// A container or jar with a marker on one of its sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marked {
    pub pos: Pos,
    /// The side the marker is on: the golem uses the slots of this side.
    pub side: Direction,
}

fn marked(marker: &Marker, blocks: &[Pos]) -> Vec<Marked> {
    let mark = |pos: &Pos| touched(marker.pos, *pos).map(|side| Marked { pos: *pos, side });
    blocks.iter().filter_map(mark).collect()
}

fn of_color(markers: &[Marker], color: i8) -> impl Iterator<Item = &Marker> {
    markers.iter().filter(move |m| fits(m.color, color))
}

/// The marked containers nearer than `range` (see [`container_range`]). One with two markers comes twice, with
/// both sides. What they hold or have room for is the caller's to ask.
pub fn containers(markers: &[Marker], golem: [f64; 3], color: i8, range: f64) -> Vec<Marked> {
    of_color(markers, color)
        .flat_map(|marker| marked(marker, &marker.near.containers))
        .filter(|found| middle_sq(golem, found.pos) < range * range)
        .collect()
}

/// The marked containers a golem reaches from where it stands. As in the original, only those nearer than all
/// before them, so the nearest is last; with `each_marker` (advanced golems) that starts again at every marker.
pub fn containers_beside(
    markers: &[Marker],
    golem: [f64; 3],
    color: i8,
    each_marker: bool,
) -> Vec<Marked> {
    let mut found = Vec::new();
    let mut nearest = f64::MAX;
    for marker in of_color(markers, color) {
        if middle_sq(golem, marker.pos) >= CONTAINER_MARKER_SQ {
            continue;
        }
        if each_marker {
            nearest = f64::MAX;
        }
        for container in marked(marker, &marker.near.containers) {
            let distance = middle_sq(golem, container.pos);
            if distance < nearest && distance <= REACH_SQ {
                nearest = distance;
                found.push(container);
            }
        }
    }
    found
}

/// The marker colour an advanced stone golem takes for one of its six slots, None if the slot has no marker:
/// one without a colour takes any only when no slot has a colour, or when the golem carries something.
pub fn stone_slot_color(colors: &[i8; 6], slot: usize, carrying: bool) -> Option<i8> {
    let color = *colors.get(slot)?;
    let any = carrying || colors.iter().all(|color| *color < 0);
    (color != ANY || any).then_some(color)
}

/// The jars of markers within `range` (see [`walk_range`]).
pub fn jars(markers: &[Marker], golem: [f64; 3], color: i8, range: f64) -> Vec<Marked> {
    of_color(markers, color)
        .filter(|marker| middle_sq(golem, marker.pos) <= range * range)
        .flat_map(|marker| marked(marker, &marker.near.jars))
        .collect()
}

/// The marked jars a golem reaches from where it stands.
pub fn jars_beside(markers: &[Marker], golem: [f64; 3], color: i8) -> Vec<Marked> {
    of_color(markers, color)
        .filter(|marker| middle_sq(golem, marker.pos) <= MARKER_SQ)
        .flat_map(|marker| marked(marker, &marker.near.jars))
        .filter(|jar| middle_sq(golem, jar.pos) <= REACH_SQ)
        .collect()
}

/// The nearest water of the markers within `range` (see [`walk_range`]).
pub fn nearest_water(markers: &[Marker], golem: [f64; 3], color: i8, range: f64) -> Option<Pos> {
    of_color(markers, color)
        .filter(|marker| middle_sq(golem, marker.pos) <= range * range)
        .flat_map(|marker| marker.near.water.iter().copied())
        .min_by(|a, b| corner_sq(golem, *a).total_cmp(&corner_sq(golem, *b)))
}

/// Marked water a golem reaches from where it stands, with the side of it that the marker touches.
pub fn water_beside(markers: &[Marker], golem: [f64; 3], color: i8) -> Option<Marked> {
    of_color(markers, color)
        .filter(|marker| middle_sq(golem, marker.pos) <= MARKER_SQ)
        .flat_map(|marker| marked(marker, &marker.near.water))
        .find(|water| corner_sq(golem, water.pos) < WATER_REACH_SQ)
}

/// The sides of a container that have a marker of any colour.
pub fn marked_sides(markers: &[Marker], container: Pos) -> Vec<Direction> {
    markers
        .iter()
        .filter(|marker| marker.near.containers.contains(&container))
        .filter_map(|marker| touched(marker.pos, container))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: Pos = [0, 64, 0];
    /// The middle of the block at `O`, at its floor.
    const FEET: [f64; 3] = [0.5, 64.0, 0.5];

    fn marker(pos: Pos, color: u8) -> Marker {
        let near = Neighbours::default();
        Marker { pos, color, near }
    }

    fn with_containers(pos: Pos, color: u8, containers: &[Pos]) -> Marker {
        let mut marker = marker(pos, color);
        marker.near.containers = containers.to_vec();
        marker
    }

    #[test]
    fn colors_are_the_blocks_in_order() {
        assert_eq!(color_of("thaumrust_3:white_marker"), Some(0));
        assert_eq!(color_of("thaumrust_3:light_gray_marker"), Some(8));
        assert_eq!(color_of("thaumrust_3:black_marker"), Some(15));
        assert_eq!(color_of("buildrust:white_marker"), None);
        assert_eq!(color_of("minecraft:stone"), None);
        let shown = crate::golem_screens::COLOR_NAMES;
        for (name, shown) in NAMES.iter().zip(shown) {
            let id = shown.to_lowercase().replace(' ', "_") + "_marker";
            assert_eq!(*name, id);
        }
    }

    #[test]
    fn a_golem_takes_its_color_or_any() {
        assert!(fits(15, 15) && fits(15, ANY) && fits(0, ANY));
        assert!(!fits(0, 15) && !fits(15, 0));
    }

    #[test]
    fn the_touched_side_faces_the_marker() {
        for side in Direction::ALL {
            assert_eq!(touched(O, beside(O, side)), Some(side.opposite()));
        }
        assert_eq!(touched(O, [1, 65, 0]), None);
        assert_eq!(touched(O, O), None);
    }

    #[test]
    fn a_furnace_is_marked_only_from_above_and_below() {
        for side in Direction::ALL {
            let upright = matches!(side, Direction::Up | Direction::Down);
            assert_eq!(marks_side("minecraft:furnace", side), upright);
            assert!(marks_side("minecraft:chest", side));
        }
    }

    #[test]
    fn neighbours_go_on_their_lists() {
        let near = Neighbours::look(O, |_, side| Role {
            container: side != Direction::Up,
            water: side == Direction::Up,
            jar: side == Direction::East,
        });
        assert_eq!(near.containers.len(), 5);
        assert_eq!(near.containers[0], [0, 63, 0]);
        assert_eq!(near.water, [[0, 65, 0]]);
        assert_eq!(near.jars, [[1, 64, 0]]);
    }

    #[test]
    fn neighbours_are_renewed_at_first_on_a_change_and_every_100_ticks() {
        let list = Markers::new();
        assert!(list.tick("overworld", O));
        for _ in 2..100 {
            assert!(!list.tick("overworld", O));
        }
        assert!(list.tick("overworld", O));
        assert!(!list.tick("overworld", O));
        list.changed([9, 9, 9]);
        assert!(!list.tick("overworld", O));
        list.changed(O);
        assert!(list.tick("overworld", O));
        assert!(!list.tick("overworld", O));
    }

    #[test]
    fn the_list_is_by_dimension_and_forgets_what_is_gone() {
        let list = Markers::new();
        let far = [41, 64, 0];
        let next = [2, 64, 0];
        for pos in [far, next, O] {
            list.tick("overworld", pos);
        }
        list.tick("nether", O);
        let near = Neighbours {
            jars: vec![[0, 65, 0]],
            ..Neighbours::default()
        };
        list.set(&"overworld", O, near.clone());

        let found = list.around(&"overworld", FEET, |_| Some(3));
        let places: Vec<Pos> = found.iter().map(|m| m.pos).collect();
        assert_eq!(places, [O, next]);
        assert_eq!((found[0].color, &found[0].near), (3, &near));
        assert_eq!(list.around(&"nether", FEET, |_| Some(3)), [marker(O, 3)]);
        assert!(list.around(&"end", FEET, |_| Some(3)).is_empty());

        // The marker at O was broken; put back, it is new.
        let left = list.around(&"overworld", FEET, |pos| (pos != O).then_some(3));
        assert_eq!(left, [marker(next, 3)]);
        assert_eq!(list.around(&"overworld", FEET, |_| Some(3)).len(), 1);
        assert!(list.tick("overworld", O));
        assert!(!list.tick("nether", O));

        list.clear();
        assert!(list.around(&"overworld", FEET, |_| Some(3)).is_empty());
    }

    #[test]
    fn ranges_come_from_core_and_spectacles() {
        assert_eq!([false, true].map(container_range), [24.0, 32.0]);
        assert_eq!([false, true].map(|p| walk_range(p, false)), [20.0, 32.0]);
        assert_eq!([false, true].map(|p| walk_range(p, true)), [24.0, 38.0]);
        assert!(walk_range(true, true) <= LOOK);
    }

    #[test]
    fn containers_are_found_by_color_and_range() {
        let markers = [
            with_containers([10, 64, 0], 1, &[[10, 63, 0]]),
            with_containers([12, 64, 0], 2, &[[13, 64, 0]]),
            with_containers([30, 64, 0], 1, &[[30, 65, 0]]),
        ];
        let at = |color, range| -> Vec<(Pos, Direction)> {
            let found = containers(&markers, FEET, color, range);
            found.into_iter().map(|m| (m.pos, m.side)).collect()
        };
        assert_eq!(at(1, 24.0), [([10, 63, 0], Direction::Up)]);
        assert_eq!(at(2, 24.0), [([13, 64, 0], Direction::West)]);
        assert_eq!(at(3, 24.0), []);
        assert_eq!(at(ANY, 24.0).len(), 2);
        assert_eq!(at(ANY, 32.0).len(), 3);
    }

    #[test]
    fn a_container_with_two_markers_comes_with_both_sides() {
        let furnace = [3, 64, 0];
        let markers = [
            with_containers([3, 65, 0], 1, &[furnace]),
            with_containers([3, 63, 0], 1, &[furnace]),
        ];
        let found = containers(&markers, FEET, 1, 24.0);
        let sides: Vec<Direction> = found.iter().map(|m| m.side).collect();
        assert_eq!(sides, [Direction::Up, Direction::Down]);
        assert_eq!(marked_sides(&markers, furnace), sides);
        assert!(marked_sides(&markers, O).is_empty());
    }

    #[test]
    fn a_golem_reaches_the_nearest_container_last() {
        // Distances squared to the middle: 4.25, 1.25 and, out of reach, 9.25.
        let markers = [
            with_containers([2, 65, 0], 1, &[[2, 64, 0]]),
            with_containers([1, 65, 0], 1, &[[1, 64, 0]]),
            with_containers([-2, 64, 0], 1, &[[-3, 64, 0]]),
            with_containers([0, 65, 1], 1, &[[0, 64, 1]]),
        ];
        let at = |each| -> Vec<Pos> {
            let found = containers_beside(&markers, FEET, 1, each);
            found.into_iter().map(|m| m.pos).collect()
        };
        assert_eq!(at(false), [[2, 64, 0], [1, 64, 0]]);
        assert_eq!(at(true), [[2, 64, 0], [1, 64, 0], [0, 64, 1]]);
        assert!(containers_beside(&markers, FEET, 2, false).is_empty());
    }

    #[test]
    fn a_slot_without_a_color_waits_while_others_have_one() {
        let plain = [ANY; 6];
        let mixed = [ANY, 4, ANY, ANY, ANY, ANY];
        assert_eq!(stone_slot_color(&plain, 0, false), Some(ANY));
        assert_eq!(stone_slot_color(&mixed, 0, false), None);
        assert_eq!(stone_slot_color(&mixed, 0, true), Some(ANY));
        assert_eq!(stone_slot_color(&mixed, 1, false), Some(4));
        assert_eq!(stone_slot_color(&mixed, 6, true), None);
    }

    #[test]
    fn jars_are_found_far_and_beside() {
        let mut far = marker([20, 64, 0], 5);
        far.near.jars = vec![[20, 65, 0]];
        let mut close = marker([2, 64, 0], 5);
        close.near.jars = vec![[1, 64, 0], [3, 64, 0]];
        let markers = [close, far];
        assert_eq!(jars(&markers, FEET, 5, 20.0).len(), 2);
        assert_eq!(jars(&markers, FEET, ANY, 24.0).len(), 3);
        assert!(jars(&markers, FEET, 6, 24.0).is_empty());
        let beside = jars_beside(&markers, FEET, 5);
        assert_eq!(beside.len(), 1);
        assert_eq!(
            (beside[0].pos, beside[0].side),
            ([1, 64, 0], Direction::East)
        );
    }

    #[test]
    fn water_is_measured_to_its_corner() {
        let mut one = marker([4, 64, 0], 0);
        one.near.water = vec![[4, 63, 0], [3, 64, 0]];
        let mut two = marker([-4, 64, 0], 0);
        two.near.water = vec![[-3, 64, 0]];
        let markers = [two, one];
        // 6.5 to the corner of the eastern one, 12.5 to the western one.
        assert_eq!(nearest_water(&markers, FEET, 0, 20.0), Some([3, 64, 0]));
        assert_eq!(nearest_water(&markers, FEET, 1, 20.0), None);
        assert_eq!(nearest_water(&markers, FEET, 0, 3.0), None);
        assert_eq!(water_beside(&markers, FEET, 0), None);

        // Nearer to the eastern marker, but not to the water under it.
        let there = [1.8, 64.0, 0.5];
        let found = water_beside(&markers, there, ANY).unwrap();
        assert_eq!((found.pos, found.side), ([3, 64, 0], Direction::East));
    }
}
