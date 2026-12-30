//! Flux goo (`BlockFluxGoo`): how it slows what is in it, and where it falls to.
//!
//! It never spreads: the original tries to move a layer sideways, but its own check refuses every cell.
//! What a falling layer does is in the glue of the falling flux goo.

pub const BLOCK: &str = "thaumrust_3:flux_goo";
/// The block state's property, 1 to 8: the original's metadata and one.
pub const LAYERS: &str = "layers";
pub const FULL: u8 = 8;
/// The ticks from a change of the goo, or of a block beside it, to its next look down.
pub const TICK_RATE: i32 = 5;
/// How far around the goo the chunks must be loaded for a layer to fall as an entity.
const REACH: i32 = 32;

/// Gravity and drag of a living entity, a tick.
const GRAVITY: f64 = 0.08;
const DRAG: f64 = 0.98;

/// The layers a block state's property names.
pub fn layers(property: Option<&str>) -> u8 {
    let named = property.and_then(|value| value.parse().ok());
    named.unwrap_or(1).clamp(1, FULL)
}

/// What one cell of goo leaves of the speed, and of the fall distance, of what is in it, each tick.
pub fn slowing(layers: u8) -> f64 {
    1.0 - 0.1 * f64::from(layers.saturating_sub(1))
}

/// The velocity of an entity after goo that leaves `factor` of it.
///
/// The original slowed an entity while it moved, before the tick's gravity. The game now asks after gravity, so
/// for a living entity that falls the gravity is taken out first and put back after; otherwise it would sink
/// through full goo at a third of the original's speed.
pub fn slowed(velocity: [f64; 3], factor: f64, living: bool) -> [f64; 3] {
    let [x, y, z] = velocity;
    let pull = GRAVITY * DRAG;
    let falls = living && y <= 1.0e-6 - pull;
    let y = if falls {
        (y + pull) * factor - pull
    } else {
        y * factor
    };
    [x * factor, y, z * factor]
}

/// One entity's way through goo in one tick. The game tells of each cell on its own, always with the velocity
/// from before the first, while the original slowed once for every cell.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Contact {
    entity: i32,
    position: [f64; 3],
    velocity: [f64; 3],
    cells: Vec<[i32; 3]>,
    factor: f64,
}

impl Contact {
    /// Adds a cell and returns what is left of the speed after all cells of this tick. Another entity, another
    /// motion or a cell that was counted already is a new tick.
    pub fn enter(
        &mut self,
        entity: i32,
        [position, velocity]: [[f64; 3]; 2],
        cell: [i32; 3],
        layers: u8,
    ) -> f64 {
        let same = self.entity == entity
            && self.position == position
            && self.velocity == velocity
            && !self.cells.is_empty()
            && !self.cells.contains(&cell);
        if !same {
            self.entity = entity;
            self.position = position;
            self.velocity = velocity;
            self.cells.clear();
            self.factor = 1.0;
        }
        self.cells.push(cell);
        self.factor *= slowing(layers);
        self.factor
    }
}

/// How much of an entity's fall the goo has taken. The game's own fall distance can only be cleared, so this is
/// kept beside it and taken off at the landing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Relief {
    taken: f64,
    tick: i64,
    cells: Vec<[i32; 3]>,
}

impl Relief {
    /// The entity is in goo at `cell` after falling `distance`. A cell counts once a tick.
    pub fn enter(&mut self, distance: f64, cell: [i32; 3], layers: u8, tick: i64) {
        if self.tick != tick {
            self.tick = tick;
            self.cells.clear();
        }
        if self.cells.contains(&cell) {
            return;
        }
        self.cells.push(cell);
        // A shorter fall than what was taken is another fall.
        if distance < self.taken {
            self.taken = 0.0;
        }
        self.taken = distance - (distance - self.taken) * slowing(layers);
    }

    /// What counts of a fall of `distance`.
    pub fn left(&self, distance: f64) -> f64 {
        (distance - self.taken).max(0.0)
    }
}

/// Where goo at height `y` ends when it moves whole, or `None` when it falls out of the world, whose lowest
/// height is `bottom`. `open` says whether goo falls into the cell at a height.
pub fn whole_fall(y: i32, bottom: i32, open: impl Fn(i32) -> bool) -> Option<i32> {
    let mut y = y;
    while y > bottom && open(y - 1) {
        y -= 1;
    }
    (y > bottom).then_some(y)
}

