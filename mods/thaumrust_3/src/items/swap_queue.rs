//! The Wand of Equal Trade: the block it remembers, and the queue of swaps with their spread (`ItemWandTrade`,
//! `WorldTicker#swapTicks`).

use std::collections::{HashMap, VecDeque};

/// The wand's `custom_data` entry with the remembered block state, as `id[key=value,..]`.
pub const PICKED: &str = "picked";

pub const SOUND: &str = "thaumrust_3:wand";
pub const SOUND_VOLUME: f32 = 0.25;

/// The colour of a swap's sparkles.
pub const SPARKLES: i8 = 3;

/// The wear of one swap.
pub const WEAR: i32 = 1;

/// The speed at which the wand digs: a struck block breaks at once, and is swapped instead.
pub const DIG_SPEED: f32 = 2000.0;

const STEPS: u32 = 3;

/// Where the block pops up over the hotbar slot, from the bottom of the screen; lower without the hearts.
const HUD_RISE: f32 = 50.0;
const HUD_HEARTS: f32 = 20.0;

/// What a block takes on from its neighbours. The original had none of it in a block's data, so two blocks that
/// differ only here are the same.
const FROM_NEIGHBOURS: [&str; 9] = [
    "north", "south", "east", "west", "up", "down", "distance", "snowy", "shape",
];

/// How far a right click reaches. A left click reaches 0 steps.
pub fn steps(potency: u32) -> u32 {
    STEPS + potency
}

/// A block state as text: what the wand remembers. Never waterlogged: a swap makes no water.
pub fn describe(id: &str, mut properties: Vec<(String, String)>) -> String {
    properties.sort();
    let listed: Vec<String> = properties
        .into_iter()
        .map(|(key, value)| match key.as_str() {
            "waterlogged" => "waterlogged=false".into(),
            _ => format!("{key}={value}"),
        })
        .collect();
    if listed.is_empty() {
        id.into()
    } else {
        format!("{id}[{}]", listed.join(","))
    }
}

/// A described state without what its neighbours give it: equal for the same blocks.
pub fn kind(state: &str) -> String {
    let kept: Vec<String> = properties(state)
        .filter(|(key, _)| !FROM_NEIGHBOURS.contains(key))
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{}[{}]", id(state), kept.join(","))
}

pub fn id(state: &str) -> &str {
    state.split_once('[').map_or(state, |(id, _)| id)
}

fn properties(state: &str) -> impl Iterator<Item = (&str, &str)> {
    let listed = state.split_once('[').map_or("", |(_, rest)| rest);
    let listed = listed.strip_suffix(']').unwrap_or(listed);
    listed.split(',').filter_map(|pair| pair.split_once('='))
}

/// Whether one item pays for the whole block. A double slab, a pile of snow or a grown crop is worth more, and the
/// original finds no item for those either.
pub fn one_item_pays(state: &str) -> bool {
    properties(state).all(|(key, value)| match key {
        "type" => value != "double",
        "layers" | "candles" | "pickles" | "eggs" | "flower_amount" | "segment_amount" => {
            value == "1"
        }
        "age" | "charges" | "level" => value == "0",
        _ => true,
    })
}

/// The top left of the remembered block's 16 pixel icon, over the chosen hotbar slot.
pub fn hud_place([width, height]: [f32; 2], slot: u8, creative: bool) -> [f32; 2] {
    let hearts = if creative { 0.0 } else { HUD_HEARTS };
    let x = (width / 2.0).floor() - 88.0 + f32::from(slot) * 20.0;
    [x, height - HUD_RISE - hearts]
}

/// The sparkle behind the icon in the 8 cells wide particle sheet, as `[x, y, w, h]`.
pub fn hud_sparkle(tick: i64) -> [f32; 4] {
    let frame = tick.rem_euclid(32);
    let (column, row) = (frame % 8, 3 + frame / 16);
    [column as f32 * 32.0, row as f32 * 32.0, 32.0, 32.0]
}

/// One block to turn into another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Swap {
    pub pos: [i32; 3],
    /// The [`kind`] that must still be there.
    pub from: String,
    /// The remembered state.
    pub to: String,
    /// How many steps it spreads from here.
    pub steps: u32,
    pub player: u128,
    /// The hotbar slot the wand must still be in.
    pub slot: u32,
}

/// What the queue needs of the level it works in.
pub trait Ground {
    /// The [`kind`] of the block there; `None` where nothing is loaded.
    fn kind(&mut self, pos: [i32; 3]) -> Option<String>;
    /// Whether a side of it is not covered by a full block.
    fn exposed(&mut self, pos: [i32; 3]) -> bool;
    /// Swaps the block, wears the wand and moves the items. False, with nothing changed, if the wand has left its
    /// slot, no remembered block is left or the player may not.
    fn swap(&mut self, swap: &Swap) -> bool;
}

