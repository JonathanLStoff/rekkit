//! The Pickaxe of the Core: where it looks behind a face, which aspect it shows, and how long what it hits burns
//! (`ItemElementalPickaxe`). Its clusters are in `arcane_bore_dig`, which digs with the same pickaxe.

use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;

pub use crate::arcane_bore_dig::CORE_PICKAXE as PICKAXE;

/// The wear of a right click on a block.
pub const LOOK_WEAR: i32 = 5;
pub const LOOK_VOLUME: f32 = 0.1;

/// How many blocks deep it looks, the one clicked included.
const DEPTH: i32 = 8;

/// The sparkles on the block clicked, on the clicking client only.
pub const SPARKLE_KIND: i32 = 4;
pub const SPARKLES: i32 = 4;

/// How long what it hits burns, in ticks.
pub const BURNING: i32 = 40;

/// The sound of a cluster.
pub const PING: &str = "minecraft:entity.experience_orb.pickup";
pub const PING_VOLUME: f32 = 0.2;

/// `roll` is in 0..1.
pub fn look_pitch(roll: f32) -> f32 {
    0.2 + roll * 0.2
}

/// `roll` is in 0..1.
pub fn ping_pitch(roll: f32) -> f32 {
    0.7 + roll * 0.2
}

/// The 3x3 column behind the side `face` of the block at `pos`, nearest layer first. `face` is a step out of it.
pub fn column(pos: [i32; 3], face: [i32; 3]) -> Vec<[i32; 3]> {
    let axis = face.iter().position(|step| *step != 0).unwrap_or(1);
    // The other two axes, in the order the original goes through them.
    let [first, second] = [[1, 2], [0, 2], [0, 1]][axis];
    let mut places = Vec::new();
    for depth in 0..DEPTH {
        for a in -1..=1 {
            for b in -1..=1 {
                let mut place = pos;
                place[axis] -= face[axis] * depth;
                place[first] += a;
                place[second] += b;
                places.push(place);
            }
        }
    }
    places
}

/// What a metal ore gives: the one cluster found in it, else its own drops. The original's ores dropped
/// themselves, one block whatever the Fortune, so one ore never gave more than one cluster.
pub fn mined<T>(drops: Vec<T>, cluster: Option<T>) -> Vec<T> {
    cluster.map_or(drops, |cluster| vec![cluster])
}

/// The highest amount of one aspect seen so far. Of two equal ones the first stays.
#[derive(Debug, Default)]
pub struct Strongest(Option<(Aspect, i32)>);

impl Strongest {
    pub fn see(&mut self, aspects: &AspectList) {
        for (aspect, amount) in aspects.iter() {
            if amount > self.0.map_or(0, |(_, highest)| highest) {
                self.0 = Some((aspect, amount));
            }
        }
    }

    pub fn found(self) -> Option<(Aspect, i32)> {
        self.0
    }
}

/// The ticks something burns after a hit: a longer fire is not cut short.
pub fn burning(now: i32) -> i32 {
    now.max(BURNING)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(aspects: &[(Aspect, i32)]) -> AspectList {
        let mut list = AspectList::new();
        for &(aspect, amount) in aspects {
            list.add(aspect, amount);
        }
        list
    }

    #[test]
    fn it_looks_three_by_three_and_eight_deep_away_from_the_face() {
        let pos = [10, 20, 30];
        for axis in 0..3 {
            for sign in [1, -1] {
                let mut face = [0; 3];
                face[axis] = sign;
                let places = column(pos, face);
                assert_eq!(places.len(), 72);
                for (index, place) in places.iter().enumerate() {
                    let depth = (index / 9) as i32;
                    assert_eq!(place[axis], pos[axis] - sign * depth);
                    for other in (0..3).filter(|other| *other != axis) {
                        assert!((place[other] - pos[other]).abs() <= 1);
                    }
                }
                let mut once = places.clone();
                once.sort_unstable();
                once.dedup();
                assert_eq!(once.len(), 72);
            }
        }
    }

    #[test]
    fn the_places_of_a_layer_go_in_the_originals_order() {
        assert_eq!(column([0; 3], [1, 0, 0])[1], [0, -1, 0]);
        assert_eq!(column([0; 3], [0, 1, 0])[1], [-1, 0, 0]);
        assert_eq!(column([0; 3], [0, 0, 1])[1], [-1, 0, 0]);
    }

    #[test]
    fn the_highest_single_amount_wins_and_the_first_of_two_equal() {
        let mut strongest = Strongest::default();
        strongest.see(&AspectList::new());
        strongest.see(&list(&[(Aspect::Rock, 2)]));
        strongest.see(&list(&[(Aspect::Fire, 2)]));
        assert_eq!(strongest.0, Some((Aspect::Rock, 2)));
        // Amounts are not added up over the blocks.
        strongest.see(&list(&[(Aspect::Rock, 1), (Aspect::Metal, 3)]));
        strongest.see(&list(&[(Aspect::Rock, 2)]));
        assert_eq!(strongest.found(), Some((Aspect::Metal, 3)));
    }

    #[test]
    fn nothing_is_found_among_nothing() {
        let mut strongest = Strongest::default();
        strongest.see(&list(&[(Aspect::Rock, 0), (Aspect::Fire, -4)]));
        assert_eq!(strongest.found(), None);
    }

    #[test]
    fn an_ore_gives_one_cluster_or_all_its_drops() {
        let drops = vec![("raw_copper", 5), ("raw_copper", 3)];
        assert_eq!(mined(drops.clone(), None), drops);
        assert_eq!(mined(drops, Some(("cluster", 1))), [("cluster", 1)]);
    }

    #[test]
    fn it_burns_two_seconds_or_as_long_as_before() {
        assert_eq!(burning(-20), 40);
        assert_eq!(burning(39), 40);
        assert_eq!(burning(160), 160);
    }

    #[test]
    fn the_pitches_stay_in_the_originals_range() {
        assert_eq!((look_pitch(0.0), look_pitch(1.0)), (0.2, 0.4));
        assert_eq!(ping_pitch(0.0), 0.7);
        assert!((ping_pitch(1.0) - 0.9).abs() < 1e-6);
    }
}
