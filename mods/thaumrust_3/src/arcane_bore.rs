use rekkit_core::side::Direction;

pub const BLOCK: &str = "thaumrust_3:arcane_bore";

pub const FACING: &str = "facing";

pub const HUNG: &str = "hung";

pub const WAND: &str = "wand";

pub const SLOTS: usize = 2;
pub const WAND_SLOT: usize = 0;
pub const PICKAXE_SLOT: usize = 1;

pub const WAND_ITEM: &str = "thaumrust_3:wand_of_excavation";
pub const PICKAXES: &str = "minecraft:pickaxes";

pub const SCREEN: [f32; 2] = [176.0, 141.0];
pub const PLACES: [[f32; 2]; SLOTS] = [[26.0, 18.0], [74.0, 18.0]];
pub const INVENTORY: [f32; 2] = [8.0, 59.0];

pub const POTENCY: &str = "thaumrust_3:potency";
pub const WAND_FORTUNE: &str = "thaumrust_3:wandfortune";
pub const FORTUNE: &str = "minecraft:fortune";
pub const EFFICIENCY: &str = "minecraft:efficiency";

pub const TURN_SOUND: &str = "thaumrust_3:tool";
pub const TURN_VOLUME: f32 = 0.5;

pub fn turn_pitch(roll: f32) -> f32 {
    0.9 + roll * 0.2
}

pub fn takes(slot: usize, is_wand: bool, is_pickaxe: bool) -> bool {
    match slot {
        WAND_SLOT => is_wand,
        PICKAXE_SLOT => is_pickaxe,
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wear {
    pub damage: u32,
    pub max: u32,
}

impl Wear {
    pub fn nearly_broken(self) -> bool {
        self.damage.saturating_add(1) >= self.max
    }
}

pub fn tools_ready(wand: Option<Wear>, pickaxe: Option<Wear>) -> bool {
    let ready = |tool: Option<Wear>| tool.is_some_and(|tool| !tool.nearly_broken());
    ready(wand) && ready(pickaxe)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub area: u32,

    pub speed: u32,

    pub fortune: u32,
}

pub fn level_of(enchantments: &[(String, u32)], id: &str) -> u32 {
    let found = enchantments.iter().find(|(name, _)| name == id);
    found.map_or(0, |(_, level)| *level)
}

impl Stats {
    pub fn of(wand: &[(String, u32)], pickaxe: &[(String, u32)]) -> Self {
        Self {
            area: level_of(wand, POTENCY),
            speed: level_of(pickaxe, EFFICIENCY),
            fortune: level_of(wand, WAND_FORTUNE).max(level_of(pickaxe, FORTUNE)),
        }
    }
}

pub fn base_side(hung: bool) -> Direction {
    if hung { Direction::Up } else { Direction::Down }
}

pub fn beside(pos: [i32; 3], side: Direction) -> [i32; 3] {
    let step = side.offset();
    std::array::from_fn(|axis| pos[axis] + step[axis])
}

pub fn base_pos(pos: [i32; 3], hung: bool) -> [i32; 3] {
    beside(pos, base_side(hung))
}

pub fn toward(yaw: f32) -> Direction {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => Direction::North,
        1 => Direction::East,
        2 => Direction::South,
        _ => Direction::West,
    }
}

pub fn steep(feet: [f64; 3], pos: [i32; 3]) -> Option<Direction> {
    let [x, y, z] = pos.map(f64::from);
    if (feet[0] - x).abs() >= 2.0 || (feet[2] - z).abs() >= 2.0 {
        return None;
    }
    let eyes = feet[1] + 1.82;
    if eyes - y > 2.0 {
        Some(Direction::Up)
    } else if eyes < y {
        Some(Direction::Down)
    } else {
        None
    }
}

pub fn turns(clicked: Direction, hung: bool, free: bool) -> bool {
    free && clicked != base_side(hung)
}

pub fn powered(bore: bool, base: bool) -> bool {
    bore || base
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enchanted(list: &[(&str, u32)]) -> Vec<(String, u32)> {
        list.iter().map(|(id, n)| (id.to_string(), *n)).collect()
    }

    #[test]
    fn each_slot_takes_its_own_tool_only() {
        assert!(takes(WAND_SLOT, true, false));
        assert!(!takes(WAND_SLOT, false, true));
        assert!(takes(PICKAXE_SLOT, false, true));
        assert!(!takes(PICKAXE_SLOT, true, false));
        assert!(!takes(2, true, true));
    }

    #[test]
    fn it_stops_with_one_use_left_on_either_tool() {
        let tool = |damage| Some(Wear { damage, max: 100 });
        assert!(tools_ready(tool(98), tool(98)));
        assert!(!tools_ready(tool(99), tool(0)));
        assert!(!tools_ready(tool(0), tool(99)));
        assert!(!tools_ready(None, tool(0)));
        assert!(!tools_ready(tool(0), None));

        assert!(!tools_ready(tool(0), Some(Wear { damage: 0, max: 0 })));
    }

    #[test]
    fn the_stats_come_from_the_right_tool() {
        let wand = enchanted(&[(POTENCY, 3), (WAND_FORTUNE, 1), (EFFICIENCY, 4)]);
        let pickaxe = enchanted(&[(EFFICIENCY, 5), (FORTUNE, 3), (POTENCY, 2)]);
        let stats = Stats::of(&wand, &pickaxe);
        assert_eq!((stats.area, stats.speed, stats.fortune), (3, 5, 3));
        assert_eq!(Stats::of(&wand, &[]).fortune, 1);
        assert_eq!(Stats::of(&[], &[]), Stats::default());
    }

    #[test]
    fn it_stands_on_a_base_or_hangs_under_one() {
        assert_eq!(base_pos([1, 5, 2], false), [1, 4, 2]);
        assert_eq!(base_pos([1, 5, 2], true), [1, 6, 2]);
    }

    #[test]
    fn it_faces_the_player() {
        assert_eq!(toward(0.0), Direction::North);
        assert_eq!(toward(90.0), Direction::East);
        assert_eq!(toward(-180.0), Direction::South);
        assert_eq!(toward(-90.0), Direction::West);
        assert_eq!(steep([0.5, 5.0, 0.5], [0, 5, 0]), None);
        assert_eq!(steep([0.5, 5.5, 0.5], [0, 5, 0]), Some(Direction::Up));
        assert_eq!(steep([0.5, 3.0, 0.5], [0, 5, 0]), Some(Direction::Down));
        assert_eq!(steep([2.0, 9.0, 0.5], [0, 5, 0]), None);
    }

    #[test]
    fn a_wand_turns_it_to_any_free_side_but_its_base() {
        for side in Direction::ALL {
            assert_eq!(turns(side, false, true), side != Direction::Down);
            assert_eq!(turns(side, true, true), side != Direction::Up);
            assert!(!turns(side, false, false));
        }
    }

    #[test]
    fn power_on_the_bore_or_the_base_is_enough() {
        assert!(powered(true, false) && powered(false, true));
        assert!(!powered(false, false));
    }
}
