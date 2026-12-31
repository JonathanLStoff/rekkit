use crate::meteor::Reagents;
use crate::omega::elements::Element;
use crate::reagent::Reagent;
use rekkit_core::fluid::FluidTank;
use rekkit_core::inventory::ItemStack;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

pub type Pos = [i32; 3];

pub type Name = String;

pub type Slot = Option<ItemStack>;

pub const CELL_BUDGET: u32 = 50_000;

pub const BLOCK_BUDGET: u32 = 4_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Owner(pub u128);

impl fmt::Display for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hex = format!("{:032x}", self.0);
        write!(
            f,
            "{}-{}-{}-{}-{}",
            &hex[..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..]
        )
    }
}

impl FromStr for Owner {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex: String = s.chars().filter(|c| *c != '-').collect();
        if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("an owner is a UUID");
        }
        u128::from_str_radix(&hex, 16)
            .map(Owner)
            .map_err(|_| "an owner is a UUID")
    }
}

impl From<Owner> for String {
    fn from(owner: Owner) -> String {
        owner.to_string()
    }
}

impl TryFrom<String> for Owner {
    type Error = &'static str;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub id: Name,

    pub state: BTreeMap<String, String>,

    pub hardness: f32,

    pub resistance: f32,

    pub replaceable: bool,

    pub fluid: bool,

    pub source: bool,

    pub block_entity: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Player,

    Mob,

