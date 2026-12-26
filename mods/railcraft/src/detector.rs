//! Railcraft's cart detectors: which carts each detector sees, and the redstone it gives for them.

use crate::signal::POWER;
use serde::{Deserialize, Serialize};

/// Every detector. `Advanced` to `Villager` are the subtypes with a filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detector {
    Any,
    Empty,
    Mob,
    Powered,
    Player,
    Explosive,
    Energy,
    Age,
    Advanced,
    Train,
    Locomotive,
    Tank,
    Item,
    Animal,
    Sheep,
    Villager,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Animal {
    Chicken,
    Cow,
    Pig,
    Sheep,
    Mooshroom,
    Wolf,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RiderKind {
    Player,
    /// A hostile mob.
    Hostile,
    Animal(Animal),
    Sheep {
        wool: u8,
        sheared: bool,
    },
    /// A villager and its profession.
    Villager(u8),
    Other,
}

/// A rider of a cart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rider {
    pub kind: RiderKind,
    /// Whether it has a baby stage.
    pub ageable: bool,
    pub baby: bool,
}

/// A cart's inventory: its stacks as `(item id, count)`, and its slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Items {
    pub stacks: Vec<(String, u32)>,
    /// Slots holding anything.
    pub used: u32,
    /// The inventory's size. A cart with none (0) has no items to test.
    pub slots: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tank {
    pub liquid: Option<String>,
    pub amount: u32,
    pub capacity: u32,
}

/// What the engine can tell of a cart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CartSeen {
    /// The item that is this cart, by id (`getCartItem`); None when it has none.
    pub cart_item: Option<String>,
    /// Whether a rider can sit in it.
    pub rideable: bool,
    pub riders: Vec<Rider>,
    /// None for a cart with no inventory.
    pub items: Option<Items>,
    /// None for a cart that is not a tank cart.
    pub tank: Option<Tank>,
    /// The primary and secondary colour of a locomotive.
    pub locomotive: Option<[u8; 2]>,
    pub powered: bool,
    pub explosive: bool,
    /// Carries energy.
    pub energy: bool,
    pub name: Option<String>,
    /// Carts in its train, 1 when it is alone.
    pub train: u32,
}

/// How a count is compared: the item detector's filter mode, or a filter slot's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Count {
    AtLeast,
    AtMost,
    Exactly,
}

/// A filter stack: an item and the count the filter holds of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: String,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemMode {
    Empty,
    Full,
    #[default]
    Anything,
    Filtered,
    NotEmpty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TankState {
    Void,
    Empty,
    NotEmpty,
    Full,
    Quarter,
    Half,
    Most,
    LessThanQuarter,
    LessThanHalf,
    LessThanMost,
    LessThanFull,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Villagers {
    /// Any villager rides.
    Any,
    /// No villager rides.
    None,
    /// A villager of another profession rides.
    Not(u8),
    /// A villager of this profession rides.
    Equals(u8),
}

/// The animal detector's seven flags (`TileDetectorAnimal`): which kinds count. All on when placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animals {
    pub chicken: bool,
    pub cow: bool,
    pub pig: bool,
    pub sheep: bool,
    pub mooshroom: bool,
    pub wolf: bool,
    pub other: bool,
}

impl Default for Animals {
    fn default() -> Self {
        Animals {
            chicken: true,
            cow: true,
            pig: true,
            sheep: true,
            mooshroom: true,
            wolf: true,
            other: true,
        }
    }
}

impl Animals {
    pub fn wants(&self, animal: Animal) -> bool {
        match animal {
            Animal::Chicken => self.chicken,
            Animal::Cow => self.cow,
            Animal::Pig => self.pig,
            Animal::Sheep => self.sheep,
            Animal::Mooshroom => self.mooshroom,
            Animal::Wolf => self.wolf,
            Animal::Other => self.other,
        }
    }
}

/// The setting of a detector subtype. A detector given a filter of another kind sees nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Filter {
    #[default]
    None,
    /// Nine cart item slots: a cart matches a set slot when its cart item is that item.
    Advanced(Vec<Option<String>>),
    /// The least number of carts in a train.
    Train(u32),
    /// Each colour slot: None matches any.
    Locomotive([Option<u8>; 2]),
    /// The liquid (None: any) and the level it must meet.
    Tank {
        liquid: Option<String>,
        state: TankState,
    },
    /// The mode, how the filter's counts compare with the cart's, and the filter's stacks.
    Item {
        mode: ItemMode,
        count: Count,
        slots: Vec<Option<ItemStack>>,
    },
    Animal(Animals),
    /// The wool colour; None matches any.
    Sheep(Option<u8>),
    Villager(Villagers),
}

/// Ticks between tests: the train detector tests every 4 ticks, the rest every tick.
pub fn interval(kind: Detector) -> u32 {
    match kind {
        Detector::Train => 4,
        _ => 0,
    }
}

/// The redstone one cart gives: `POWER` when the detector sees it, else 0.
pub fn sees(kind: Detector, cart: &CartSeen, filter: &Filter) -> u8 {
    if holds(kind, cart, filter) {
        POWER
    } else {
        0
    }
}

