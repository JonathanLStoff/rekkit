pub mod anti_gravitational;
pub mod antimatter;
pub mod anvil;
pub mod attractive;
pub mod breaching;
pub mod chemical;
pub mod condensed;
pub mod conflagration;
pub mod contagious;
pub mod decay;
pub mod emp;
pub mod ender;
pub mod endothermic;
pub mod exothermic;
pub mod flying_block;
pub mod fragmentation;
pub mod frost;
pub mod hypersonic;
pub mod incendiary;
pub mod nuclear;
pub mod red_matter;
pub mod rejuvenation;
pub mod repulsive;
pub mod s_mine;
pub mod shrapnel;
pub mod sonic;
pub mod thermobaric;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::explosive::{Kind, Stage, What};

pub type Pos = [i32; 3];

pub type Name = String;

pub const CELL_BUDGET: u32 = 50_000;

pub const BLOCK_BUDGET: u32 = 4_000;

const STEP: f32 = 0.3;

const DECAY: f32 = STEP * 0.75;

const RESISTANCE_OFFSET: f32 = 0.3;

pub trait Ground {
    fn block(&self, pos: Pos) -> Option<Cell>;

    fn random(&mut self) -> f64;

    fn exposure(&self, body: u32) -> f64;

    fn day_time(&self) -> i64 {
        0
    }

    fn open_sky(&self, _pos: Pos) -> bool {
        false
    }

    fn blast_near(&self, _range: f64) -> bool {
        false
    }

    fn height(&self) -> (i32, i32);
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub id: Name,

    pub resistance: f32,

    pub hardness: f32,

    pub solid: bool,

    pub fluid: bool,

    pub air: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Item,

    Missile,

    Flying,

    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: u32,

    pub pos: [f64; 3],

    pub size: [f64; 3],

    pub kind: Name,

    pub class: Class,

    pub creative: bool,

    pub living: bool,
}

