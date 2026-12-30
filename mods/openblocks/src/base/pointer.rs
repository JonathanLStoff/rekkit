//! The pointer (`MetaPointer.onItemRightClick`): a sneaking right click picks the block to aim, the
//! next one on any other block tells it where to aim.
//!
//! A group whose block takes a pointer (the cannon) implements [`Pointable`] in its hooks and names
//! the block with `base::pointer::takes_pointer` there; it changes nothing here.

use std::sync::Arc;

/// How far the pointer reaches from the eye, in blocks.
pub const REACH: f64 = 10.0;

/// The eye above the feet. The original adds this to the feet whatever the pose, so a sneaking
/// player points from higher than where the game's own sneaking eye is now.
pub const EYE: f32 = 1.62;

/// The original's `IPointable`: a block that takes a pointer. `G` is the game as the caller has it,
/// so this crate stays free of the engine.
pub trait Pointable<G> {
    /// The player picked the block at `at`.
    fn on_pointing_start(&self, game: &mut G, at: [i32; 3]);

    /// The player, having picked the block at `at`, pointed at the block at `hit`.
    fn on_pointing_end(&self, game: &mut G, at: [i32; 3], hit: [i32; 3]);
}

/// The blocks that take a pointer, by id. `P` is what the caller keeps for each (a `dyn Pointable`).
pub struct Pointables<P: ?Sized> {
    blocks: Vec<(String, Arc<P>)>,
}

impl<P: ?Sized> Pointables<P> {
    pub const fn new() -> Self {
        Self { blocks: Vec::new() }
    }

    /// Says that `block` takes a pointer. The last word counts, so registering twice is harmless.
    pub fn add(&mut self, block: &str, takes: Arc<P>) {
        self.blocks.retain(|(id, _)| id != block);
        self.blocks.push((block.to_owned(), takes));
    }

    pub fn get(&self, block: &str) -> Option<Arc<P>> {
        let found = self.blocks.iter().find(|(id, _)| id == block);
        found.map(|(_, takes)| Arc::clone(takes))
    }
}

impl<P: ?Sized> Default for Pointables<P> {
    fn default() -> Self {
        Self::new()
    }
}

/// The stack's `lastPoint`: the block picked last, and the dimension it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    pub at: [i32; 3],
    pub dimension: String,
}

/// What one right click with the pointer does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pointing {
    Nothing,
    /// Store this point on the stack, then `on_pointing_start` of its block.
    Start(Point),
    /// `on_pointing_end` of the block at `at`. The stored point stays: the original never clears it,
    /// so one pick aims the block again and again.
    End {
        at: [i32; 3],
        hit: [i32; 3],
    },
}

/// The ray of a click, from and to, for a player with their feet at `feet` looking along `look`.
pub fn ray(feet: [f64; 3], look: [f64; 3]) -> [[f64; 3]; 2] {
    let from = [feet[0], feet[1] + f64::from(EYE), feet[2]];
    let to = std::array::from_fn(|i| from[i] + look[i] * REACH);
    [from, to]
}

