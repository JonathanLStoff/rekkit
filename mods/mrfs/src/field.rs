use std::collections::{HashMap, VecDeque};

pub type Cell = [i32; 3];

pub const BLOCK_COST: u64 = 1;
pub const CREATE_MULT: u64 = 10;
pub const ZAPPER_MULT: u64 = 2;
pub const START_MULT: u64 = 15;
pub const STOP_POWER: u64 = BLOCK_COST;
pub const SWITCH_DELAY: u32 = 40;
pub const UPKEEP_PERIOD: u32 = 20;
pub const BUILD_PER_PASS: usize = 5000;
pub const PASS_TICKS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Camouflage,
    Default,
    Zapper,
    Area,
    Containment,
}

impl FieldKind {
    pub fn cost_factor(self) -> u64 {
        if self == FieldKind::Zapper {
            ZAPPER_MULT
        } else {
            1
        }
    }

    pub fn touch_damage(self, is_player: bool, passes: bool) -> u32 {
        match (self, is_player) {
            (FieldKind::Zapper, false) => 10,
            (_, false) => 0,
            (FieldKind::Zapper, true) => 0,
            (_, true) => {
                if passes {
                    1
                } else {
                    20
                }
            }
        }
    }
}

pub fn create_cost(kind: FieldKind, placed: u64) -> u64 {
    placed
        .saturating_mul(BLOCK_COST)
        .saturating_mul(CREATE_MULT)
        .saturating_mul(kind.cost_factor())
}

pub fn upkeep_cost(kind: FieldKind, existing: u64) -> u64 {
    existing
        .saturating_mul(BLOCK_COST)
        .saturating_mul(kind.cost_factor())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Start,
    Upkeep(u64),
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projector {
    pub kind: FieldKind,
    pub planned: u64,
    pub switch_on: bool,
    pub has_shape: bool,
    pub has_source: bool,
    pub burnout: bool,
    pub active: bool,
    delay: u32,
    off: u32,
    pulse: u32,
}

impl Projector {
    pub fn new(kind: FieldKind) -> Self {
        Projector {
            kind,
            planned: 0,
            switch_on: false,
            has_shape: false,
            has_source: false,
            burnout: false,
            active: false,
            delay: 0,
            off: 0,
            pulse: 0,
        }
    }

    pub fn start_need(&self) -> u64 {
        self.planned
            .saturating_mul(BLOCK_COST)
            .saturating_mul(START_MULT)
            .saturating_mul(self.kind.cost_factor())
    }

    pub fn burn_out(&mut self) {
        self.burnout = true;
    }

    pub fn repair(&mut self) {
        self.burnout = false;
    }

    pub fn tick(&mut self, link_power: u64, existing: u64) -> Action {
        let ready = self.switch_on && self.has_shape && self.has_source && !self.burnout;
        self.delay = if ready {
            self.delay.saturating_add(1)
        } else {
            0
        };
        self.off = if self.switch_on {
            0
        } else {
            self.off.saturating_add(1)
        };
        let stop = (!self.switch_on && self.off >= SWITCH_DELAY)
            || !self.has_shape
            || !self.has_source
            || self.burnout
            || link_power <= STOP_POWER;
        if self.active {
            if stop {
                self.active = false;
                self.delay = 0;
                return Action::Stop;
            }
            self.pulse += 1;
            if self.pulse >= UPKEEP_PERIOD {
                self.pulse = 0;
                return Action::Upkeep(upkeep_cost(self.kind, existing));
            }
            return Action::Idle;
        }
        if self.switch_on
            && self.delay >= SWITCH_DELAY
            && self.has_shape
            && self.has_source
            && !self.burnout
            && link_power > self.start_need()
        {
            self.active = true;
            self.delay = 0;
            self.pulse = 0;
            return Action::Start;
        }
        Action::Idle
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queue {
    pending: VecDeque<Cell>,
    per_tick: usize,
}

impl Queue {
    pub fn new(per_tick: usize) -> Self {
        Queue {
            pending: VecDeque::new(),
            per_tick,
        }
    }

    pub fn standard() -> Self {
        Self::new(BUILD_PER_PASS / PASS_TICKS)
    }

    pub fn push(&mut self, cell: Cell) {
        self.pending.push_back(cell);
    }

    pub fn take_tick(&mut self) -> Vec<Cell> {
        let n = self.per_tick.min(self.pending.len());
        self.pending.drain(..n).collect()
    }

    pub fn clear(&mut self) -> Vec<Cell> {
        self.pending.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Jammer {
    pub center: Cell,
    pub range: u32,
    pub source: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    Owned,
    Shared,
    Held,
    Jammed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Holder {
    projector: u64,
    source: u64,
    fused: bool,
}

#[derive(Debug, Default)]
pub struct Ownership {
    claims: HashMap<Cell, Vec<Holder>>,
    jammers: Vec<Jammer>,
}

fn chebyshev(a: Cell, b: Cell) -> u32 {
    (0..3).fold(0u32, |m, i| m.max(a[i].abs_diff(b[i])))
}

impl Ownership {
    pub fn add_jammer(&mut self, jammer: Jammer) {
        self.jammers.push(jammer);
    }

    pub fn remove_jammer(&mut self, center: Cell) {
        self.jammers.retain(|j| j.center != center);
    }

    pub fn owner(&self, cell: Cell) -> Option<u64> {
        self.claims
            .get(&cell)
            .and_then(|list| list.first())
            .map(|h| h.projector)
    }

    pub fn jammed(&self, cell: Cell, source: u64) -> bool {
        self.jammers
            .iter()
            .any(|j| j.source != source && chebyshev(j.center, cell) <= j.range)
    }

    pub fn claim(&mut self, cell: Cell, projector: u64, source: u64, fused: bool) -> Claim {
        if self.jammed(cell, source) {
            return Claim::Jammed;
        }
        let list = self.claims.entry(cell).or_default();
        if let Some(pos) = list.iter().position(|h| h.projector == projector) {
            return if pos == 0 { Claim::Owned } else { Claim::Held };
        }
        let shared = fused && list.iter().any(|h| h.fused && h.source == source);
        let outcome = if shared {
            Claim::Shared
        } else if list.is_empty() {
            Claim::Owned
        } else {
            Claim::Held
        };
        list.push(Holder {
            projector,
            source,
            fused,
        });
        outcome
    }

    pub fn release(&mut self, projector: u64) -> Vec<(Cell, u64)> {
        let mut handed = Vec::new();
        self.claims.retain(|cell, list| {
            let was_first = list.first().is_some_and(|h| h.projector == projector);
            list.retain(|h| h.projector != projector);
            if was_first {
                if let Some(next) = list.first() {
                    handed.push((*cell, next.projector));
                }
            }
            !list.is_empty()
        });
        handed
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CellFlags {
    pub air: bool,
    pub replaceable: bool,
    pub liquid: bool,
    pub unbreakable: bool,
    pub container: bool,
    pub block_entity: bool,
    pub protected: bool,
    pub breaker: bool,
}

pub fn may_replace(flags: CellFlags) -> bool {
    let free = flags.air || flags.replaceable || flags.liquid || flags.breaker;
    free && !(flags.unbreakable || flags.container || flags.block_entity || flags.protected)
}
