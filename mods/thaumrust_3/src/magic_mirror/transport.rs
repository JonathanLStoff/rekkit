//! What goes through a linked pair of mirrors, and through a hand mirror (`TileMirror#transport`,
//! `ItemHandMirror#transport`): the price in vis, and how a stack leaves the other side.
//!
//! `pay(world, amount, doit)` draws vis at the sender, all or nothing; without `doit` it only tests.

use rekkit_core::side::Direction;

use super::{Found, Mirrors, Place, valid_link};

/// Items that pass a placed mirror for one vis.
pub const ITEMS_PER_VIS: i32 = 16;
/// The pickup delay, in ticks, of what comes out. It cannot go back in before that either.
pub const EXIT_DELAY: u32 = 20;
/// Sound, volume, pitch, at both ends.
pub const SOUND: (&str, f32, f32) = ("minecraft:entity.enderman.teleport", 0.1, 1.0);
/// When a hand mirror loses its link.
pub const BROKEN_SOUND: (&str, f32, f32) = ("thaumrust_3:zap", 1.0, 0.8);
pub const BROKEN: &str = "Destination mirror is missing or misplaced. Link broken.";
/// Motes at each end: twice the original's base of 3, as on its full particles. The server sends them without
/// knowing a client's setting; the client shows none on minimal and about two of three on decreased.
pub const MOTES: usize = 6;

const EXIT_SPEED: f64 = 0.15;
const MOTE_SPEED: f64 = 0.05;
/// The original's position of an item is the middle of its box, today's is the bottom.
const ITEM_MIDDLE: f64 = 0.125;

/// The vis that must be there before a placed mirror passes `count` items.
pub fn needed(count: i32) -> i32 {
    (count / ITEMS_PER_VIS).max(1)
}

/// The vis that a hand mirror takes for `count` items.
pub fn hand_price(count: i32) -> i32 {
    (count / 8).max(1)
}

/// Passes `count` items through the mirror at `here`: checks its link, takes the vis and keeps the count towards
/// the next one. Returns where they come out, or `None` if they stay.
pub fn send<W: Mirrors>(
    world: &mut W,
    here: &Place,
    count: i32,
    mut pay: impl FnMut(&mut W, i32, bool) -> bool,
) -> Option<Place> {
    let link = valid_link(world, here)?;
    if !pay(world, needed(count), false) {
        return None;
    }
    let Found::Mirror(mut mirror) = world.get(here) else {
        return None;
    };
    mirror.item_count += count;
    while mirror.item_count >= ITEMS_PER_VIS {
        mirror.item_count -= ITEMS_PER_VIS;
        // With the earlier items' count this can be one more than was tested: then it is a gift.
        pay(world, 1, true);
    }
    world.set(here, &mirror);
    Some(link)
}

/// What became of the items put in a hand mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// They are at the other mirror.
    Gone,
    /// They stay: no link, no vis, or a dimension that cannot be had now.
    Kept,
    /// They stay, and the hand mirror must forget its link: there is no mirror any more.
    Broken,
}

/// Whether `count` items pass from a hand mirror to `link`; takes the vis if so. The mirror there needs no link.
pub fn send_by_hand<W: Mirrors>(
    world: &mut W,
    link: &Place,
    count: i32,
    mut pay: impl FnMut(&mut W, i32, bool) -> bool,
) -> Sent {
    match world.get(link) {
        Found::Unreachable => Sent::Kept,
        Found::Nothing => Sent::Broken,
        Found::Mirror(_) if pay(world, hand_price(count), true) => Sent::Gone,
        Found::Mirror(_) => Sent::Kept,
    }
}

/// Where a thing appears and how it moves, in blocks a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub at: [f64; 3],
    pub motion: [f64; 3],
}

/// How an item leaves the mirror at `pos` that looks to `facing`: from close to its pane, straight away from it.
pub fn exit(pos: [i32; 3], facing: Direction) -> Start {
    let away = facing.offset().map(f64::from);
    let mut at: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i]) + 0.5 - away[i] * 0.3);
    at[1] -= ITEM_MIDDLE;
    Start {
        at,
        motion: away.map(|step| step * EXIT_SPEED),
    }
}