/// What a click does whose ray hit the block at `hit` in `dimension`, with `last` stored on the stack.
/// `loaded` is asked before `takes`, so that a far point never loads its chunk.
pub fn point(
    sneaking: bool,
    hit: Option<[i32; 3]>,
    dimension: &str,
    last: Option<&Point>,
    loaded: impl Fn([i32; 3]) -> bool,
    takes: impl Fn([i32; 3]) -> bool,
) -> Pointing {
    let Some(hit) = hit.filter(|_| sneaking) else {
        return Pointing::Nothing;
    };
    if takes(hit) {
        return Pointing::Start(Point {
            at: hit,
            dimension: dimension.to_owned(),
        });
    }
    match last {
        Some(last) if last.dimension == dimension && loaded(last.at) && takes(last.at) => {
            Pointing::End { at: last.at, hit }
        }
        _ => Pointing::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANNON: [i32; 3] = [0, 1, 8];
    const STONE: [i32; 3] = [0, 1, 4];
    const HERE: &str = "minecraft:overworld";

    fn picked() -> Point {
        Point {
            at: CANNON,
            dimension: HERE.into(),
        }
    }

    fn click(sneaking: bool, hit: Option<[i32; 3]>, last: Option<&Point>) -> Pointing {
        point(sneaking, hit, HERE, last, |_| true, |at| at == CANNON)
    }

    #[test]
    fn the_ray_starts_at_the_standing_eye_and_is_ten_long() {
        let [from, to] = ray([0.5, 64.0, 0.5], [0.0, 0.0, 1.0]);
        assert_eq!(from, [0.5, 64.0 + f64::from(1.62_f32), 0.5]);
        assert_eq!(to, [0.5, from[1], 10.5]);
    }

    #[test]
    fn only_a_sneaking_click_that_hits_a_block_points() {
        assert_eq!(click(false, Some(CANNON), None), Pointing::Nothing);
        assert_eq!(click(true, None, Some(&picked())), Pointing::Nothing);
        assert_eq!(click(true, Some(CANNON), None), Pointing::Start(picked()));
    }

    #[test]
    fn another_block_aims_the_picked_one_each_time() {
        assert_eq!(click(true, Some(STONE), None), Pointing::Nothing);
        let last = picked();
        for hit in [STONE, [3, 1, 2]] {
            let aimed = Pointing::End { at: CANNON, hit };
            assert_eq!(click(true, Some(hit), Some(&last)), aimed);
        }
    }

    #[test]
    fn a_block_that_takes_a_pointer_is_picked_even_with_one_stored() {
        let last = Point {
            at: [9, 9, 9],
            ..picked()
        };
        let pointing = click(true, Some(CANNON), Some(&last));
        assert_eq!(pointing, Pointing::Start(picked()));
    }

    #[test]
    fn a_point_elsewhere_or_gone_is_inert() {
        let last = picked();
        let nether = Point {
            dimension: "minecraft:the_nether".into(),
            ..picked()
        };
        assert_eq!(click(true, Some(STONE), Some(&nether)), Pointing::Nothing);
        let broken = point(true, Some(STONE), HERE, Some(&last), |_| true, |_| false);
        assert_eq!(broken, Pointing::Nothing);
    }

    #[test]
    fn a_point_in_an_unloaded_chunk_is_never_looked_at() {
        let takes = |at| {
            assert_ne!(at, CANNON, "this would load the chunk");
            false
        };
        let last = picked();
        let far = point(true, Some(STONE), HERE, Some(&last), |_| false, takes);
        assert_eq!(far, Pointing::Nothing);
    }

    /// A game that only writes down what it is told.
    #[derive(Default)]
    struct Log(Vec<String>);
    struct Cannon;

    impl Pointable<Log> for Cannon {
        fn on_pointing_start(&self, game: &mut Log, at: [i32; 3]) {
            game.0.push(format!("start {at:?}"));
        }

        fn on_pointing_end(&self, game: &mut Log, at: [i32; 3], hit: [i32; 3]) {
            game.0.push(format!("end {at:?} {hit:?}"));
        }
    }

    #[test]
    fn a_group_names_its_block_once_or_twice() {
        let mut blocks = Pointables::<dyn Pointable<Log>>::new();
        blocks.add("openblocks:cannon", Arc::new(Cannon));
        blocks.add("openblocks:cannon", Arc::new(Cannon));
        assert_eq!(blocks.blocks.len(), 1);
        assert!(blocks.get("minecraft:stone").is_none());

        let mut game = Log::default();
        let cannon = blocks.get("openblocks:cannon").expect("it was added");
        cannon.on_pointing_start(&mut game, CANNON);
        cannon.on_pointing_end(&mut game, CANNON, STONE);
        assert_eq!(game.0, ["start [0, 1, 8]", "end [0, 1, 8] [0, 1, 4]"]);
    }
}
