//! Where an elevator takes its player (`ElevatorActionHandler`, `ElevatorBlockRules`): the search
//! along its column, what may stand in the way, and what a ride costs.

use std::collections::HashMap;

use super::elevator::Colour;

/// What the search needs to know of the cells above and below an elevator, by their height.
pub trait Shaft {
    /// None outside the world and in a chunk that is not loaded.
    fn cell(&self, y: i32) -> Option<Cell>;
    /// The box one collides with there; None for a cell without one.
    fn collision(&self, y: i32) -> Option<[f64; 6]>;
    /// The rule for the block there.
    fn action(&self, y: i32) -> Action;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    Air,
    Block,
    /// An elevator, and the way it turns who arrives (a yaw), if it does.
    Elevator {
        colour: Colour,
        turns_to: Option<f32>,
    },
}

/// What a block between two elevators does to the search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Passed as if it were air.
    Ignore,
    /// Ends the search.
    Abort,
    /// Counted: only so many may stand in the way.
    Increment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
}

/// The settings of a search.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// How many cells it looks at.
    pub reach: i32,
    /// Nothing in the way matters, not even an `Abort`.
    pub ignore_blocks: bool,
    pub max_in_the_way: i32,
    /// Whether a player may arrive in a small enough block.
    pub small_blocks_have_room: bool,
}

/// The elevator that was found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub y: i32,
    pub turns_to: Option<f32>,
}

/// The nearest elevator of `colour` that a player `tall` blocks high can stand on, from the one at
/// `y`. The search ends at the first cell that is not loaded.
pub fn find(
    shaft: &impl Shaft,
    y: i32,
    way: Way,
    colour: Colour,
    tall: f64,
    limits: &Limits,
) -> Option<Stop> {
    let mut in_the_way = 0;
    for step in 1..=limits.reach {
        let y = match way {
            Way::Up => y.checked_add(step)?,
            Way::Down => y.checked_sub(step)?,
        };
        match shaft.cell(y)? {
            Cell::Air => continue,
            Cell::Elevator {
                colour: other,
                turns_to,
            } if other == colour && has_room(shaft, y, tall, limits) => {
                return Some(Stop { y, turns_to });
            }
            // An elevator one cannot stop at is in the way like any other block.
            Cell::Elevator { .. } | Cell::Block => {}
        }
        if limits.ignore_blocks {
            continue;
        }
        match shaft.action(y) {
            Action::Ignore => {}
            Action::Abort => return None,
            Action::Increment => {
                in_the_way += 1;
                if in_the_way > limits.max_in_the_way {
                    return None;
                }
            }
        }
    }
    None
}

/// Whether a player `tall` blocks high can stand on the block at `y`.
fn has_room(shaft: &impl Shaft, y: i32, tall: f64, limits: &Limits) -> bool {
    let cells = (tall.abs().ceil() as i32).max(1);
    (1..=cells).all(|up| {
        let y = y.saturating_add(up);
        matches!(shaft.cell(y), None | Some(Cell::Air))
            || limits.small_blocks_have_room && is_small(shaft.collision(y))
    })
}

/// The original asks for the mean of a box's three edges, not for its height: a carpet and a fence
/// post are small, a slab is not.
fn is_small(collision: Option<[f64; 6]>) -> bool {
    collision.is_none_or(|[x, y, z, to_x, to_y, to_z]| {
        ((to_x - x) + (to_y - y) + (to_z - z)) / 3.0 < 0.7
    })
}

/// The action for a block without a rule of its own.
pub fn default_action(ignore_half_blocks: bool, is_full_cube: bool) -> Action {
    if ignore_half_blocks && !is_full_cube {
        Action::Ignore
    } else {
        Action::Increment
    }
}

/// The rules of `specialBlockRules`, by block, and what is wrong with the entries that were left
/// out. Of two rules for one block the later holds.
pub fn rules(
    entries: &[String],
    exists: impl Fn(&str) -> bool,
) -> (HashMap<String, Action>, Vec<String>) {
    let mut rules = HashMap::new();
    let mut problems = Vec::new();
    for entry in entries {
        let parts: Vec<_> = entry.split(':').map(str::trim).collect();
        let [mod_id, name, action] = parts[..] else {
            problems.push(format!(
                "elevator rule {entry:?}: it must have exactly 3 parts, <modId>:<blockName>:<action>"
            ));
            continue;
        };
        let action = match action.to_lowercase().as_str() {
            "ignore" => Action::Ignore,
            "abort" => Action::Abort,
            "increment" => Action::Increment,
            _ => {
                problems.push(format!(
                    "elevator rule {entry:?}: unknown action {action:?}"
                ));
                continue;
            }
        };
        let block = format!("{mod_id}:{name}");
        if exists(&block) {
            rules.insert(block, action);
        } else {
            problems.push(format!(
                "elevator rule {entry:?}: there is no block {block}"
            ));
        }
    }
    (rules, problems)
}

