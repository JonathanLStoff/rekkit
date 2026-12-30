//! The hole a portable hole opens (`TileHole`, `ItemPortableHole.createHole`): how it digs on, when it
//! closes and what it does not replace. And the item's click: how far it counts, what that costs.

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const BLOCK: &str = "thaumrust_3:empty_space";
/// The blocks no hole replaces, besides the config's own list.
pub const BLACKLIST: &str = "thaumrust_3:portable_hole_blacklist";
/// Ticks until the old block is back.
pub const OPEN_TICKS: u16 = 120;

pub const ITEM: &str = "thaumrust_3:portable_hole";
/// The wear at which the item is empty. It never breaks.
pub const FULL_CHARGE: u32 = 321;
pub const CHARGE_PER_BLOCK: u32 = 10;
/// The item counts no further. A full one pays for one block less.
pub const COUNT_LIMIT: u8 = 33;
/// The charge regained for [`REGEN_VIS`].
pub const REGEN_CHARGE: u32 = 10;
pub const REGEN_VIS: i32 = 1;
pub const SOUND: &str = "minecraft:entity.enderman.teleport";
pub const TOO_LITTLE: &str = "The portable hole does not have enough charge to do that.";

/// What an open hole keeps besides the block it replaced.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hole {
    countdown: u16,
    /// Blocks still to open inward, this one included.
    count: u8,
    /// The face the tunnel was opened from; none in the ring round it, which never digs on.
    side: Option<Direction>,
}

/// What a hole opens on its first tick: first the ring, then the next hole of the tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dig {
    pub ring: [[i32; 3]; 8],
    pub next: [i32; 3],
    pub side: Direction,
    pub count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub dig: Option<Dig>,
    pub close: bool,
}

impl Hole {
    pub fn new(side: Option<Direction>, count: u8) -> Self {
        Self {
            countdown: 0,
            count,
            side,
        }
    }

    /// The ticks since it opened.
    pub fn age(&self) -> u16 {
        self.countdown
    }

    /// `TileHole.updateEntity` on the server, for the hole at `pos`.
    pub fn tick(&mut self, pos: [i32; 3]) -> Step {
        let dig = match self.side {
            Some(side) if self.countdown == 0 && self.count > 1 => Some(Dig {
                ring: ring(pos, side),
                next: add(pos, side.opposite().offset()),
                side,
                count: self.count - 1,
            }),
            _ => None,
        };
        self.countdown = self.countdown.saturating_add(1);
        Step {
            dig,
            close: self.countdown >= OPEN_TICKS,
        }
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The 8 blocks round `pos` in the plane across `side`.
fn ring(pos: [i32; 3], side: Direction) -> [[i32; 3]; 8] {
    const ROUND: [[i32; 2]; 8] = [
        [-1, -1],
        [-1, 0],
        [-1, 1],
        [0, -1],
        [0, 1],
        [1, -1],
        [1, 0],
        [1, 1],
    ];
    ROUND.map(|[a, b]| {
        let offset = match side {
            Direction::Down | Direction::Up => [a, 0, b],
            Direction::North | Direction::South => [a, b, 0],
            Direction::West | Direction::East => [0, a, b],
        };
        add(pos, offset)
    })
}

/// What stands where a hole would open.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ground {
    pub air: bool,
    pub hole: bool,
    pub blacklisted: bool,
    pub unbreakable: bool,
    pub block_entity: bool,
    /// Things can walk through it (`walk_through`).
    pub walk_through: bool,
}

impl Ground {
    /// Where the item stops counting the blocks it charges for. It does not look at block entities or
    /// blocks to walk through, so those are paid for although the tunnel ends at them.
    pub fn ends_count(self) -> bool {
        self.air || self.hole || self.blacklisted || self.unbreakable
    }

