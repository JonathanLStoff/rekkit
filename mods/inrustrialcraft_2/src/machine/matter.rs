//! The Mass Fabricator (`TileEntityMatter`) turns EU into UU-matter, and the Electrolyzer
//! (`TileEntityElectrolyzer`) moves EU in and out of the electric block beside it.

use std::ops::Range;

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::energy::{Buffer, Injected};

/// What one tick changed, for the hook.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    /// The active state after the tick.
    pub active: bool,
    /// Whether the active state changed (`setActive` sends an update).
    pub active_changed: bool,
    /// Whether `d()` must run (`needsInvUpdate`).
    pub inventory_changed: bool,
    /// The loop sound to play or stop, when the fabricator's state changed.
    pub sound: Option<Sound>,
}

/// Running state (`state`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    #[default]
    Idle,
    Running,
    RunningScrap,
}

/// The loop sounds: `MassFabLoop.ogg`, and the scrap sound on top of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Stop,
    Loop,
    LoopWithScrap,
}

impl State {
    /// The sound a state starts (`onNetworkUpdate`).
    pub fn sound(self) -> Sound {
        match self {
            Self::Idle => Sound::Stop,
            Self::Running => Sound::Loop,
            Self::RunningScrap => Sound::LoopWithScrap,
        }
    }
}

/// Mass Fabricator: `super(2, 0, 1100000, 512)`.
pub const FABRICATOR_CAPACITY: i32 = 1_100_000;
pub const FABRICATOR_MAX_INPUT: i32 = 512;
/// Never set in the Java: tier 0.
pub const FABRICATOR_TIER: i32 = 0;
/// EU per UU-matter.
pub const UU_COST: i32 = 1_000_000;
/// Scrap below this lets the next amplifier in (`scrap < 1000`).
pub const SCRAP_LIMIT: i32 = 1_000;
/// EU bonus per scrap point used on an input (`5 * bonus`).
pub const SCRAP_EU_BONUS: i32 = 5;
pub const AMPLIFIER_SLOT: usize = 0;
pub const OUTPUT_SLOT: usize = 1;
pub const FABRICATOR_SLOTS: usize = 2;

/// The slots `side` reaches on a Mass Fabricator: down the amplifier, others the output.
pub fn fabricator_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Down => AMPLIFIER_SLOT..OUTPUT_SLOT,
        _ => OUTPUT_SLOT..FABRICATOR_SLOTS,
    }
}

/// The saved state of one Mass Fabricator. Energy lives in the caller's `Buffer`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fabricator {
    /// Scrap stored (`scrap`).
    pub scrap: i32,
    /// Running state (`state`).
    pub state: State,
    /// `getActive()`.
    pub active: bool,
}

/// What the hook does with the fabricator's slots and amplifier table.
pub trait FabricatorWork {
    /// Consumes one amplifier from slot 0 (a container item stays, else count -1) and returns its
    /// scrap value; `None` when slot 0 holds no amplifier.
    fn amplify(&mut self) -> Option<i32>;
    /// Whether slot 1 can take one more UU-matter.
    fn output_room(&self) -> bool;
    /// Puts one UU-matter into slot 1 (a new stack or one more on the stack).
    fn make_matter(&mut self);
}

impl Fabricator {
    /// `TileEntityMatter#g`. `powered` is the redstone state.
    pub fn tick(
        &mut self,
        buffer: &mut Buffer,
        powered: bool,
        work: &mut dyn FabricatorWork,
    ) -> Done {
        let was_state = self.state;
        let was_active = self.active;
        let mut inventory_changed = false;
        if !powered && buffer.energy > 0 {
            self.state = if self.scrap > 0 {
                State::RunningScrap
            } else {
                State::Running
            };
            self.active = true;
            if self.scrap < SCRAP_LIMIT {
                if let Some(value) = work.amplify() {
                    self.scrap += value;
                    inventory_changed = true;
                }
            }
            if buffer.energy >= UU_COST && work.output_room() {
                work.make_matter();
                buffer.energy -= UU_COST;
                inventory_changed = true;
            }
        } else {
            self.state = State::Idle;
            self.active = false;
        }
        let sound = (self.state != was_state).then(|| self.state.sound());
        Done {
            active: self.active,
            active_changed: self.active != was_active,
            inventory_changed,
            sound,
        }
    }

    /// `injectEnergy`: over 512 explodes the machine. Otherwise each EU is worth 6 while scrap
    /// lasts (one scrap point per EU), and what goes past the capacity is returned.
    pub fn inject(&mut self, buffer: &mut Buffer, amount: i32) -> Injected {
        if amount > FABRICATOR_MAX_INPUT {
            return Injected::Explodes;
        }
        let bonus = amount.min(self.scrap);
        self.scrap -= bonus;
        buffer.energy += amount + SCRAP_EU_BONUS * bonus;
        let left = (buffer.energy - FABRICATOR_CAPACITY).max(0);
        buffer.energy = buffer.energy.min(FABRICATOR_CAPACITY);
        Injected::Took { left }
    }