    Item,

    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Active {
    pub id: Name,

    pub amplifier: i32,

    pub ticks: i32,
}

impl Body {
    pub fn solid(&self) -> bool {
        match self.class {
            Class::Player | Class::Mob => true,
            Class::Item => false,
            _ => {
                self.kind.ends_with("boat")
                    || self.kind.ends_with("_raft")
                    || self.kind.ends_with("minecart")
                    || matches!(
                        self.kind.as_str(),
                        "minecraft:tnt"
                            | "minecraft:falling_block"
                            | "minecraft:end_crystal"
                            | "minecraft:fireball"
                            | "minecraft:item_frame"
                            | "minecraft:glow_item_frame"
                            | "minecraft:painting"
                            | "minecraft:leash_knot"
                    )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: u32,

    pub kind: Name,

    pub class: Class,

    pub undead: bool,

    pub fire_immune: bool,

    pub pos: [f64; 3],

    pub size: [f64; 3],

    pub health: f32,

    pub max_health: f32,

    pub owner: Option<Owner>,

    pub age: u32,

    pub motion: [f64; 3],

    pub fall: f32,

    pub air: i32,

    pub effects: Vec<Active>,
}

impl Body {
    pub fn effect(&self, id: &str) -> Option<&Active> {
        self.effects.iter().find(|a| a.id == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Animal {
    pub age: i32,

    pub in_love: Option<i32>,
}

pub trait View {
    fn block(&self, pos: Pos) -> Option<Cell>;

    fn random(&mut self) -> f64;

    fn light(&self, pos: Pos) -> Option<u8>;

    fn height(&self) -> (i32, i32);

    fn open_sky(&self, _pos: Pos) -> bool {
        false
    }

    fn day_time(&self) -> i64 {
        0
    }

    fn bodies(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body>;

    fn tank(&mut self, _pos: Pos) -> Option<FluidTank> {
        None
    }

    fn inventory(&mut self, _pos: Pos) -> Option<Vec<Slot>> {
        None
    }

    fn face_slots(&mut self, _pos: Pos, _side: Direction) -> Option<Vec<(u32, ItemStack)>> {
        None
    }

    fn table_working(&self, _pos: Pos) -> bool {
        false
    }

    fn food(&self, _item: &str) -> Option<(i32, f32)> {
        None
    }

    fn saturation(&self, _body: u32) -> Option<f32> {
        None
    }

    fn craft(&self, _grid: &[Slot]) -> Option<(ItemStack, Vec<Slot>)> {
        None
    }

    fn block_of_item(&self, _item: &str) -> Option<Name> {
        None
    }

    fn demon_blood(&self, _pos: Pos) -> bool {
        false
    }

    fn sees_sky(&self, _pos: Pos) -> bool {
        false
    }

    fn reagents(&mut self, _pos: Pos) -> Vec<(Reagent, u32)> {
        Vec::new()
    }

    fn dust(&self, _block: &str) -> Option<Name> {
        None
    }

    fn animal(&mut self, _body: u32) -> Option<Animal> {
        None
    }

    fn bound_owner(&self, _stack: &ItemStack) -> Option<Owner> {
        None
    }

    fn item(&self, _body: u32) -> Option<ItemStack> {
        None
    }

    fn custom_data(&self, _stack: &ItemStack, _key: &str) -> Option<String> {
        None
    }

    fn young(&mut self, _body: u32) -> bool {
        false
    }

    fn solid_face(&self, _pos: Pos, _face: Direction) -> bool {
        false
    }

    fn creative(&self, _body: u32) -> bool {
        false
    }

    fn may_change(&mut self, _owner: Owner, _pos: Pos) -> bool {
        false
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MobEffect {
    pub id: &'static str,
    pub ticks: i32,
    pub amplifier: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Set {
        pos: Pos,
        id: Name,
    },

    Break {
        pos: Pos,
        drops: bool,
    },

    Swap {
        a: Pos,
        b: Pos,
    },

    SwapThen {
        a: Pos,
        b: Pos,
        then: Vec<Act>,
    },

    BreakSilk {
        pos: Pos,
    },

    BreakSmelt {
        pos: Pos,
    },

    Harvest {
        pos: Pos,
    },

    Place {
        pos: Pos,
        block: Name,
        from: Pos,
        slot: u32,
    },

    Saturate {
        body: u32,
        saturation: f32,
    },

    Hurt {
        body: u32,
        amount: f32,
        cause: &'static str,
        by: Option<u32>,
    },

    Heal {
        body: u32,
        amount: f32,
    },

    SetHealth {
        body: u32,
        health: f32,
    },

    Effect {
        body: u32,
        id: &'static str,
        ticks: i32,
        amplifier: i32,
    },

    ClearEffect {
        body: u32,
        id: &'static str,
    },

    Push {
        body: u32,
        motion: [f64; 3],
    },

    Teleport {
        body: u32,
        to: [f64; 3],
    },

    SetMotion {
        body: u32,
        motion: [f64; 3],
    },

    SetFall {
        body: u32,
        distance: f32,
    },

    SetAir {
        body: u32,
        air: i32,
    },

    Fly {
        body: u32,
        allowed: bool,
    },

    Spawn {
        kind: &'static str,
        at: [f64; 3],
        effects: Vec<MobEffect>,
    },

    Thunderstorm {
        ticks: i32,
    },

    SetDayTime {
        time: i64,
    },

    SpawnItem {
        stack: ItemStack,
        at: [f64; 3],
    },

    InsertItem {
        pos: Pos,
        slot: u32,
        stack: ItemStack,
    },

    TakeItem {
        pos: Pos,
        slot: u32,
        count: u32,
    },

    Discard {
        body: u32,
    },

    Ignite {
        body: u32,
        seconds: u32,
    },

    Fluid {
        pos: Pos,
        amount: i32,
    },

    Reagent {
        pos: Pos,
        id: Name,
        amount: i32,
    },

    Lp {
        owner: Owner,
        delta: i64,
    },

    Explode {
        at: [f64; 3],
        power: f32,
        breaks: bool,
        by: Option<u32>,
    },

    Lightning {
        at: [f64; 3],
    },

    Sound {
        name: &'static str,
        at: [f64; 3],
        volume: f32,
        pitch: f32,
    },

    Particles {
        name: &'static str,
        at: [f64; 3],
        motion: [f64; 3],
    },

    Grow {
        pos: Pos,
    },

    Feed {
        body: u32,
        food: i32,
    },

    Extinguish {
        body: u32,
    },

    Smelt {
        pos: Pos,
    },

    ShortenInvulnerable {
        body: u32,
        ticks: i32,
    },

    Launch {
        kind: &'static str,
        at: [f64; 3],
        motion: [f64; 3],
    },

    Fling {
        pos: Pos,
        block: Name,
    },

    Collect {
        item: u32,
        to: [f64; 3],
    },

    Sacrifice {
        pos: Pos,
        amount: i32,
        is_sacrifice: bool,
    },

    HurtThen {
        body: u32,
        amount: f32,
        cause: &'static str,
        then: Vec<Act>,
    },

    OwnerEffect {
        owner: Owner,
        id: &'static str,
        ticks: i32,
        amplifier: i32,
    },

    Crush {
        from: Pos,
        into: Pos,
        fortune: u8,
        silk: bool,

        netherrack: bool,
        then: Vec<Act>,
    },

    FillTank {
        pos: Pos,
        fluid: Name,
        amount: u32,
    },

    SetAge {
        body: u32,
        age: i32,
    },

    Breed {
        body: u32,
    },

    ClearTarget {
        body: u32,
    },

    Defuse {
        body: u32,
    },

    Freeze {
        pos: Pos,
    },

    Evaporate {
        pos: Pos,
    },

    SetStack {
        body: u32,
        stack: Option<ItemStack>,
    },

    Unbind {
        body: u32,
    },

    Contain {
        pos: Pos,
        ticks: i32,
    },

    Ward {
        pos: Pos,
        veil: bool,
    },

    Meteor {
        at: Pos,
        item: u32,
        focus: Name,
        reagents: Reagents,
        owner: Owner,
        then: Vec<Act>,
    },

    Omega {
        players: Vec<Owner>,
        element: Element,
        ticks: u32,
        enchantability: i32,
        enchantment_level: i32,
        then: Vec<Act>,
    },

    DemonPortal {
        owner: Owner,
        pos: Pos,
        then: Vec<Act>,
    },

    StallOmega {
        owner: Owner,
        players: Vec<Owner>,
        cost: i32,
        ticks: i32,
    },

    Route {
        from: Pos,
        from_side: Direction,
        slot: u32,
        item: ItemStack,
        to: Pos,
        to_side: Direction,
        limit: u32,
    },

    MoveOne {
        from: Pos,
        from_slot: u32,
        to: Pos,
        to_slot: u32,
    },

    Accelerate {
        pos: Pos,
        ticks: i32,
    },

    FillBiome {
        min: Pos,
        max: Pos,
        biome: &'static str,
    },

    Stop {
        pos: Pos,
    },
}

impl Act {
    fn blocks(&self) -> u32 {
        match self {
            Act::Set { .. }
            | Act::Break { .. }
            | Act::Smelt { .. }
            | Act::Fling { .. }
            | Act::Freeze { .. }
            | Act::Evaporate { .. }
            | Act::Contain { .. }
            | Act::BreakSilk { .. }
            | Act::BreakSmelt { .. }
            | Act::Harvest { .. }
            | Act::Place { .. } => 1,
            Act::Swap { .. } => 2,
            Act::SwapThen { then, .. } => 2 + then.iter().map(Act::blocks).sum::<u32>(),
            Act::DemonPortal { then, .. } => 1 + then.iter().map(Act::blocks).sum::<u32>(),
            Act::Crush { then, .. } => 1 + then.iter().map(Act::blocks).sum::<u32>(),
            Act::HurtThen { then, .. } | Act::Meteor { then, .. } | Act::Omega { then, .. } => {
                then.iter().map(Act::blocks).sum()
            }
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub cells: u32,

    pub blocks: u32,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            cells: CELL_BUDGET,
            blocks: BLOCK_BUDGET,
        }
    }
}

impl Budget {
    pub fn spend_cell(&mut self) -> bool {
        take(&mut self.cells, 1)
    }

    pub fn spend_blocks(&mut self, n: u32) -> bool {
        take(&mut self.blocks, n)
    }
}

fn take(pool: &mut u32, n: u32) -> bool {
    match pool.checked_sub(n) {
        Some(left) => {
            *pool = left;
            true
        }
        None => false,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scan {
    pub cells: Vec<(Pos, Cell)>,

    pub next: Option<Pos>,
}

pub struct World<'a> {
    pub view: &'a mut dyn View,

    pub budget: &'a mut Budget,

    pub tick: u64,
    acts: Vec<Act>,
}

impl<'a> World<'a> {
    pub fn new(view: &'a mut dyn View, budget: &'a mut Budget, tick: u64) -> Self {
        Self {
            view,
            budget,
            tick,
            acts: Vec::new(),
        }
    }

    pub fn day_time(&self) -> i64 {
        self.view.day_time()
    }

    pub fn act(&mut self, act: Act) -> bool {
        if !self.budget.spend_blocks(act.blocks()) {
            return false;
        }
        self.acts.push(act);
        true
    }

    pub fn set(&mut self, pos: Pos, id: impl Into<Name>) -> bool {
        self.act(Act::Set { pos, id: id.into() })
    }

    pub fn cells_in(&mut self, min: Pos, max: Pos, cursor: Pos) -> Scan {
        let mut cells = Vec::new();
        let mut at = cursor;
        while inside(at, min, max) {
            if !self.budget.spend_cell() {
                return Scan {
                    cells,
                    next: Some(at),
                };
            }
            if let Some(cell) = self.view.block(at) {
                cells.push((at, cell));
            }
            match advance(at, min, max) {
                Some(next) => at = next,
                None => break,
            }
        }
        Scan { cells, next: None }
    }

    pub fn finish(self) -> Vec<Act> {
        self.acts
    }
}

fn inside(at: Pos, min: Pos, max: Pos) -> bool {
    (0..3).all(|a| min[a] <= at[a] && at[a] <= max[a])
}

fn advance(at: Pos, min: Pos, max: Pos) -> Option<Pos> {
    let [x, y, z] = at;
    if x < max[0] {
        Some([x + 1, y, z])
    } else if z < max[2] {
        Some([min[0], y, z + 1])
    } else if y < max[1] {
        Some([min[0], y + 1, min[2]])
    } else {
        None
    }
}