/// The redstone a detector gives for the carts in its reach: `POWER` when it sees any of them.
pub fn strength(kind: Detector, carts: &[CartSeen], filter: &Filter) -> u8 {
    carts
        .iter()
        .map(|c| sees(kind, c, filter))
        .max()
        .unwrap_or(0)
}

fn animal_of(kind: &RiderKind) -> Option<Animal> {
    match kind {
        RiderKind::Animal(a) => Some(*a),
        RiderKind::Sheep { .. } => Some(Animal::Sheep),
        _ => None,
    }
}

fn holds(kind: Detector, cart: &CartSeen, filter: &Filter) -> bool {
    let riders = || cart.riders.iter();
    match (kind, filter) {
        (Detector::Any, _) => true,
        (Detector::Empty, _) => cart.rideable && cart.riders.is_empty(),
        (Detector::Mob, _) => riders().any(|r| r.kind == RiderKind::Hostile),
        (Detector::Powered, _) => cart.powered,
        (Detector::Player, _) => riders().any(|r| r.kind == RiderKind::Player),
        (Detector::Explosive, _) => cart.explosive,
        (Detector::Energy, _) => cart.energy,
        // A rider that is ageable and a baby does not count; any other rider does.
        (Detector::Age, _) => riders().any(|r| !(r.ageable && r.baby)),
        (Detector::Advanced, Filter::Advanced(slots)) => slots
            .iter()
            .flatten()
            .any(|item| cart.cart_item.as_ref() == Some(item)),
        (Detector::Train, Filter::Train(size)) => cart.train >= *size,
        (Detector::Locomotive, Filter::Locomotive(want)) => cart
            .locomotive
            .is_some_and(|have| want.iter().zip(have).all(|(w, h)| w.is_none_or(|w| w == h))),
        (Detector::Tank, Filter::Tank { liquid, state }) => cart.tank.as_ref().is_some_and(|t| {
            liquid.as_ref().is_none_or(|l| t.liquid.as_ref() == Some(l)) && tank_state(*state, t)
        }),
        (Detector::Item, Filter::Item { mode, count, slots }) => cart
            .items
            .as_ref()
            .is_some_and(|items| items.slots > 0 && item_mode(*mode, *count, slots, items)),
        (Detector::Animal, Filter::Animal(on)) => {
            riders().any(|r| animal_of(&r.kind).is_some_and(|animal| on.wants(animal)))
        }
        (Detector::Sheep, Filter::Sheep(colour)) => riders().any(|r| {
            matches!(
                r.kind,
                RiderKind::Sheep { wool, sheared: false } if colour.is_none_or(|c| c == wool)
            ) && !r.baby
        }),
        (Detector::Villager, Filter::Villager(mode)) => {
            let professions: Vec<u8> = riders()
                .filter_map(|r| match r.kind {
                    RiderKind::Villager(p) => Some(p),
                    _ => None,
                })
                .collect();
            match mode {
                Villagers::Any => !professions.is_empty(),
                Villagers::None => professions.is_empty(),
                Villagers::Not(p) => professions.iter().any(|&q| q != *p),
                Villagers::Equals(p) => professions.contains(p),
            }
        }
        _ => false,
    }
}

fn tank_state(state: TankState, t: &Tank) -> bool {
    let level = if t.capacity == 0 {
        0.0
    } else {
        t.amount as f32 / t.capacity as f32
    };
    match state {
        TankState::Void => true,
        TankState::Empty => t.amount == 0,
        TankState::NotEmpty => t.amount > 0,
        TankState::Full => t.amount >= t.capacity,
        TankState::Quarter => level >= 0.25,
        TankState::Half => level >= 0.5,
        TankState::Most => level >= 0.75,
        TankState::LessThanQuarter => level < 0.25,
        TankState::LessThanHalf => level < 0.5,
        TankState::LessThanMost => level < 0.75,
        TankState::LessThanFull => t.amount < t.capacity,
    }
}

/// `TileDetectorItem#testForCarts` for one cart with an inventory. Empty, Full and NotEmpty look at the
/// cart alone. Filtered compares, for each set filter slot, the cart's count of that item with the filter's
/// total of it, by `count`. A filter with no set slots matches any cart.
fn item_mode(mode: ItemMode, count: Count, slots: &[Option<ItemStack>], items: &Items) -> bool {
    match mode {
        ItemMode::Empty => items.used == 0,
        ItemMode::Full => items.used >= items.slots,
        ItemMode::Anything => true,
        ItemMode::NotEmpty => items.used > 0,
        ItemMode::Filtered => slots.iter().flatten().all(|f| {
            let wanted: u32 = slots
                .iter()
                .flatten()
                .filter(|s| s.item == f.item)
                .map(|s| s.count)
                .sum();
            let have: u32 = items
                .stacks
                .iter()
                .filter(|(id, _)| *id == f.item)
                .map(|(_, c)| c)
                .sum();
            match count {
                Count::AtLeast => have >= wanted,
                Count::AtMost => have <= wanted,
                Count::Exactly => have == wanted,
            }
        }),
    }
}