    /// `demandsEnergy()`: nothing while powered, else the room left.
    pub fn demand(buffer: &Buffer, powered: bool) -> i32 {
        if powered {
            0
        } else {
            buffer.demand()
        }
    }

    /// The progress text: `energy / 10000`, capped at 100 percent.
    pub fn percent(buffer: &Buffer) -> i32 {
        (buffer.energy / 10_000).min(100)
    }
}

/// Electrolyzer: `TileEntityElectrolyzer` has no buffer rule of its own; its EU is the caller's
/// `Buffer` (unclamped in the Java, so the capacity is not used).
pub const WATER_SLOT: usize = 0;
pub const ELECTROLYZED_SLOT: usize = 1;
pub const ELECTROLYZER_SLOTS: usize = 2;
/// EU that makes one electrolyzed cell from a water cell (`energy >= 20000`).
pub const ELECTROLYZE_COST: i32 = 20_000;

/// The slots `side` reaches on an Electrolyzer: down the electrolyzed cells, others the water.
pub fn electrolyzer_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Down => ELECTROLYZED_SLOT..ELECTROLYZER_SLOTS,
        _ => WATER_SLOT..ELECTROLYZED_SLOT,
    }
}

/// The electric block the electrolyzer works on (`mfe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Neighbour {
    pub energy: i32,
    pub max_storage: i32,
    pub tier: i32,
}

/// The saved state of one Electrolyzer. Its EU is the caller's `Buffer`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Electrolyzer {
    /// `getActive()`.
    pub active: bool,
}

/// What the hook does with the electrolyzer's slots and the neighbouring block.
pub trait ElectrolyzerWork {
    /// The neighbouring electric block, `None` when there is none. The hook searches every 16
    /// ticks (below, above, -x, +x, -z, +z) and keeps the one it found.
    fn neighbour(&mut self) -> Option<Neighbour>;
    /// Writes back the neighbour's energy after a transfer.
    fn set_neighbour_energy(&mut self, energy: i32);
    /// `canDrain()`: a water cell in slot 0 and room for an electrolyzed cell in slot 1.
    fn can_drain(&self) -> bool;
    /// `canPower()`: an electrolyzed cell in slot 1 and room for a water cell in slot 0.
    fn can_power(&self) -> bool;
    /// The item step of `drain()`: one water cell out, one electrolyzed cell in.
    fn drained(&mut self);
    /// The item step of `power()` at zero energy: one electrolyzed cell out, one water cell in.
    fn powered(&mut self);
}

/// `processRate`: EU per tick by the neighbour's tier. Tiers 0, 1 and 4 and up all get 2.
pub fn process_rate(tier: i32) -> i32 {
    match tier {
        2 => 8,
        3 => 32,
        _ => 2,
    }
}

impl Electrolyzer {
    /// `TileEntityElectrolyzer#g`. Does nothing without a neighbour.
    pub fn tick(&mut self, buffer: &mut Buffer, work: &mut dyn ElectrolyzerWork) -> Done {
        let Some(mut mfe) = work.neighbour() else {
            return Done {
                active: self.active,
                ..Done::default()
            };
        };
        let rate = process_rate(mfe.tier);
        let mut turn_active = false;
        let mut inventory_changed = false;
        if should_drain(mfe) && work.can_drain() {
            mfe.energy -= rate;
            buffer.energy += rate;
            if buffer.energy >= ELECTROLYZE_COST {
                buffer.energy -= ELECTROLYZE_COST;
                work.drained();
                inventory_changed = true;
            }
            turn_active = true;
        }
        if should_power(mfe) && (work.can_power() || buffer.energy > 0) {
            if buffer.energy > 0 {
                let out = rate.min(buffer.energy);
                buffer.energy -= out;
                mfe.energy += out;
            } else {
                buffer.energy += 12_000 + 2_000 * mfe.tier;
                work.powered();
                inventory_changed = true;
            }
            turn_active = true;
        }
        work.set_neighbour_energy(mfe.energy);
        let active_changed = turn_active != self.active;
        if active_changed {
            self.active = turn_active;
            inventory_changed = true;
        }
        Done {
            active: self.active,
            active_changed,
            inventory_changed,
            sound: None,
        }
    }

    /// The gauge: `min(24, energy * 24 / 20000)` when there is energy, else 0.
    pub fn progress_scaled(buffer: &Buffer) -> i32 {
        if buffer.energy > 0 {
            (buffer.energy * 24 / ELECTROLYZE_COST).min(24)
        } else {
            0
        }
    }
}

/// `shouldDrain`: the neighbour is at least 70 percent full (exact, no rounding).
fn should_drain(mfe: Neighbour) -> bool {
    i64::from(mfe.energy) * 10 >= i64::from(mfe.max_storage) * 7
}

/// `shouldPower`: the neighbour is at most 30 percent full (exact, no rounding).
fn should_power(mfe: Neighbour) -> bool {
    i64::from(mfe.energy) * 10 <= i64::from(mfe.max_storage) * 3
}
