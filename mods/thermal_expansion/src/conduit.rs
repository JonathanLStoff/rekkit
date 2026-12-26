//! Energy and liquid conduit rules: joints, grids, transfer and drawing levels. No engine types.
//! Conduits lose nothing: no transfer loss, no loss over distance, nothing dropped on split or join.

use std::collections::{BTreeMap, HashMap};

use rekkit_core::energy::RfBuffer;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::grid::{BlockPos, UnionFind};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

/// 500 MJ per node (`PowerProviderGrid#setMaxEnergyStored`, `maxNodeStorage`) at 10 RF per MJ (`convert_energy`).
pub const NODE_STORAGE_RF: u64 = 5_000;
/// Light of every energy conduit (`TileConduitEnergy#getLightValue`); it has no fill level.
pub const ENERGY_LIGHT_LEVEL: u8 = 7;
/// `GridLiquid#setLiquidData`: a fluid with no usable viscosity runs at 100.
const DEFAULT_THROUGHPUT: u32 = 100;
/// `GridLiquid#setLiquidData`: viscosity is clamped to 200.
const MAX_THROUGHPUT: u32 = 200;
/// `GridLiquid#setLiquidData`: `liquidPerConduit = 5 * viscosity`.
const LIQUID_PER_CONDUIT: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConduitKind {
    Energy,
    Liquid,
}

/// `TileConduitRoot.SideInfo`: NONE, CONDUIT (linked conduit), OTHER (machine).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SideState {
    Closed,
    Linked,
    Machine,
}

/// `TileConduitRoot.ModeInfo`: only a node (a conduit with a machine side) has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeMode {
    Output,
    Input,
}

/// One conduit block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Joint {
    pub kind: ConduitKind,
    pub sides: [SideState; 6],
    pub mode: NodeMode,
}

impl Joint {
    pub fn new(kind: ConduitKind) -> Self {
        Self {
            kind,
            sides: [SideState::Closed; 6],
            mode: NodeMode::Output,
        }
    }

    pub fn side(&self, dir: Direction) -> SideState {
        self.sides[dir as usize]
    }

    pub fn set_side(&mut self, dir: Direction, state: SideState) {
        self.sides[dir as usize] = state;
    }

    pub fn is_node(&self) -> bool {
        self.sides.contains(&SideState::Machine)
    }

    /// Wrench on a side: links a closed side (`TileConduitRoot#wrenchAction`). The caller checks
    /// the neighbour. Returns false when nothing changed, so the wrench flips the node's mode instead.
    pub fn cycle_side(&mut self, dir: Direction) -> bool {
        let side = &mut self.sides[dir as usize];
        if *side == SideState::Closed {
            *side = SideState::Linked;
            true
        } else {
            false
        }
    }

    /// Wrench on the core of a node (`TileConduitRoot#changeMode`). Call only when `is_node`.
    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            NodeMode::Output => NodeMode::Input,
            NodeMode::Input => NodeMode::Output,
        };
    }
}