/// A position in each chunk that must be loaded for a layer to fall as an entity.
pub fn chunks_around([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    let chunks = |at: i32| ((at - REACH) >> 4)..=((at + REACH) >> 4);
    chunks(x).flat_map(move |cx| chunks(z).map(move |cz| [cx << 4, y, cz << 4]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1.0e-9
    }

    #[test]
    fn each_layer_after_the_first_takes_a_tenth() {
        let left: Vec<f64> = (1..=FULL).map(slowing).collect();
        let wanted = [1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3];
        assert!(left.iter().zip(wanted).all(|(a, b)| close(*a, b)));
    }

    #[test]
    fn a_state_without_a_good_property_is_one_layer() {
        assert_eq!(layers(Some("8")), 8);
        assert_eq!(layers(Some("12")), FULL);
        assert_eq!(layers(Some("x")), 1);
        assert_eq!(layers(None), 1);
    }

    #[test]
    fn a_thing_is_slowed_the_same_on_every_axis() {
        let after = slowed([1.0, -0.5, 2.0], 0.5, false);
        assert_eq!(after, [0.5, -0.25, 1.0]);
        // A jump too.
        assert!(close(slowed([0.0, 0.3, 0.0], 0.5, true)[1], 0.15));
    }

    #[test]
    fn a_creature_sinks_through_full_goo_as_fast_as_in_the_original() {
        // The original: slow, then gravity and drag, until the speed stays the same.
        let mut original = -1.0;
        let mut ours = -1.0;
        for _ in 0..100 {
            original = (original * 0.3 - GRAVITY) * DRAG;
            ours = slowed([0.0, (ours - GRAVITY) * DRAG, 0.0], 0.3, true)[1];
        }
        assert!(close(ours, original));
        assert!((original + 0.111).abs() < 0.001);
    }

    #[test]
    fn a_creature_on_the_ground_or_in_the_air_is_not_moved_by_goo() {
        let standing = -GRAVITY * DRAG;
        assert!(close(slowed([0.0, standing, 0.0], 0.3, true)[1], standing));
        assert_eq!(slowed([0.0; 3], 0.3, true), [0.0; 3]);
    }

    #[test]
    fn two_cells_slow_twice_and_the_next_tick_starts_anew() {
        let motion = [[0.5, 0.0, 0.5], [0.1, 0.0, 0.0]];
        let mut contact = Contact::default();
        assert!(close(contact.enter(1, motion, [0, 0, 0], 4), 0.7));
        assert!(close(contact.enter(1, motion, [1, 0, 0], 4), 0.49));
        // Standing still: the same motion again.
        assert!(close(contact.enter(1, motion, [0, 0, 0], 4), 0.7));
        // Another entity, and another motion of it.
        assert!(close(contact.enter(2, motion, [1, 0, 0], 8), 0.3));
        let moved = [[0.6, 0.0, 0.5], motion[1]];
        assert!(close(contact.enter(2, moved, [2, 0, 0], 8), 0.3));
    }

    #[test]
    fn goo_takes_its_part_of_a_fall_each_tick() {
        let mut relief = Relief::default();
        relief.enter(10.0, [0, 1, 0], 8, 1);
        assert!(close(relief.left(10.0), 3.0));
        // The same cell in the same tick counts once.
        relief.enter(10.0, [0, 1, 0], 8, 1);
        assert!(close(relief.left(10.0), 3.0));
        // Half a block further, a tick later.
        relief.enter(10.5, [0, 1, 0], 8, 2);
        assert!(close(relief.left(10.5), 3.5 * 0.3));
        // What it falls after the goo counts whole.
        assert!(close(relief.left(12.5), 3.5 * 0.3 + 2.0));
    }

    #[test]
    fn one_layer_takes_nothing_of_a_fall_and_a_new_fall_starts_anew() {
        let mut relief = Relief::default();
        relief.enter(10.0, [0, 1, 0], 1, 1);
        assert!(close(relief.left(10.0), 10.0));
        relief.enter(10.0, [0, 1, 0], 8, 2);
        relief.enter(2.0, [0, 1, 0], 6, 3);
        assert!(close(relief.left(2.0), 1.0));
        assert_eq!(relief.left(0.5), 0.0);
    }

    #[test]
    fn whole_goo_falls_to_the_ground_or_out_of_the_world() {
        assert_eq!(whole_fall(80, -64, |y| y > 60), Some(61));
        assert_eq!(whole_fall(80, -64, |_| false), Some(80));
        assert_eq!(whole_fall(80, -64, |_| true), None);
    }

    #[test]
    fn the_chunks_two_away_on_every_side_must_be_loaded() {
        let around: Vec<_> = chunks_around([8, 70, -8]).collect();
        assert_eq!(around.len(), 25);
        assert!(around.contains(&[-32, 70, -48]));
        assert!(around.contains(&[32, 70, 16]));
    }
}