impl Body {
    #[must_use]
    pub fn touches(&self, center: [f64; 3], reach: f64) -> bool {
        (0..3).all(|a| {
            let low = if a == 1 { 0.0 } else { self.size[a] / 2.0 };
            let from = self.pos[a] - low;
            from <= center[a] + reach && from + self.size[a] >= center[a] - reach
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Remove {
        pos: Pos,
        drops: f32,
        drop_first: bool,
    },

    Set {
        pos: Pos,
        id: Name,
    },

    Lift {
        pos: Pos,
        motion: [f64; 3],
        spin: [f32; 2],
        gravity: f32,
    },

    Regenerate {
        pos: Pos,
    },

    Light {
        pos: Pos,
    },

    Drain {
        pos: Pos,
    },

    Hurt {
        body: u32,
        amount: i32,
    },

    Struck {
        body: u32,
        amount: i32,
        by: &'static str,
    },

    Ignite {
        body: u32,
        seconds: u32,
    },

    Effect {
        body: u32,
        name: &'static str,
        ticks: i32,
        amplifier: i32,
    },

    ToEnd {
        body: u32,
    },

    Swap {
        body: u32,
        to: &'static str,
    },

    Discard {
        body: u32,
    },

    Spawn {
        kind: &'static str,
        at: [f64; 3],
    },

    Fragment {
        at: [f64; 3],
        motion: [f64; 3],
        anvil: bool,
        burning: bool,
        explosive: bool,
    },

    Explode {
        at: [f64; 3],
        power: f32,
        fire: bool,
    },

    Next {
        what: What,
        at: [f64; 3],
        grenade: bool,
    },

    EndBlasts {
        range: f64,
    },

    Settle {
        centre: [f64; 3],
        radius: f64,
        up: f64,
    },

    Rise {
        body: u32,
        by: f64,
        below: f64,
    },

    EmpMissiles {
        centre: [f64; 3],
        radius: f64,
    },

    EmpBody {
        body: u32,
    },

    SoftFall {
        body: u32,
    },

    Beam {
        at: [f64; 3],
        color: Option<[f32; 3]>,
    },

    DayTime(i64),

    Sound {
        name: &'static str,
        at: [f64; 3],
        volume: f32,
        pitch: f32,
    },

    Push {
        body: u32,
        motion: [f64; 3],
    },

    Detonate {
        body: u32,
    },

    Particles {
        name: &'static str,
        at: [f64; 3],
        motion: [f64; 3],
    },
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Again,

    Done,

    Pause,
}

pub struct World<'a> {
    pub center: [f64; 3],

    pub ground: &'a mut dyn Ground,

    pub bodies: &'a [Body],

    pub acts: &'a mut Vec<Act>,

    pub budget: &'a mut Budget,
}

pub trait Blast {
    fn reach(&self) -> f64 {
        52.0
    }

    fn interval(&self) -> u32 {
        1
    }

    fn start(&mut self, _w: &mut World<'_>) {}

    fn every_tick(&mut self, _w: &mut World<'_>) {}

    fn step(&mut self, w: &mut World<'_>, call: i32) -> Flow;

    fn end(&mut self, _w: &mut World<'_>) {}
}

pub struct Running {
    pub what: What,

    pub source: Source,

    pub center: [f64; 3],

    pub age: u32,

    pub call: i32,

    pub blast: Box<dyn Blast + Send>,

    started: bool,

    wait: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub grenade: bool,

    pub dig: Pos,

    pub reach: i32,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            grenade: false,
            dig: [0, -1, 0],
            reach: emp::RADIUS,
        }
    }
}

const OBSIDIAN: f32 = 1200.0;

#[must_use]
pub fn blast_of(what: What, source: Source) -> Option<Box<dyn Blast + Send>> {
    let kind = match what {
        What::Kind(kind) => kind,
        What::Stage(Stage::Conflagration) => {
            return Some(Box::new(conflagration::Conflagration::new()))
        }
        What::Stage(Stage::Frost) => return Some(Box::new(frost::Frost::new())),
        What::Stage(Stage::EmpWave) => return Some(Box::new(emp::EmpWave::new(source.reach))),
        What::Stage(Stage::EmpSignal) => return Some(Box::new(emp::EmpSignal::new(source.reach))),
        What::Stage(Stage::Decay) => return Some(Box::new(decay::Decay::new(50))),
        What::Stage(Stage::Mutation) => return Some(Box::new(decay::Mutation::new(55))),
    };
    Some(match kind {
        Kind::Condensed => Box::new(condensed::Condensed::new()),
        Kind::Incendiary => Box::new(incendiary::Incendiary::new(source.grenade)),
        Kind::Chemical => Box::new(chemical::Chemical::new(source.grenade)),
        Kind::Repulsive => Box::new(repulsive::Repulsive::new()),
        Kind::Attractive => Box::new(attractive::Attractive::new()),
        Kind::Contagious => Box::new(contagious::Contagious::new(source.grenade)),
        Kind::Breaching => Box::new(breaching::Breaching::new(source.dig, OBSIDIAN)),
        Kind::Sonic => Box::new(sonic::Sonic::new()),
        Kind::Hypersonic => Box::new(hypersonic::Hypersonic::new()),
        Kind::Thermobaric => Box::new(thermobaric::Thermobaric::new()),
        Kind::Ender => Box::new(ender::Ender::new()),
        Kind::Shrapnel => Box::new(shrapnel::Shrapnel::new(source.grenade)),
        Kind::Anvil => Box::new(anvil::Anvil::new(source.grenade)),
        Kind::Fragmentation => Box::new(fragmentation::Fragmentation::new(source.grenade)),
        Kind::Exothermic => Box::new(exothermic::Exothermic::new()),
        Kind::Endothermic => Box::new(endothermic::Endothermic::new(source.grenade)),
        Kind::Nuclear => Box::new(nuclear::Nuclear::new()),

        Kind::Antimatter => Box::new(antimatter::Antimatter::new(false)),
        Kind::RedMatter => Box::new(red_matter::RedMatter::new()),
        Kind::Rejuvenation => Box::new(rejuvenation::Rejuvenation::new()),
        Kind::AntiGravitational => Box::new(anti_gravitational::AntiGravitational::new()),
        Kind::Emp => Box::new(emp::Emp::new()),
        Kind::SMine => Box::new(s_mine::SMine::new()),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedBlast {
    pub what: What,

    pub source: Source,

    pub center: [f64; 3],

    pub age: u32,

    pub call: i32,
}

impl Running {
    #[must_use]
    pub fn new(what: What, source: Source, center: [f64; 3]) -> Option<Self> {
        Self::restore(SavedBlast {
            what,
            source,
            center,
            age: 0,
            call: 0,
        })
    }

    #[must_use]
    pub fn restore(saved: SavedBlast) -> Option<Self> {
        Some(Self {
            blast: blast_of(saved.what, saved.source)?,
            what: saved.what,
            source: saved.source,
            center: saved.center,
            age: saved.age,
            call: saved.call,
            started: saved.age > 0,
            wait: 0,
        })
    }

    #[must_use]
    pub fn saved(&self) -> SavedBlast {
        SavedBlast {
            what: self.what,
            source: self.source,
            center: self.center,
            age: self.age,
            call: self.call,
        }
    }

    pub fn tick(
        &mut self,
        ground: &mut dyn Ground,
        bodies: &[Body],
        acts: &mut Vec<Act>,
        budget: &mut Budget,
    ) -> bool {
        let mut w = World {
            center: self.center,
            ground,
            bodies,
            acts,
            budget,
        };
        if !self.started {
            self.started = true;
            self.blast.start(&mut w);
        }
        self.blast.every_tick(&mut w);
        self.age += 1;
        if self.wait > 0 {
            self.wait -= 1;
            return false;
        }
        let flow = self.blast.step(&mut w, self.call);
        if flow == Flow::Done {
            self.blast.end(&mut w);
        }

        self.center = w.center;
        if flow == Flow::Again {
            self.call += 1;
            self.wait = self.blast.interval().saturating_sub(1);
        }
        flow == Flow::Done
    }
}

pub type Cost = fn(&Cell) -> Option<f32>;

#[must_use]
pub fn usual_cost(cell: &Cell) -> Option<f32> {
    Some((cell.resistance + RESISTANCE_OFFSET) * STEP)
}

#[derive(Debug, Clone)]
pub struct Shell {
    side: usize,

    power: f32,
    cost: Cost,

    next: usize,

    reached: Vec<Pos>,

    left: Option<usize>,

    removed: HashSet<Pos>,
}

impl Shell {
    #[must_use]
    pub fn new(side: usize, power: f32, cost: Cost) -> Self {
        Self {
            side,
            power,
            cost,
            next: 0,
            reached: Vec::new(),
            left: None,
            removed: HashSet::new(),
        }
    }

    #[must_use]
    pub fn reached(&self) -> &[Pos] {
        &self.reached
    }

    pub fn cast(&mut self, w: &mut World<'_>) -> Flow {
        let World {
            center,
            ground,
            budget,
            ..
        } = w;
        let side = self.side;
        while self.next < side.pow(3) {
            let (x, y, z) = (
                self.next / (side * side),
                (self.next / side) % side,
                self.next % side,
            );
            self.next += 1;
            if !is_surface(side, [x, y, z]) {
                continue;
            }
            if budget.cells == 0 {
                self.next -= 1;
                return Flow::Pause;
            }
            let energy = self.power * (0.7 + 0.6 * ground.random() as f32);
            walk(
                &**ground,
                *center,
                direction(side, [x, y, z]),
                energy,
                self.cost,
                &mut budget.cells,
                &mut self.reached,
            );
        }
        Flow::Again
    }

    pub fn sweep(&mut self, w: &mut World<'_>, drop_first: bool) -> Flow {
        let World {
            center,
            ground,
            budget,
            acts,
            ..
        } = w;
        let left = self.left.get_or_insert(self.reached.len());
        while *left > 0 {
            if budget.cells == 0 || budget.blocks == 0 {
                return Flow::Pause;
            }
            *left -= 1;
            budget.cells -= 1;
            let pos = self.reached[*left];
            let Some(cell) = ground.block(pos) else {
                continue;
            };
            particles(&mut **ground, *center, pos, acts);
            if !cell.air && self.removed.insert(pos) {
                budget.blocks -= 1;
                acts.push(Act::Remove {
                    pos,
                    drops: 1.0,
                    drop_first,
                });
            }
        }
        Flow::Again
    }
}

pub fn hurt_bodies(w: &mut World<'_>, radius: f64, power: f64, destroy_items: bool) {
    let radius = radius * 2.0;
    let reach = radius + 1.0;
    let c = w.center;
    let bodies = w.bodies;
    for body in bodies {
        if !body.touches(c, reach) {
            continue;
        }
        match body.class {
            Class::Missile => w.acts.push(Act::Detonate { body: body.id }),
            Class::Flying => {}
            Class::Item if !destroy_items => {}
            _ => {
                let offset = minus(body.pos, c);
                let d = length(offset);
                let distance = d / radius;
                if distance > 1.0 {
                    continue;
                }
                let v = (1.0 - distance) * w.ground.exposure(body.id);
                let amount = ((v * v + v) / 2.0 * 8.0 * power + 1.0) as i32;
                w.acts.push(Act::Hurt {
                    body: body.id,
                    amount,
                });
                if d > 0.0 {
                    w.acts.push(Act::Push {
                        body: body.id,
                        motion: offset.map(|k| k / d * v),
                    });
                }
            }
        }
    }
}

fn walk(
    ground: &dyn Ground,
    centre: [f64; 3],
    dir: [f64; 3],
    mut energy: f32,
    cost: Cost,
    budget: &mut u32,
    reached: &mut Vec<Pos>,
) {
    let step = dir.map(|k| k * f64::from(STEP));
    let mut at = centre;
    while energy > 0.0 {
        *budget = budget.saturating_sub(1);
        let pos = cell_of(at);
        let Some(cell) = ground.block(pos) else {
            return;
        };
        if !cell.air {
            let Some(paid) = cost(&cell) else {
                return;
            };
            energy -= paid;
        }
        if energy > 0.0 {
            reached.push(pos);
        }
        at = [at[0] + step[0], at[1] + step[1], at[2] + step[2]];
        energy -= DECAY;
    }
}

fn particles(ground: &mut dyn Ground, center: [f64; 3], pos: Pos, acts: &mut Vec<Act>) {
    let at = [
        f64::from(pos[0]) + ground.random(),
        f64::from(pos[1]) + ground.random(),
        f64::from(pos[2]) + ground.random(),
    ];
    let d = minus(at, center);
    let len = length(d);
    let speed = 0.5 / (len / 2.0 + 0.1) * (ground.random() * ground.random() + 0.3);
    let motion = d.map(|k| k / len * speed);
    let mid = [
        (at[0] + center[0]) / 2.0,
        (at[1] + center[1]) / 2.0,
        (at[2] + center[2]) / 2.0,
    ];
    acts.push(Act::Particles {
        name: "explode",
        at: mid,
        motion,
    });
    acts.push(Act::Particles {
        name: "smoke",
        at,
        motion,
    });
}

fn direction(side: usize, cell: [usize; 3]) -> [f64; 3] {
    let v = cell.map(|k| k as f64 / (side - 1) as f64 * 2.0 - 1.0);
    let len = length(v);
    v.map(|k| k / len)
}

fn is_surface(side: usize, cell: [usize; 3]) -> bool {
    cell.iter().any(|&k| k == 0 || k == side - 1)
}

fn cell_of(p: [f64; 3]) -> Pos {
    p.map(|k| k.floor() as i32)
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn length(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