/// The experience points a ride from `feet` to the elevator at `y` costs a player who pays.
pub fn cost(ratio: f32, feet: f64, y: i32) -> i32 {
    // Whole blocks, cut off, as the original's cast has it.
    let distance = (feet - f64::from(y)).abs() as i32;
    (ratio * distance as f32).ceil() as i32
}

/// What is left of `points` after a ride for `cost`; None when they are too few.
pub fn pay(points: i32, cost: i32) -> Option<i32> {
    (points >= cost).then(|| points.saturating_sub(cost))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const LIMITS: Limits = Limits {
        reach: 20,
        ignore_blocks: false,
        max_in_the_way: 4,
        small_blocks_have_room: true,
    };
    const WHITE: Cell = Cell::Elevator {
        colour: Colour::WHITE,
        turns_to: None,
    };
    const BLACK: Cell = Cell::Elevator {
        colour: Colour::BLACK,
        turns_to: Some(90.0),
    };
    const CUBE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    const CARPET: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.0625, 1.0];
    const SLAB: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];
    const POST: [f64; 6] = [0.375, 0.0, 0.375, 0.625, 1.5, 0.625];

    /// A world from 0 to 255 of air, but for its cells.
    #[derive(Default)]
    struct Column {
        cells: HashMap<i32, Cell>,
        boxes: HashMap<i32, Option<[f64; 6]>>,
        actions: HashMap<i32, Action>,
        unloaded: HashSet<i32>,
    }

    impl Column {
        fn of(cells: &[(i32, Cell)]) -> Self {
            Self {
                cells: cells.iter().copied().collect(),
                ..Self::default()
            }
        }

        fn find(&self, y: i32, way: Way, limits: &Limits) -> Option<i32> {
            find(self, y, way, Colour::WHITE, 1.8, limits).map(|stop| stop.y)
        }
    }

    impl Shaft for Column {
        fn cell(&self, y: i32) -> Option<Cell> {
            ((0..256).contains(&y) && !self.unloaded.contains(&y))
                .then(|| self.cells.get(&y).copied().unwrap_or(Cell::Air))
        }

        fn collision(&self, y: i32) -> Option<[f64; 6]> {
            self.boxes.get(&y).copied().unwrap_or(Some(CUBE))
        }

        fn action(&self, y: i32) -> Action {
            self.actions.get(&y).copied().unwrap_or(Action::Increment)
        }
    }

    fn stones(from: i32, to: i32) -> Vec<(i32, Cell)> {
        (from..=to).map(|y| (y, Cell::Block)).collect()
    }

    #[test]
    fn finds_the_nearest_elevator_either_way() {
        let column = Column::of(&[(10, WHITE), (50, WHITE), (54, WHITE), (60, WHITE)]);
        assert_eq!(column.find(50, Way::Up, &LIMITS), Some(54));
        assert_eq!(column.find(60, Way::Down, &LIMITS), Some(54));
        assert_eq!(column.find(54, Way::Down, &LIMITS), Some(50));
        assert_eq!(column.find(60, Way::Up, &LIMITS), None);
    }

    #[test]
    fn looks_as_far_as_its_reach() {
        let column = Column::of(&[(50, WHITE), (70, WHITE), (29, WHITE)]);
        assert_eq!(column.find(50, Way::Up, &LIMITS), Some(70));
        assert_eq!(column.find(50, Way::Down, &LIMITS), None);
        let reach = |reach| Limits { reach, ..LIMITS };
        assert_eq!(column.find(50, Way::Up, &reach(19)), None);
        assert_eq!(column.find(50, Way::Down, &reach(21)), Some(29));
        assert_eq!(column.find(50, Way::Up, &reach(0)), None);
    }

    #[test]
    fn ends_at_the_worlds_edge_and_at_a_chunk_that_is_not_loaded() {
        let far = Limits {
            reach: 384,
            ..LIMITS
        };
        let mut column = Column::of(&[(50, WHITE), (54, WHITE)]);
        assert_eq!(column.find(54, Way::Up, &far), None);
        column.unloaded.insert(52);
        assert_eq!(column.find(50, Way::Up, &far), None);
    }

    #[test]
    fn passes_another_colour_as_a_block() {
        let mut column = Column::of(&[(50, WHITE), (52, BLACK), (55, WHITE)]);
        assert_eq!(column.find(50, Way::Up, &LIMITS), Some(55));
        let none = Limits {
            max_in_the_way: 0,
            ..LIMITS
        };
        assert_eq!(column.find(50, Way::Up, &none), None);
        column.actions.insert(52, Action::Ignore);
        assert_eq!(column.find(50, Way::Up, &none), Some(55));
        let found = find(&column, 48, Way::Up, Colour::BLACK, 1.8, &LIMITS);
        let turns_to = Some(90.0);
        assert_eq!(found, Some(Stop { y: 52, turns_to }));
    }

    #[test]
    fn counts_the_blocks_in_the_way() {
        let mut cells = stones(52, 55);
        cells.push((56, WHITE));
        assert_eq!(Column::of(&cells).find(50, Way::Up, &LIMITS), Some(56));
        let mut cells = stones(52, 56);
        cells.push((57, WHITE));
        let column = Column::of(&cells);
        assert_eq!(column.find(50, Way::Up, &LIMITS), None);
        let all = Limits {
            ignore_blocks: true,
            ..LIMITS
        };
        assert_eq!(column.find(50, Way::Up, &all), Some(57));
    }

    #[test]
    fn rules_let_blocks_pass_or_end_the_search() {
        let mut cells = stones(51, 60);
        cells.push((61, WHITE));
        let mut column = Column::of(&cells);
        column.actions = (51..=60).map(|y| (y, Action::Ignore)).collect();
        assert_eq!(column.find(50, Way::Up, &LIMITS), Some(61));
        column.actions.insert(55, Action::Abort);
        assert_eq!(column.find(50, Way::Up, &LIMITS), None);
        // With every block ignored the original does not ask for the rules at all.
        let all = Limits {
            ignore_blocks: true,
            ..LIMITS
        };
        assert_eq!(column.find(50, Way::Up, &all), Some(61));
    }

    #[test]
    fn a_player_needs_head_room() {
        let mut column = Column::of(&[(50, WHITE), (54, WHITE), (56, Cell::Block)]);
        assert_eq!(column.find(50, Way::Up, &LIMITS), None);
        let crawling = find(&column, 50, Way::Up, Colour::WHITE, 0.6, &LIMITS);
        assert_eq!(crawling.map(|stop| stop.y), Some(54));
        let strict = Limits {
            small_blocks_have_room: false,
            ..LIMITS
        };
        for (collision, room) in [
            (None, true),
            (Some(CARPET), true),
            (Some(POST), true),
            (Some(SLAB), false),
        ] {
            column.boxes.insert(56, collision);
            assert_eq!(column.find(50, Way::Up, &LIMITS).is_some(), room);
            assert_eq!(column.find(50, Way::Up, &strict), None);
        }
    }

    #[test]
    fn half_blocks_count_unless_the_setting_says_otherwise() {
        assert_eq!(default_action(false, false), Action::Increment);
        assert_eq!(default_action(false, true), Action::Increment);
        assert_eq!(default_action(true, true), Action::Increment);
        assert_eq!(default_action(true, false), Action::Ignore);
    }

    #[test]
    fn rules_are_read_and_bad_ones_are_left_out() {
        let entries = [
            "minecraft:stone:abort",
            "minecraft:glass:IGNORE",
            "minecraft:glass:increment",
            "minecraft:dirt",
            "minecraft:dirt:fly",
            "minecraft:nothing:abort",
            "id:1:abort",
            "",
        ]
        .map(str::to_owned);
        let known = ["minecraft:stone", "minecraft:glass", "minecraft:dirt"];
        let (rules, problems) = rules(&entries, |block| known.contains(&block));
        assert_eq!(rules.len(), 2);
        assert_eq!(rules["minecraft:stone"], Action::Abort);
        assert_eq!(rules["minecraft:glass"], Action::Increment);
        assert_eq!(problems.len(), 5);
        assert!(problems[2].contains("minecraft:nothing"));
    }

    #[test]
    fn a_ride_costs_by_whole_blocks_rounded_up() {
        assert_eq!(cost(0.0, 65.0, 80), 0);
        assert_eq!(cost(1.0, 65.0, 68), 3);
        assert_eq!(cost(1.0, 65.42, 68), 2);
        assert_eq!(cost(0.5, 65.0, 68), 2);
        assert_eq!(cost(1.5, 65.0, 60), 8);
        assert_eq!(pay(8, 8), Some(0));
        assert_eq!(pay(7, 8), None);
        assert_eq!(pay(0, 0), Some(0));
    }
}
