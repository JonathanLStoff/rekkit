use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const BLOCK: &str = "thaumrust_3:empty_space";

pub const BLACKLIST: &str = "thaumrust_3:portable_hole_blacklist";

pub const OPEN_TICKS: u16 = 120;

pub const ITEM: &str = "thaumrust_3:portable_hole";

pub const FULL_CHARGE: u32 = 321;
pub const CHARGE_PER_BLOCK: u32 = 10;

pub const COUNT_LIMIT: u8 = 33;

pub const REGEN_CHARGE: u32 = 10;
pub const REGEN_VIS: i32 = 1;
pub const SOUND: &str = "minecraft:entity.enderman.teleport";
pub const TOO_LITTLE: &str = "The portable hole does not have enough charge to do that.";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hole {
    countdown: u16,

    count: u8,

    side: Option<Direction>,
}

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

    pub fn age(&self) -> u16 {
        self.countdown
    }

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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ground {
    pub air: bool,
    pub hole: bool,
    pub blacklisted: bool,
    pub unbreakable: bool,
    pub block_entity: bool,

    pub walk_through: bool,
}

impl Ground {
    pub fn ends_count(self) -> bool {
        self.air || self.hole || self.blacklisted || self.unbreakable
    }

    pub fn opens(self) -> bool {
        !(self.ends_count() || self.block_entity || self.walk_through)
    }
}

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

pub fn blacklisted(block: &str, tagged: bool, listed: &[String]) -> bool {
    tagged || listed.iter().any(|name| name == block)
}

pub fn recharged(wear: u32) -> Option<u32> {
    wear.checked_sub(REGEN_CHARGE)
}

pub fn worn(wear: u32, blocks: u8) -> Option<u32> {
    let after = wear.checked_add(u32::from(blocks) * CHARGE_PER_BLOCK)?;
    (after <= FULL_CHARGE).then_some(after)
}

pub trait Clicked {
    fn ground(&mut self, pos: [i32; 3]) -> Option<Ground>;

    fn wear(&mut self) -> Option<u32>;

    fn set_wear(&mut self, wear: u32) -> bool;
    fn tell_too_little(&mut self);

    fn open(&mut self, pos: [i32; 3], hole: &Hole) -> bool;
    fn sound(&mut self, pos: [i32; 3]);
}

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

    struct Row {
        blocks: i32,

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
