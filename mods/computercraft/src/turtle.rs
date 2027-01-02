//! What a turtle knows: its upgrades, its fuel and the commands it has yet to do (`TurtleAPI`, `TileEntityTurtle`).

use crate::computer::{Answer, Data};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const SLOTS: usize = 16;
/// The most of an item in a slot, and in one command.
pub const FULL: u32 = 64;
/// Ticks an action takes (`s_commandTime`).
pub const TIME: u32 = 8;
/// Commands that may wait.
const QUEUE: usize = 101;
/// The characters of its screen.
pub const SCREEN: [i32; 2] = [39, 13];
/// Fuel of an item that burns for 100 ticks.
const FUEL: u32 = 5;

/// What can be on a turtle's side.
#[derive(Debug, PartialEq)]
pub struct Upgrade {
    pub name: &'static str,
    pub adjective: &'static str,
    pub item: &'static str,
    /// What it does to a creature, by hand; None: not a tool but a peripheral.
    pub damage: Option<u32>,
}

const fn tool(
    name: &'static str,
    adjective: &'static str,
    item: &'static str,
    damage: u32,
) -> Upgrade {
    Upgrade {
        name,
        adjective,
        item,
        damage: Some(damage),
    }
}

const fn peripheral(name: &'static str, adjective: &'static str, item: &'static str) -> Upgrade {
    Upgrade {
        name,
        adjective,
        item,
        damage: None,
    }
}

pub const MODEM: &str = "modem";
pub const WORKBENCH: &str = "workbench";
/// In the original's order. A tool's damage is its item's (7, 4, 5, 6, 1) times 1.5, 0.5, 0.5, 1 and 0.5.
pub const UPGRADES: [Upgrade; 7] = [
    peripheral(MODEM, "Wireless", "computercraft:wireless_modem"),
    peripheral(WORKBENCH, "Crafty", "minecraft:crafting_table"),
    tool("sword", "Melee", "minecraft:diamond_sword", 10),
    tool("shovel", "Digging", "minecraft:diamond_shovel", 2),
    tool("pickaxe", "Mining", "minecraft:diamond_pickaxe", 2),
    tool("axe", "Felling", "minecraft:diamond_axe", 6),
    tool("hoe", "Farming", "minecraft:diamond_hoe", 1),
];

pub fn upgrade(name: &str) -> Option<&'static Upgrade> {
    UPGRADES.iter().find(|u| u.name == name)
}