/// The waiting swaps of each dimension.
#[derive(Debug, Default)]
pub struct SwapQueues(HashMap<String, VecDeque<Swap>>);

impl SwapQueues {
    /// Queues a swap. False if the block is the remembered one already.
    pub fn add(&mut self, dimension: &str, swap: Swap) -> bool {
        if swap.from == kind(&swap.to) {
            return false;
        }
        self.0.entry(dimension.into()).or_default().push_back(swap);
        true
    }

    /// Takes a dimension's queue out, to work on it without holding the others; [`Self::put_back`] ends that.
    pub fn take(&mut self, dimension: &str) -> Option<VecDeque<Swap>> {
        self.0.remove(dimension)
    }

    /// Puts what is left before anything queued since.
    pub fn put_back(&mut self, dimension: &str, mut left: VecDeque<Swap>) {
        left.extend(self.take(dimension).unwrap_or_default());
        if !left.is_empty() {
            self.0.insert(dimension.into(), left);
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// A dimension's tick: drops the swaps that no longer hold until one is done, and queues those around it.
pub fn tick(queue: &mut VecDeque<Swap>, ground: &mut impl Ground) {
    while let Some(swap) = queue.pop_front() {
        if ground.kind(swap.pos).as_ref() != Some(&swap.from) || !ground.swap(&swap) {
            continue;
        }
        if swap.steps > 0 {
            for pos in around(swap.pos) {
                if ground.kind(pos).as_ref() == Some(&swap.from) && ground.exposed(pos) {
                    queue.push_back(Swap {
                        pos,
                        steps: swap.steps - 1,
                        ..swap.clone()
                    });
                }
            }
        }
        return;
    }
}

/// The 26 places that touch this one, corners included.
fn around([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (0..27)
        .filter(|n| *n != 13)
        .map(move |n| [x + n / 9 - 1, y + n / 3 % 3 - 1, z + n % 3 - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    const STONE: &str = "minecraft:stone[]";
    const PLANKS: &str = "minecraft:oak_planks";

    struct Fake {
        blocks: HashMap<[i32; 3], String>,
        paid: u32,
        slot: u32,
        wear: i32,
    }

    impl Fake {
        fn new(stones: impl IntoIterator<Item = [i32; 3]>) -> Self {
            let blocks = stones.into_iter().map(|at| (at, STONE.into())).collect();
            Self {
                blocks,
                paid: 1000,
                slot: 0,
                wear: 0,
            }
        }

        fn swapped(&self) -> usize {
            let planks = kind(PLANKS);
            self.blocks
                .values()
                .filter(|block| **block == planks)
                .count()
        }
    }

    impl Ground for Fake {
        fn kind(&mut self, pos: [i32; 3]) -> Option<String> {
            self.blocks.get(&pos).cloned()
        }

        fn exposed(&mut self, [x, y, z]: [i32; 3]) -> bool {
            let sides = [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ];
            sides
                .iter()
                .any(|[a, b, c]| !self.blocks.contains_key(&[x + a, y + b, z + c]))
        }

        fn swap(&mut self, swap: &Swap) -> bool {
            if self.paid == 0 || self.slot != swap.slot {
                return false;
            }
            self.paid -= 1;
            self.wear += WEAR;
            self.blocks.insert(swap.pos, kind(&swap.to));
            true
        }
    }

    fn swap(pos: [i32; 3], steps: u32) -> Swap {
        Swap {
            pos,
            from: STONE.into(),
            to: PLANKS.into(),
            steps,
            player: 1,
            slot: 0,
        }
    }

    fn run(ground: &mut Fake, start: Swap) {
        let mut queue = VecDeque::from([start]);
        while !queue.is_empty() {
            tick(&mut queue, ground);
        }
    }

    fn line() -> impl Iterator<Item = [i32; 3]> {
        (-9..=9).map(|x| [x, 0, 0])
    }

    #[test]
    fn a_line_goes_as_far_as_the_steps_for_one_item_and_one_wear_each() {
        for (reach, count) in [(steps(0), 7), (steps(1), 9), (steps(3), 13), (0, 1)] {
            let mut ground = Fake::new(line());
            run(&mut ground, swap([0, 0, 0], reach));
            assert_eq!(ground.swapped(), count);
            assert_eq!(1000 - ground.paid, count as u32);
            assert_eq!(ground.wear, count as i32);
        }
    }

    #[test]
    fn it_goes_over_corners_and_not_over_a_gap() {
        let mut ground = Fake::new([[0, 0, 0], [1, 1, 1], [3, 1, 1]]);
        run(&mut ground, swap([0, 0, 0], 3));
        assert_eq!(ground.swapped(), 2);
        assert_eq!(ground.blocks[&[3, 1, 1]], STONE);
    }

    #[test]
    fn the_heart_of_a_cube_stays() {
        let cube = (0..27).map(|n| [n / 9, n / 3 % 3, n % 3]);
        let mut ground = Fake::new(cube);
        run(&mut ground, swap([1, 1, 0], 3));
        assert_eq!(ground.swapped(), 26);
        assert_eq!(ground.blocks[&[1, 1, 1]], STONE);
    }

    #[test]
    fn it_stops_when_the_blocks_run_out() {
        let mut ground = Fake::new(line());
        ground.paid = 3;
        run(&mut ground, swap([0, 0, 0], 3));
        assert_eq!((ground.swapped(), ground.wear), (3, 3));
    }

    #[test]
    fn one_swap_a_tick_in_each_dimension() {
        let mut queues = SwapQueues::default();
        for x in 0..2 {
            assert!(queues.add("a", swap([x * 5, 0, 0], 0)));
            assert!(queues.add("b", swap([x * 5, 0, 0], 0)));
        }
        for dimension in ["a", "b"] {
            let mut ground = Fake::new([[0, 0, 0], [5, 0, 0]]);
            for done in 1..=2 {
                let mut queue = queues.take(dimension).unwrap();
                tick(&mut queue, &mut ground);
                queues.put_back(dimension, queue);
                assert_eq!(ground.swapped(), done);
            }
            assert!(queues.take(dimension).is_none());
        }
    }

    #[test]
    fn a_swap_that_no_longer_holds_is_dropped_and_the_next_done_in_the_same_tick() {
        let mut ground = Fake::new([[0, 0, 0], [5, 0, 0]]);
        ground.blocks.insert([0, 0, 0], "minecraft:dirt[]".into());
        let mut queue = VecDeque::from([swap([0, 0, 0], 3), swap([5, 0, 0], 3)]);
        tick(&mut queue, &mut ground);
        assert_eq!(ground.blocks[&[0, 0, 0]], "minecraft:dirt[]");
        assert_eq!(ground.swapped(), 1);
    }

    #[test]
    fn nothing_happens_once_the_wand_has_left_its_slot() {
        let mut ground = Fake::new(line());
        let mut queue = VecDeque::from([swap([0, 0, 0], 3)]);
        tick(&mut queue, &mut ground);
        ground.slot = 4;
        tick(&mut queue, &mut ground);
        assert!(queue.is_empty());
        assert_eq!(ground.swapped(), 1);
    }

    #[test]
    fn a_block_is_not_swapped_for_itself() {
        let mut queues = SwapQueues::default();
        let mut same = swap([0, 0, 0], 3);
        same.to = "minecraft:stone".into();
        assert!(!queues.add("a", same));
        assert!(queues.take("a").is_none());
    }

    #[test]
    fn what_was_queued_meanwhile_comes_after_what_was_left() {
        let mut queues = SwapQueues::default();
        queues.add("a", swap([2, 0, 0], 0));
        queues.put_back("a", VecDeque::from([swap([1, 0, 0], 0)]));
        let order: Vec<i32> = queues.take("a").unwrap().iter().map(|s| s.pos[0]).collect();
        assert_eq!(order, [1, 2]);
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }

    #[test]
    fn the_whole_state_is_remembered_but_no_water() {
        let stairs = [("waterlogged", "true"), ("half", "top"), ("facing", "west")];
        assert_eq!(
            describe("minecraft:oak_stairs", pairs(&stairs)),
            "minecraft:oak_stairs[facing=west,half=top,waterlogged=false]"
        );
        assert_eq!(describe("minecraft:stone", Vec::new()), "minecraft:stone");
    }

    #[test]
    fn a_kind_has_its_rotation_but_not_its_neighbours() {
        let log = |axis| kind(&format!("minecraft:oak_log[axis={axis}]"));
        assert_ne!(log("x"), log("y"));
        assert_eq!(
            kind("minecraft:oak_fence[east=true,west=false]"),
            kind("minecraft:oak_fence[east=false,west=true]")
        );
        assert_eq!(id("minecraft:oak_log[axis=x]"), "minecraft:oak_log");
    }

    #[test]
    fn a_sideways_log_costs_one_item_and_a_double_slab_cannot_be_paid() {
        assert!(one_item_pays("minecraft:oak_log[axis=x]"));
        assert!(one_item_pays(
            "minecraft:oak_slab[type=top,waterlogged=false]"
        ));
        assert!(!one_item_pays("minecraft:oak_slab[type=double]"));
        assert!(!one_item_pays("minecraft:snow[layers=8]"));
        assert!(!one_item_pays("minecraft:nether_wart[age=3]"));
    }

    #[test]
    fn the_icon_sits_over_its_slot() {
        assert_eq!(hud_place([427.0, 240.0], 0, false), [125.0, 170.0]);
        assert_eq!(hud_place([427.0, 240.0], 8, true), [285.0, 190.0]);
        assert_eq!(hud_sparkle(9), [32.0, 96.0, 32.0, 32.0]);
        assert_eq!(hud_sparkle(31), [224.0, 128.0, 32.0, 32.0]);
    }
}