    /// Whether a hole may replace it (`ItemPortableHole.createHole`).
    pub fn opens(self) -> bool {
        !(self.ends_count() || self.block_entity || self.walk_through)
    }
}

/// `Block.getBlocksMovement`, which goes by the block's material and not by its boxes: a repeater or a
/// lily pad counts as open, a pressure plate or a sign as solid. `boxless`: it has no collision box.
pub fn walk_through(block: &str, boxless: bool) -> bool {
    let name = block.strip_prefix("minecraft:").unwrap_or(block);
    if name.ends_with("_pressure_plate") || name.ends_with("_sign") {
        return false;
    }
    boxless
        || name.starts_with("potted_")
        || matches!(
            name,
            "snow" | "ladder" | "repeater" | "comparator" | "flower_pot" | "lily_pad" | "cocoa"
        )
}

/// Whether no hole replaces `block`: by the tag, or by the config's own list.
pub fn blacklisted(block: &str, tagged: bool, listed: &[String]) -> bool {
    tagged || listed.iter().any(|name| name == block)
}

/// The wear after a tick near a node, if the item takes vis at all.
pub fn recharged(wear: u32) -> Option<u32> {
    wear.checked_sub(REGEN_CHARGE)
}

/// The wear after paying for `blocks`; none when the charge is too low.
pub fn worn(wear: u32, blocks: u8) -> Option<u32> {
    let after = wear.checked_add(u32::from(blocks) * CHARGE_PER_BLOCK)?;
    (after <= FULL_CHARGE).then_some(after)
}

/// What a click with the item needs of the world.
pub trait Clicked {
    fn ground(&mut self, pos: [i32; 3]) -> Option<Ground>;
    /// The item's wear now.
    fn wear(&mut self) -> Option<u32>;
    /// Gives the item this wear; false if it could not.
    fn set_wear(&mut self, wear: u32) -> bool;
    fn tell_too_little(&mut self);
    /// False when what stands there may not be replaced.
    fn open(&mut self, pos: [i32; 3], hole: &Hole) -> bool;
    fn sound(&mut self, pos: [i32; 3]);
}

/// `ItemPortableHole.onItemUseFirst` on the server, on the face `side` of the block at `pos`. True when a
/// hole opened. The sound comes in any case.
pub fn click(world: &mut impl Clicked, pos: [i32; 3], side: Direction) -> bool {
    let blocks = count(world, pos, side);
    let opened = match world.wear().map(|wear| (wear, worn(wear, blocks))) {
        Some((wear, Some(after))) => {
            let paid = after == wear || world.set_wear(after);
            paid && world.open(pos, &Hole::new(Some(side), blocks + 1))
        }
        Some((_, None)) => {
            world.tell_too_little();
            false
        }
        None => false,
    };
    world.sound(pos);
    opened
}

/// The blocks the item charges for, from `pos` inward.
fn count(world: &mut impl Clicked, pos: [i32; 3], side: Direction) -> u8 {
    let inward = side.opposite().offset();
    let mut at = pos;
    for blocks in 0..COUNT_LIMIT {
        if world.ground(at).is_none_or(Ground::ends_count) {
            return blocks;
        }
        at = add(at, inward);
    }
    COUNT_LIMIT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of solid blocks southward from `AT`, then air.
    struct Row {
        blocks: i32,
        /// What stands at one step of the row instead.
        other: Option<(i32, Ground)>,
        wear: u32,
        told: u32,
        opened: Vec<([i32; 3], Hole)>,
        sounds: Vec<[i32; 3]>,
    }

    impl Row {
        fn new(blocks: i32, wear: u32) -> Self {
            Self {
                blocks,
                other: None,
                wear,
                told: 0,
                opened: Vec::new(),
                sounds: Vec::new(),
            }
        }

        fn click(&mut self) -> bool {
            click(self, AT, Direction::North)
        }
    }

    impl Clicked for Row {
        fn ground(&mut self, pos: [i32; 3]) -> Option<Ground> {
            assert_eq!(pos[..2], AT[..2]);
            let step = pos[2] - AT[2];
            Some(match self.other {
                Some((at, ground)) if at == step => ground,
                _ => Ground {
                    air: step >= self.blocks,
                    ..Ground::default()
                },
            })
        }

        fn wear(&mut self) -> Option<u32> {
            Some(self.wear)
        }

        fn set_wear(&mut self, wear: u32) -> bool {
            self.wear = wear;
            true
        }

        fn tell_too_little(&mut self) {
            self.told += 1;
        }

        fn open(&mut self, pos: [i32; 3], hole: &Hole) -> bool {
            let opens = self.ground(pos).is_some_and(Ground::opens);
            if opens {
                self.opened.push((pos, hole.clone()));
            }
            opens
        }

        fn sound(&mut self, pos: [i32; 3]) {
            self.sounds.push(pos);
        }
    }

    #[test]
    fn pays_10_a_block_and_opens_one_hole_that_digs_on() {
        let mut row = Row::new(3, 0);
        assert!(row.click());
        let first = Hole::new(Some(Direction::North), 4);
        assert_eq!((row.wear, row.told), (30, 0));
        assert_eq!(row.opened, [(AT, first)]);
    }

    #[test]
    fn a_full_one_pays_for_32_blocks_and_refuses_33() {
        let mut row = Row::new(32, 0);
        assert!(row.click());
        assert_eq!(row.wear, 320);
        for blocks in [33, 34, 1000] {
            let mut row = Row::new(blocks, 0);
            assert!(!row.click());
            assert_eq!((row.wear, row.told, row.opened.len()), (0, 1, 0));
        }
    }

    #[test]
    fn charge_of_29_is_too_little_for_3_blocks_and_30_is_not() {
        let mut row = Row::new(3, FULL_CHARGE - 29);
        assert!(!row.click());
        assert_eq!((row.wear, row.told), (FULL_CHARGE - 29, 1));
        let mut row = Row::new(3, FULL_CHARGE - 30);
        assert!(row.click());
        assert_eq!((row.wear, row.told), (FULL_CHARGE, 0));
    }

    #[test]
    fn the_teleport_sounds_also_when_nothing_opens() {
        let bedrock = Ground {
            unbreakable: true,
            ..Ground::default()
        };
        let mut opens = Row::new(3, 0);
        let mut empty = Row::new(3, FULL_CHARGE);
        let mut stopped = Row::new(3, 0);
        stopped.other = Some((0, bedrock));
        assert!(opens.click() && !empty.click() && !stopped.click());
        for row in [opens, empty, stopped] {
            assert_eq!(row.sounds, [AT]);
        }
    }

    #[test]
    fn bedrock_ends_the_count_and_a_chest_does_not() {
        let bedrock = Ground {
            unbreakable: true,
            ..Ground::default()
        };
        let chest = Ground {
            block_entity: true,
            ..Ground::default()
        };
        let mut row = Row::new(5, 7);
        row.other = Some((0, bedrock));
        assert!(!row.click());
        assert_eq!((row.wear, row.told), (7, 0));
        row.other = Some((2, bedrock));
        assert!(row.click());
        assert_eq!(row.wear, 27);
        let mut row = Row::new(5, 0);
        row.other = Some((2, chest));
        assert!(row.click());
        assert_eq!(row.wear, 50);
    }

    #[test]
    fn recharges_10_until_less_than_10_is_missing() {
        assert_eq!(recharged(9), None);
        assert_eq!(recharged(10), Some(0));
        assert_eq!(recharged(FULL_CHARGE), Some(311));
        let ticks = std::iter::successors(Some(305), |wear| recharged(*wear));
        assert_eq!(ticks.last(), Some(5));
    }

    #[test]
    fn the_tag_lists_what_the_original_blacklists() {
        let tag: serde_json::Value = serde_json::from_str(include_str!(
            "../content/data/thaumrust_3/tags/block/portable_hole_blacklist.json"
        ))
        .unwrap();
        let blocks = [
            "thaumrust_3:flux_goo",
            "thaumrust_3:infernal_furnace",
            "thaumrust_3:infusion_altar",
            "thaumrust_3:arcane_wood_block",
            "#minecraft:beds",
            "#minecraft:wooden_doors",
            "minecraft:iron_door",
        ];
        assert_eq!(tag, serde_json::json!({ "values": blocks }));
    }

    #[test]
    fn the_config_adds_to_the_blacklist() {
        let listed = ["minecraft:stone".to_owned(), "minecraft:glass".to_owned()];
        assert!(blacklisted("minecraft:glass", false, &listed));
        assert!(blacklisted("minecraft:stone", false, &listed));
        assert!(blacklisted("minecraft:iron_door", true, &listed));
        assert!(!blacklisted("minecraft:dirt", false, &listed));
        assert!(!blacklisted("minecraft:stone", false, &[]));
    }

    const AT: [i32; 3] = [10, 20, 30];

    #[test]
    fn closes_on_tick_120_and_digs_only_on_the_first() {
        let mut hole = Hole::new(Some(Direction::North), 5);
        let first = hole.tick(AT);
        assert!(first.dig.is_some() && !first.close);
        for tick in 2..OPEN_TICKS {
            let quiet = Step {
                dig: None,
                close: false,
            };
            assert_eq!(hole.tick(AT), quiet, "tick {tick}");
        }
        assert!(hole.tick(AT).close);
    }

    #[test]
    fn digs_away_from_the_clicked_face() {
        let inward = [
            (Direction::Down, [10, 21, 30]),
            (Direction::Up, [10, 19, 30]),
            (Direction::North, [10, 20, 31]),
            (Direction::South, [10, 20, 29]),
            (Direction::West, [11, 20, 30]),
            (Direction::East, [9, 20, 30]),
        ];
        for (side, next) in inward {
            let dig = Hole::new(Some(side), 3).tick(AT).dig.unwrap();
            assert_eq!((dig.next, dig.side, dig.count), (next, side, 2));
            let axis = side.offset().iter().position(|&o| o != 0).unwrap();
            let mut ring = dig.ring.to_vec();
            ring.sort_unstable();
            ring.dedup();
            assert_eq!(ring.len(), 8);
            assert!(!ring.contains(&AT));
            for at in ring {
                assert_eq!(at[axis], AT[axis]);
                assert!((0..3).all(|i| (at[i] - AT[i]).abs() <= 1));
            }
        }
    }

    #[test]
    fn the_last_hole_and_the_ring_do_not_dig() {
        assert_eq!(Hole::new(Some(Direction::Up), 1).tick(AT).dig, None);
        assert_eq!(Hole::new(None, 1).tick(AT).dig, None);
        assert_eq!(Hole::new(None, 9).tick(AT).dig, None);
    }

    #[test]
    fn a_reloaded_hole_goes_on_counting() {
        let mut hole = Hole::new(Some(Direction::East), 4);
        for _ in 0..50 {
            hole.tick(AT);
        }
        assert_eq!(hole.age(), 50);
        let saved = serde_json::to_string(&hole).unwrap();
        let mut loaded: Hole = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded, hole);
        let left = (1..200).find(|_| loaded.tick(AT).close);
        assert_eq!(left, Some(70));
    }

    #[test]
    fn what_ends_the_tunnel_and_what_ends_the_count() {
        let with = |set: fn(&mut Ground)| {
            let mut ground = Ground::default();
            set(&mut ground);
            (ground.opens(), ground.ends_count())
        };
        assert_eq!(with(|_| ()), (true, false));
        assert_eq!(with(|g| g.air = true), (false, true));
        assert_eq!(with(|g| g.hole = true), (false, true));
        assert_eq!(with(|g| g.blacklisted = true), (false, true));
        assert_eq!(with(|g| g.unbreakable = true), (false, true));
        assert_eq!(with(|g| g.block_entity = true), (false, false));
        assert_eq!(with(|g| g.walk_through = true), (false, false));
    }

    #[test]
    fn walking_through_goes_by_material() {
        assert!(walk_through("minecraft:torch", true));
        assert!(walk_through("minecraft:water", true));
        assert!(walk_through("minecraft:snow", false));
        assert!(walk_through("minecraft:repeater", false));
        assert!(!walk_through("minecraft:stone", false));
        assert!(!walk_through("minecraft:stone_pressure_plate", true));
        assert!(!walk_through("minecraft:snow_block", false));
    }
}