/// The upgrades on the left and on the right.
pub type Pair = [Option<&'static Upgrade>; 2];

/// `TurtleUpgradeRecipe`: the turtle's sides with the items laid left and right of it. None: they do not fit.
pub fn fit(on: Pair, laid: Pair) -> Option<Pair> {
    let ([mut left, mut right], mut laid) = (on, laid);
    for item in &mut laid {
        let side = match item {
            Some(u) if u.damage.is_some() => &mut left,
            _ => &mut right,
        };
        if side.is_none() {
            *side = item.take();
        }
    }
    if let (None, Some(old)) = (left, right) {
        for item in &mut laid {
            let Some(new) = item.filter(|_| left.is_none()) else {
                continue;
            };
            if old.name == MODEM && new.damage.is_none() {
                left = Some(new);
            } else {
                (left, right) = (Some(old), Some(new));
            }
            *item = None;
        }
    }
    let same = left.is_some() && left == right;
    (!same && laid == [None, None]).then_some([left, right])
}

/// "Wireless Mining Turtle".
pub fn title([left, right]: Pair) -> String {
    let words = [right, left].into_iter().flatten().map(|u| u.adjective);
    words.chain(["Turtle"]).collect::<Vec<_>>().join(" ")
}

/// The turtles of the creative list.
pub fn catalogue() -> Vec<Pair> {
    let (tools, others): (Vec<_>, Vec<_>) = UPGRADES.iter().partition(|u| u.damage.is_some());
    let mut all: Vec<Pair> = vec![[None, None]];
    all.extend(tools.iter().map(|tool| [Some(*tool), None]));
    for right in others {
        all.push([None, Some(right)]);
        let lefts = UPGRADES
            .iter()
            .filter(|u| u.name != right.name && (u.damage.is_some() || right.name == MODEM));
        all.extend(lefts.map(|left| [Some(left), Some(right)]));
    }
    all
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    Front,
    Back,
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    Move(Way),
    Turn {
        right: bool,
    },
    Dig(Way),
    Attack(Way),
    /// With the text for a sign.
    Place(Way, Option<String>),
    Drop(Way, u32),
    Suck(Way),
    Select(u8),
    Detect(Way),
    Compare(Way),
    CompareTo(u8),
    Refuel(u32),
    Transfer(u8, u32),
    Craft(u32),
}

/// What an action looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    /// Towards a world side, 0 (down) to 5 (east).
    Move(u8),
    Left,
    Right,
    Swing,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Turtle {
    pub left: Option<String>,
    pub right: Option<String>,
    pub fuel: u32,
    /// From 0.
    pub selected: u8,
    /// The last motion, and the game time it began.
    pub motion: Option<(Motion, i64)>,
    /// Ticks until the next command.
    #[serde(skip)]
    pub busy: u32,
    /// After an attack: the items that lay about before it. Newer ones close by are its loot.
    #[serde(skip)]
    pub hunt: Option<([i32; 3], Vec<u32>)>,
    issued: u32,
    queue: VecDeque<Task>,
    /// The numbers of the last commands in the queue; those from before a restart have none.
    #[serde(skip)]
    numbers: VecDeque<u32>,
}

/// A slot's item count, and what still fits.
pub type Room = [(u32, u32); SLOTS];

fn number(args: &[Data], at: usize) -> Option<i64> {
    args.get(at).and_then(Data::num).map(|n| n as i64)
}

fn slot(args: &[Data]) -> Result<u8, String> {
    let n = number(args, 0).ok_or("Expected number")?;
    match n {
        1..=16 => Ok(n as u8 - 1),
        _ => Err(format!("Slot number {n} out of range")),
    }
}

fn count(args: &[Data], at: usize, what: &str) -> Result<u32, String> {
    if args.get(at).is_none_or(|a| *a == Data::Nil) {
        return Ok(FULL);
    }
    let n = number(args, at).ok_or("Expected number")?;
    match n {
        0..=64 => Ok(n as u32),
        _ => Err(format!("{what} count {n} out of range")),
    }
}

impl Turtle {
    pub fn new(sides: Pair, fuel: u32) -> Self {
        let [left, right] = sides.map(|side| side.map(|u| u.name.to_string()));
        Self {
            left,
            right,
            fuel,
            ..Self::default()
        }
    }

    /// What the players see of it.
    pub fn shown(&self) -> Self {
        Self {
            selected: self.selected,
            motion: self.motion,
            ..Self::new(self.sides(), 0)
        }
    }

    pub fn sides(&self) -> Pair {
        [&self.left, &self.right].map(|side| upgrade(side.as_deref()?))
    }

    /// Puts a command in the queue; its number, or -1 when the queue is full.
    fn issue(&mut self, task: Task) -> Vec<Data> {
        if self.queue.len() >= QUEUE {
            return vec![(-1.0).into()];
        }
        self.issued += 1;
        self.queue.push_back(task);
        self.numbers.push_back(self.issued);
        vec![f64::from(self.issued).into()]
    }

    /// The next command, with its number.
    pub fn take(&mut self) -> Option<(Task, Option<u32>)> {
        let numbered = self.numbers.len() == self.queue.len();
        let task = self.queue.pop_front()?;
        let number = numbered.then(|| self.numbers.pop_front()).flatten();
        Some((task, number))
    }

    /// Uses `n` fuel; false when there is not enough.
    pub fn burn(&mut self, n: u32) -> bool {
        let left = self.fuel.checked_sub(n);
        self.fuel = left.unwrap_or(self.fuel);
        left.is_some()
    }

    /// `TurtleAPI.callMethod`.
    pub fn call(&mut self, name: &str, args: &[Data], room: &Room) -> Answer {
        use Way::{Back, Down, Front, Up};
        let text = || match args.first() {
            Some(Data::Str(bytes)) => Some(bytes.iter().map(|b| char::from(*b)).collect()),
            _ => None,
        };
        let task = match name {
            "forward" => Task::Move(Front),
            "back" => Task::Move(Back),
            "up" => Task::Move(Up),
            "down" => Task::Move(Down),
            "turnLeft" => Task::Turn { right: false },
            "turnRight" => Task::Turn { right: true },
            "dig" => Task::Dig(Front),
            "digUp" => Task::Dig(Up),
            "digDown" => Task::Dig(Down),
            "attack" => Task::Attack(Front),
            "attackUp" => Task::Attack(Up),
            "attackDown" => Task::Attack(Down),
            "place" => Task::Place(Front, text()),
            "placeUp" => Task::Place(Up, text()),
            "placeDown" => Task::Place(Down, text()),
            "drop" => Task::Drop(Front, count(args, 0, "Item")?),
            "dropUp" => Task::Drop(Up, count(args, 0, "Item")?),
            "dropDown" => Task::Drop(Down, count(args, 0, "Item")?),
            "suck" => Task::Suck(Front),
            "suckUp" => Task::Suck(Up),
            "suckDown" => Task::Suck(Down),
            "detect" => Task::Detect(Front),
            "detectUp" => Task::Detect(Up),
            "detectDown" => Task::Detect(Down),
            "compare" => Task::Compare(Front),
            "compareUp" => Task::Compare(Up),
            "compareDown" => Task::Compare(Down),
            "select" => Task::Select(slot(args)?),
            "compareTo" => Task::CompareTo(slot(args)?),
            "transferTo" => Task::Transfer(slot(args)?, count(args, 1, "Item")?),
            "refuel" => Task::Refuel(count(args, 0, "Item")?),
            "craft" => Task::Craft(count(args, 0, "Crafting")?),
            "getItemCount" => return Ok(vec![f64::from(room[slot(args)? as usize].0).into()]),
            "getItemSpace" => return Ok(vec![f64::from(room[slot(args)? as usize].1).into()]),
            "getFuelLevel" => return Ok(vec![f64::from(self.fuel).into()]),
            _ => return Ok(Vec::new()),
        };
        Ok(self.issue(task))
    }
}

/// The fuel in an item that burns for `ticks`.
pub fn fuel_of(ticks: u32) -> u32 {
    ticks * FUEL / 100
}

/// `TurtleInventoryCrafting`: where the 3x3 grid may lie in the 4x4 slots. The slots of each cell, for every place
/// that leaves nothing outside of it.
pub fn grids(filled: &[bool; SLOTS]) -> Vec<[usize; 9]> {
    let places = [[0, 0], [0, 1], [1, 0], [1, 1]];
    let grid = |[x, y]: [usize; 2]| std::array::from_fn(|i| x + i % 3 + (y + i / 3) * 4);
    let fits = |grid: &[usize; 9]| (0..SLOTS).all(|slot| !filled[slot] || grid.contains(&slot));
    places.into_iter().map(grid).filter(fits).collect()
}