/// Connected conduits as lists of block positions (sorted, one list per grid). Two neighbours
/// join when both ends are linked and both are the same kind.
pub fn components(joints: &HashMap<BlockPos, Joint>) -> Vec<Vec<BlockPos>> {
    let mut positions: Vec<BlockPos> = joints.keys().copied().collect();
    positions.sort();
    let mut sets = UnionFind::new(positions.len());
    for (i, &pos) in positions.iter().enumerate() {
        let Some(joint) = joints.get(&pos) else {
            continue;
        };
        for dir in Direction::ALL {
            let Some(theirs) = joints.get(&pos.offset(dir)) else {
                continue;
            };
            let linked = joint.side(dir) == SideState::Linked
                && theirs.side(dir.opposite()) == SideState::Linked
                && joint.kind == theirs.kind;
            if linked {
                let j = positions.partition_point(|p| *p < pos.offset(dir));
                sets.union(i, j);
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<BlockPos>> = BTreeMap::new();
    for (i, &pos) in positions.iter().enumerate() {
        groups.entry(sets.find(i)).or_default().push(pos);
    }
    groups.into_values().collect()
}

/// Divides `total` among pieces by conduit count (`GridLiquid#getSharedAmount`): each conduit gets
/// `total / all`, and the first piece also takes the remainder, so nothing is lost or created.
pub fn divide_by_conduits(total: u64, counts: &[u32]) -> Vec<u64> {
    let all: u64 = counts.iter().map(|&c| u64::from(c)).sum();
    let base = total.checked_div(all).unwrap_or(0);
    let mut out: Vec<u64> = counts.iter().map(|&c| base * u64::from(c)).collect();
    let given: u64 = out.iter().sum();
    if let Some(first) = out.first_mut() {
        *first += total - given;
    }
    out
}

fn energy_capacity(nodes: u32) -> u64 {
    u64::from(nodes).saturating_mul(NODE_STORAGE_RF)
}

/// Energy grid: stored RF lives on the grid and its size follows the nodes, as in the original.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnergyGrid {
    pub conduits: u32,
    pub nodes: u32,
    pub buffer: RfBuffer,
}

impl EnergyGrid {
    pub fn new(conduits: u32, nodes: u32) -> Self {
        Self {
            conduits,
            nodes,
            buffer: RfBuffer::new(energy_capacity(nodes), u64::MAX, u64::MAX),
        }
    }

    /// A node changed. Energy above the new size stays in the grid, so nothing is lost.
    pub fn set_nodes(&mut self, nodes: u32) {
        self.nodes = nodes;
        self.buffer.capacity_rf = energy_capacity(nodes);
    }

    pub fn receive(&mut self, rf: u64, simulate: bool) -> u64 {
        self.buffer.receive(rf, simulate)
    }

    /// Even split of what is stored: each want gets at most `stored / wants.len()`.
    /// Never gives out more than is stored; the caller puts back what a consumer refuses.
    pub fn share(&mut self, wants: &[u64]) -> Vec<u64> {
        let n = wants.len() as u64;
        if n == 0 {
            return Vec::new();
        }
        let per = self.buffer.stored_rf / n;
        wants
            .iter()
            .map(|&w| self.buffer.extract(w.min(per), false))
            .collect()
    }

    pub fn join(&mut self, other: EnergyGrid) {
        let nodes = self.nodes.saturating_add(other.nodes);
        self.conduits = self.conduits.saturating_add(other.conduits);
        self.set_nodes(nodes);
        self.buffer.stored_rf = self.buffer.stored_rf.saturating_add(other.buffer.stored_rf);
    }
}

/// Splits an energy grid into pieces given as `(conduits, nodes)`.
pub fn split_energy(grid: &EnergyGrid, pieces: &[(u32, u32)]) -> Vec<EnergyGrid> {
    let counts: Vec<u32> = pieces.iter().map(|p| p.0).collect();
    let amounts = divide_by_conduits(grid.buffer.stored_rf, &counts);
    pieces
        .iter()
        .zip(amounts)
        .map(|(&(conduits, nodes), stored)| {
            let mut piece = EnergyGrid::new(conduits, nodes);
            piece.buffer.stored_rf = stored;
            piece
        })
        .collect()
}

/// Maps the viscosity of a fluid to its throughput (`GridLiquid#setLiquidData`).
pub fn throughput_for_viscosity(viscosity: i32) -> u32 {
    if viscosity <= 0 {
        DEFAULT_THROUGHPUT
    } else {
        u32::try_from(viscosity)
            .unwrap_or(MAX_THROUGHPUT)
            .min(MAX_THROUGHPUT)
    }
}

fn liquid_capacity(conduits: u32, throughput: u32) -> u32 {
    conduits
        .saturating_mul(LIQUID_PER_CONDUIT)
        .saturating_mul(throughput)
}

/// Liquid grid: one fluid, capacity = conduits x 5 x the fluid's throughput.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiquidGrid {
    pub conduits: u32,
    pub throughput: u32,
    pub tank: FluidTank,
}

impl LiquidGrid {
    pub fn new(conduits: u32) -> Self {
        Self::with_throughput(conduits, DEFAULT_THROUGHPUT)
    }

    fn with_throughput(conduits: u32, throughput: u32) -> Self {
        Self {
            conduits,
            throughput,
            tank: FluidTank::new(liquid_capacity(conduits, throughput)),
        }
    }

    /// Fill with a fluid of the given viscosity. The first fluid sets the throughput and capacity;
    /// a different fluid is refused by `FluidTank::fill`.
    pub fn fill(&mut self, fluid: FluidStack, viscosity: i32, simulate: bool) -> u32 {
        if self.tank.contents.is_none() {
            let throughput = throughput_for_viscosity(viscosity);
            let capacity = liquid_capacity(self.conduits, throughput);
            let accepted = fluid.amount_mb.min(capacity);
            if !simulate && accepted > 0 {
                self.throughput = throughput;
                self.tank.capacity_mb = capacity;
                self.tank.contents = Some(FluidStack::new(fluid.fluid_id, accepted));
            }
            return accepted;
        }
        self.tank.fill(fluid, !simulate)
    }

    pub fn drain(&mut self, max_mb: u32, simulate: bool) -> Option<FluidStack> {
        self.tank.drain(max_mb, !simulate)
    }

    /// Throughput for the current level (`GridLiquid#getLiquidThroughput`): full at 3/4 or more,
    /// half at 1/4 or less, linear in between. Zero when the tank is empty.
    pub fn effective_throughput(&self) -> u32 {
        if self.tank.contents.is_none() {
            return 0;
        }
        let amount = u64::from(self.tank.amount_mb());
        let cap = u64::from(self.tank.capacity_mb);
        let full = u64::from(self.throughput);
        let half = full / 2;
        let value = if amount >= cap * 3 / 4 {
            full
        } else if amount <= cap / 4 {
            half
        } else {
            half + half * (amount - cap / 4) / (cap / 2).max(1)
        };
        u32::try_from(value).unwrap_or(u32::MAX)
    }

    /// How much a machine may push into this grid (`TileConduitLiquid#extractLiquid`): free space,
    /// capped by the raw throughput (not the level-dependent one).
    pub fn pull_limit(&self) -> u32 {
        self.tank
            .capacity_mb
            .saturating_sub(self.tank.amount_mb())
            .min(self.throughput)
    }

    /// Splits the fluid across the output consumers. Each gets `min(want, amount / n, throughput)`.
    /// When that share is 0 for all, the rest goes out in order, capped by throughput.
    /// Never gives out more than is stored; the caller puts back what a consumer refuses.
    pub fn share(&mut self, wants: &[u32]) -> Vec<u32> {
        let n = wants.len();
        let mut out = vec![0u32; n];
        if n == 0 {
            return out;
        }
        let amount = self.tank.amount_mb();
        let rate = self.effective_throughput();
        let even = (amount / u32::try_from(n).unwrap_or(u32::MAX)).min(rate);
        for (o, &w) in out.iter_mut().zip(wants) {
            *o = w.min(even);
        }
        let mut left = amount.saturating_sub(out.iter().fold(0u32, |a, &b| a.saturating_add(b)));
        if even == 0 {
            for (o, &w) in out.iter_mut().zip(wants) {
                let give = w.min(left).min(rate);
                *o = o.saturating_add(give);
                left -= give;
            }
        }
        let total = out.iter().fold(0u32, |a, &b| a.saturating_add(b));
        if total > 0 {
            self.tank.drain(total, true);
        }
        out
    }

    /// Level for drawing, 0 (empty) to 6 (full), with the original's hysteresis: `previous` widens
    /// the band it is in (`GridLiquid#updateRender`). Bands are (lowest, narrow top, wide top) in 1/100 %.
    pub fn render_level(&self, previous: u8) -> u8 {
        const BANDS: [(u64, u64, u64); 5] = [
            (0, 500, 700),
            (500, 2_000, 2_500),
            (2_000, 4_000, 4_500),
            (4_000, 6_000, 6_500),
            (6_000, 8_000, 8_500),
        ];
        let amount = u64::from(self.tank.amount_mb());
        let cap = u64::from(self.tank.capacity_mb);
        if amount == 0 || cap == 0 {
            return 0;
        }
        let pct = 10_000 * amount / cap;
        for (i, &(lo, narrow, wide)) in BANDS.iter().enumerate() {
            let level = i as u8 + 1;
            let hi = if previous == level + 1 { narrow } else { wide };
            if pct >= lo && pct <= hi {
                return level;
            }
        }
        6
    }

    /// Joins another grid. Two different fluids refuse: the other grid is handed back, nothing is lost.
    pub fn join(&mut self, other: LiquidGrid) -> Result<(), LiquidGrid> {
        if let (Some(a), Some(b)) = (self.tank.fluid_id(), other.tank.fluid_id()) {
            if a != b {
                return Err(other);
            }
        }
        if self.tank.contents.is_none() {
            self.throughput = other.throughput;
        }
        let id = self
            .tank
            .fluid_id()
            .or(other.tank.fluid_id())
            .map(str::to_owned);
        let amount = self.tank.amount_mb().saturating_add(other.tank.amount_mb());
        self.conduits = self.conduits.saturating_add(other.conduits);
        self.tank.capacity_mb = liquid_capacity(self.conduits, self.throughput);
        self.tank.contents = id
            .filter(|_| amount > 0)
            .map(|id| FluidStack::new(id, amount));
        Ok(())
    }
}

/// Splits a liquid grid into pieces given as conduit counts.
pub fn split_liquid(grid: &LiquidGrid, conduit_counts: &[u32]) -> Vec<LiquidGrid> {
    let total = u64::from(grid.tank.amount_mb());
    let amounts = divide_by_conduits(total, conduit_counts);
    let id = grid.tank.fluid_id().map(str::to_owned);
    conduit_counts
        .iter()
        .zip(amounts)
        .map(|(&conduits, amount)| {
            let mut piece = LiquidGrid::with_throughput(conduits, grid.throughput);
            let amount = u32::try_from(amount).unwrap_or(u32::MAX);
            piece.tank.contents = id
                .clone()
                .filter(|_| amount > 0)
                .map(|id| FluidStack::new(id, amount));
            piece
        })
        .collect()
}