/// One dark mote at a mirror, by three draws of 0 to 1.
pub fn mote(pos: [i32; 3], facing: Direction, draws: [f32; 3]) -> Start {
    let away = facing.offset().map(f64::from);
    Start {
        at: std::array::from_fn(|i| {
            f64::from(pos[i]) + 0.33 + f64::from(draws[i]) * 0.33 - away[i] / 2.0
        }),
        motion: away.map(|step| step * MOTE_SPEED),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Mirror, restore};
    use super::*;

    /// A few mirrors, and the vis around the sender.
    #[derive(Default)]
    struct World {
        mirrors: Vec<(Place, Mirror)>,
        closed: bool,
        vis: i32,
    }

    impl Mirrors for World {
        fn get(&mut self, at: &Place) -> Found {
            if self.closed && at.dimension != "minecraft:overworld" {
                return Found::Unreachable;
            }
            let found = self.mirrors.iter().find(|(place, _)| place == at);
            found.map_or(Found::Nothing, |(_, mirror)| Found::Mirror(mirror.clone()))
        }

        fn is_loaded(&self, _: &Place) -> bool {
            true
        }

        fn set(&mut self, at: &Place, mirror: &Mirror) {
            let slot = self.mirrors.iter_mut().find(|(place, _)| place == at);
            slot.expect("only a mirror that was found is saved").1 = mirror.clone();
        }
    }

    fn pay(world: &mut World, amount: i32, doit: bool) -> bool {
        let enough = world.vis >= amount;
        if enough && doit {
            world.vis -= amount;
        }
        enough
    }

    /// A linked pair, one in the nether, with this much vis.
    fn pair(vis: i32) -> (World, Place, Place) {
        let a = Place::new("minecraft:overworld", [1, 64, -3]);
        let b = Place::new("minecraft:the_nether", [1, 64, -3]);
        let mut world = World {
            mirrors: vec![
                (a.clone(), Mirror::default()),
                (b.clone(), Mirror::default()),
            ],
            closed: false,
            vis,
        };
        assert!(restore(&mut world, &b, &a));
        (world, a, b)
    }

    fn mirror(world: &mut World, at: &Place) -> Mirror {
        match world.get(at) {
            Found::Mirror(mirror) => mirror,
            found => panic!("{found:?}"),
        }
    }

    #[test]
    fn one_vis_pays_for_sixteen_items_over_many_stacks() {
        let (mut world, a, b) = pair(10);
        for (count, vis, left) in [(15, 10, 15), (1, 9, 0), (64, 5, 0), (20, 4, 4), (12, 3, 0)] {
            assert_eq!(send(&mut world, &a, count, pay), Some(b.clone()));
            assert_eq!((world.vis, mirror(&mut world, &a).item_count), (vis, left));
        }
        // Each mirror counts what goes in on its own side.
        assert_eq!(mirror(&mut world, &b).item_count, 0);
    }

    #[test]
    fn the_vis_needed_is_a_sixteenth_but_at_least_one() {
        for (count, vis) in [(1, 1), (16, 1), (31, 1), (32, 2), (64, 4)] {
            assert_eq!(needed(count), vis);
            let (mut world, a, b) = pair(vis - 1);
            assert_eq!(send(&mut world, &a, count, pay), None);
            assert_eq!((world.vis, mirror(&mut world, &a).item_count), (vis - 1, 0));
            world.vis = vis;
            assert_eq!(send(&mut world, &a, count, pay), Some(b));
        }
    }

    #[test]
    fn the_counted_items_can_cost_more_than_there_is() {
        let (mut world, a, b) = pair(1);
        assert_eq!(send(&mut world, &a, 15, pay), Some(b.clone()));
        assert_eq!(send(&mut world, &a, 17, pay), Some(b));
        assert_eq!((world.vis, mirror(&mut world, &a).item_count), (0, 0));
    }

    #[test]
    fn nothing_passes_a_broken_link_or_a_closed_dimension() {
        let (mut world, a, b) = pair(10);
        world.closed = true;
        assert_eq!(send(&mut world, &a, 64, pay), None);
        assert_eq!(mirror(&mut world, &a).link, Some(b.clone()));
        world.closed = false;
        world.mirrors.retain(|(place, _)| *place != b);
        assert_eq!(send(&mut world, &a, 64, pay), None);
        assert_eq!(mirror(&mut world, &a), Mirror::default());
        assert_eq!(world.vis, 10);
    }

    #[test]
    fn a_hand_mirror_pays_an_eighth_but_at_least_one() {
        for (count, vis) in [(1, 1), (15, 1), (16, 2), (64, 8)] {
            assert_eq!(hand_price(count), vis);
            let (mut world, _, b) = pair(vis - 1);
            assert_eq!(send_by_hand(&mut world, &b, count, pay), Sent::Kept);
            assert_eq!(world.vis, vis - 1);
            world.vis = vis;
            assert_eq!(send_by_hand(&mut world, &b, count, pay), Sent::Gone);
            assert_eq!(world.vis, 0);
        }
    }

    #[test]
    fn a_hand_mirror_breaks_only_when_its_mirror_is_known_to_be_gone() {
        let (mut world, _, b) = pair(10);
        world.closed = true;
        assert_eq!(send_by_hand(&mut world, &b, 1, pay), Sent::Kept);
        world.closed = false;
        // The other mirror needs no link of its own.
        world.set(&b, &Mirror::default());
        assert_eq!(send_by_hand(&mut world, &b, 1, pay), Sent::Gone);
        world.mirrors.clear();
        assert_eq!(send_by_hand(&mut world, &b, 1, pay), Sent::Broken);
        assert_eq!(world.vis, 9);
    }

    fn near(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
    }

    #[test]
    fn items_leave_straight_from_the_pane() {
        let up = exit([10, 64, -5], Direction::Up);
        assert!(near(up.at, [10.5, 64.075, -4.5]), "{up:?}");
        assert!(near(up.motion, [0.0, 0.15, 0.0]));
        let west = exit([10, 64, -5], Direction::West);
        assert!(near(west.at, [10.8, 64.375, -4.5]), "{west:?}");
        assert!(near(west.motion, [-0.15, 0.0, 0.0]));
    }

    #[test]
    fn motes_start_at_the_pane() {
        let low = mote([0, 0, 0], Direction::South, [0.0; 3]);
        assert!(near(low.at, [0.33, 0.33, -0.17]), "{low:?}");
        let high = mote([0, 0, 0], Direction::South, [1.0; 3]);
        assert!(near(high.at, [0.66, 0.66, 0.16]), "{high:?}");
        assert!(near(high.motion, [0.0, 0.0, 0.05]));
    }
}
