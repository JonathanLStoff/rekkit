use crate::aspect;
use crate::trees::Dice;
use serde::{Deserialize, Serialize};

pub const JAR_CAP: i32 = 64;
pub const ALEMBIC_CAP: i32 = 32;
pub const BUFFER_CAP: i32 = 8;
pub const TUBE_VENT_TICKS: i32 = 40;
pub const CENTRIFUGE_SUCTION: i32 = 32;
pub const CENTRIFUGE_TIME: i32 = 39;
pub const CRYSTAL_TIME: i32 = 200;
pub const CRYSTAL_PULL_MAX: i32 = 20;
pub const FILTERED_MIN: i32 = 64;
pub const PLAIN_MIN: i32 = 32;
pub const BUFFER_BASE_SUCTION: i32 = 32;
pub const BUFFER_BELLOWS_STEP: i32 = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    pub suction_aspect: Option<String>,
    pub suction: i32,
    pub minimum: i32,
    pub aspect: Option<String>,
    pub amount: i32,
    pub output: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Jar {
    pub aspect: Option<String>,
    pub amount: i32,
    pub filter: Option<String>,
    pub void: bool,
}

impl Jar {
    pub fn accepts(&self, aspect: &str) -> bool {
        self.filter.as_deref().is_none_or(|f| f == aspect)
            && self.aspect.as_deref().is_none_or(|h| h == aspect)
            && self.amount < JAR_CAP
    }

    pub fn add(&mut self, aspect: &str, n: i32) -> i32 {
        if n <= 0 || !self.accepts(aspect) {
            return n.max(0);
        }
        let moved = n.min(JAR_CAP - self.amount);
        self.amount += moved;
        self.aspect = Some(aspect.to_owned());
        let rest = n - moved;
        if self.void {
            0
        } else {
            rest
        }
    }

    pub fn take(&mut self, aspect: &str, n: i32) -> i32 {
        take_from(&mut self.aspect, &mut self.amount, aspect, n)
    }

    pub fn offer(&self) -> Offer {
        let filtered = self.filter.is_some();
        let base = if filtered { FILTERED_MIN } else { PLAIN_MIN };
        Offer {
            suction_aspect: self.filter.clone().or_else(|| self.aspect.clone()),
            suction: if self.amount >= JAR_CAP { 0 } else { base },
            minimum: base,
            aspect: self.aspect.clone(),
            amount: self.amount,
            output: true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alembic {
    pub aspect: Option<String>,
    pub amount: i32,
    pub filter: Option<String>,
}

impl Alembic {
    pub fn wants(&self, aspect: &str) -> bool {
        self.filter.as_deref().is_none_or(|f| f == aspect)
            && (self.amount == 0
                || (self.amount < ALEMBIC_CAP && self.aspect.as_deref() == Some(aspect)))
    }

    pub fn add(&mut self, aspect: &str, n: i32) -> i32 {
        if n <= 0 || !self.wants(aspect) {
            return n.max(0);
        }
        let moved = n.min(ALEMBIC_CAP - self.amount);
        self.amount += moved;
        self.aspect = Some(aspect.to_owned());
        n - moved
    }

    pub fn take(&mut self, aspect: &str, n: i32) -> i32 {
        take_from(&mut self.aspect, &mut self.amount, aspect, n)
    }
}

fn take_from(held: &mut Option<String>, amount: &mut i32, aspect: &str, n: i32) -> i32 {
    if held.as_deref() != Some(aspect) || *amount <= 0 || n <= 0 {
        return 0;
    }
    let taken = n.min(*amount);
    *amount -= taken;
    if *amount == 0 {
        *held = None;
    }
    taken
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Tube,
    Valve { open: bool },
    Filter { aspect: Option<String> },
    Restrict,
    Oneway,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tube {
    pub kind: Kind,
    pub facing: usize,
    pub aspect: Option<String>,
    pub amount: i32,
    pub suction_aspect: Option<String>,
    pub suction: i32,
    pub venting: i32,
    pub count: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    pub side: usize,
    pub aspect: String,
}

impl Tube {
    pub fn new(kind: Kind, facing: usize) -> Self {
        Self {
            kind,
            facing,
            aspect: None,
            amount: 0,
            suction_aspect: None,
            suction: 0,
            venting: 0,
            count: 0,
        }
    }

    pub fn offer(&self) -> Offer {
        let closed = matches!(self.kind, Kind::Valve { open: false });
        Offer {
            suction_aspect: self.suction_aspect.clone(),
            suction: if closed { 0 } else { self.suction },
            minimum: 0,
            aspect: self.aspect.clone(),
            amount: self.amount,
            output: !closed,
        }
    }

    pub fn add(&mut self, aspect: &str) -> bool {
        if self.amount > 0 {
            return false;
        }
        self.aspect = Some(aspect.to_owned());
        self.amount = 1;
        true
    }

    pub fn take(&mut self, aspect: &str) -> bool {
        take_from(&mut self.aspect, &mut self.amount, aspect, 1) == 1
    }

    fn filter(&self) -> Option<&str> {
        match &self.kind {
            Kind::Filter { aspect } => aspect.as_deref(),
            _ => None,
        }
    }

    fn calc_suction(&mut self, sides: &[Option<Offer>; 6]) {
        self.suction = 0;
        self.suction_aspect = None;
        let (restrict, directional) = match self.kind {
            Kind::Valve { open: false } => return,
            Kind::Restrict => (true, false),
            Kind::Oneway => (false, true),
            _ => (false, false),
        };
        let filter = self.filter().map(str::to_owned);
        for (side, offer) in sides.iter().enumerate() {
            if directional && side != self.facing ^ 1 {
                continue;
            }
            let Some(o) = offer else { continue };
            let type_ok =
                o.suction_aspect.is_none() || filter.is_none() || o.suction_aspect == filter;
            let held_ok = match &self.aspect {
                None => true,
                Some(h) => Some(h) == filter.as_ref().or(o.suction_aspect.as_ref()),
            };
            if !(type_ok && held_ok) || o.suction <= 0 || o.suction <= self.suction + 1 {
                continue;
            }
            self.suction = if restrict {
                o.suction / 2
            } else {
                o.suction - 1
            };
            self.suction_aspect = filter.clone().or_else(|| o.suction_aspect.clone());
        }
    }

    fn check_venting(&self, sides: &[Option<Offer>; 6]) -> bool {
        self.suction > 0
            && sides.iter().flatten().any(|o| {
                (o.suction == self.suction || o.suction == self.suction - 1)
                    && o.suction_aspect != self.suction_aspect
            })
    }

    fn equalize(&self, sides: &[Option<Offer>; 6]) -> Option<Draw> {
        if self.amount > 0 {
            return None;
        }
        let directional = matches!(self.kind, Kind::Oneway);
        for (side, offer) in sides.iter().enumerate() {
            if directional && side == self.facing {
                continue;
            }
            let Some(o) = offer else { continue };
            let Some(aspect) = o.aspect.clone() else {
                continue;
            };
            let type_ok =
                self.suction_aspect.is_none() || self.suction_aspect.as_ref() == Some(&aspect);
            if !o.output || !type_ok || self.suction <= o.suction || self.suction < o.minimum {
                continue;
            }
            let chosen = self.suction_aspect.clone().unwrap_or(aspect);
            return Some(Draw {
                side,
                aspect: chosen,
            });
        }
        None
    }
}

pub fn tube_step(tube: &mut Tube, sides: &[Option<Offer>; 6], dice: &mut dyn Dice) -> Option<Draw> {
    if tube.venting > 0 {
        tube.venting -= 1;
        return None;
    }
    if tube.count == 0 {
        tube.count = dice.below(10) as i32;
    }
    tube.count += 1;
    if tube.count % 2 == 0 {
        tube.calc_suction(sides);
        if tube.check_venting(sides) {
            tube.venting = TUBE_VENT_TICKS;
        }
        if tube.amount == 0 {
            tube.aspect = None;
        }
    }
    if tube.count % 5 == 0 && tube.suction > 0 {
        return tube.equalize(sides);
    }
    None
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Buffer {
    pub contents: crate::aspect::AspectList,
    pub bellows: i32,
    pub choke: [u8; 6],
    pub open: [bool; 6],
}

impl Buffer {
    pub fn total(&self) -> i32 {
        self.contents.visible_size()
    }

    pub fn suction(&self) -> i32 {
        BUFFER_BASE_SUCTION + BUFFER_BELLOWS_STEP * self.bellows.max(0)
    }

    pub fn add_one(&mut self, aspect: &str) -> bool {
        if self.total() >= BUFFER_CAP {
            return false;
        }
        self.contents.add(aspect, 1);
        true
    }

    pub fn take(&mut self, aspect: &str, n: i32) -> i32 {
        let taken = n.min(self.contents.amount(aspect)).max(0);
        if taken > 0 {
            self.contents.remove(aspect, taken);
        }
        taken
    }

    pub fn fill_side(&self, sides: &[Option<Offer>; 6]) -> Option<(usize, String)> {
        if self.total() >= BUFFER_CAP {
            return None;
        }
        sides.iter().enumerate().find_map(|(side, offer)| {
            let o = offer.as_ref()?;
            let aspect = o.aspect.clone()?;
            let ok = self.open[side]
                && self.choke[side] != 2
                && o.output
                && o.amount > 0
                && o.suction < self.suction()
                && o.minimum <= self.suction();
            ok.then_some((side, aspect))
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Centrifuge {
    pub input: Option<String>,
    pub output: Option<String>,
    pub timer: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pull {
    Nothing,
    Take(String),
}

pub fn centrifuge_step(
    c: &mut Centrifuge,
    powered: bool,
    feed: Option<&Offer>,
    tick: i64,
    dice: &mut dyn Dice,
) -> Pull {
    if powered {
        return Pull::Nothing;
    }
    if c.input.is_none() && c.output.is_none() {
        if tick % 5 != 0 {
            return Pull::Nothing;
        }
        let Some(o) = feed else { return Pull::Nothing };
        let Some(aspect) = o.aspect.clone() else {
            return Pull::Nothing;
        };
        let primal = aspect::find(&aspect).is_none_or(|a| a.parts.is_none());
        if primal
            || !o.output
            || o.amount <= 0
            || o.suction >= CENTRIFUGE_SUCTION
            || o.minimum > CENTRIFUGE_SUCTION
        {
            return Pull::Nothing;
        }
        c.input = Some(aspect.clone());
        c.timer = CENTRIFUGE_TIME;
        return Pull::Take(aspect);
    }
    if c.input.is_some() && c.output.is_none() {
        if c.timer > 0 {
            c.timer -= 1;
        }
        if c.timer == 0 {
            let source = c.input.take();
            let parts = source
                .as_deref()
                .and_then(aspect::find)
                .and_then(|a| a.parts);
            if let Some((a, b)) = parts {
                let part = if dice.below(2) == 0 { a } else { b };
                c.output = Some(part.to_owned());
            }
        }
    }
    Pull::Nothing
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crystal {
    pub aspect: Option<String>,
    pub progress: i32,
}

impl Crystal {
    pub fn fill(&mut self, aspect: &str) -> bool {
        if self.aspect.is_some() {
            return false;
        }
        self.aspect = Some(aspect.to_owned());
        true
    }
}

pub fn crystal_step(
    c: &mut Crystal,
    powered: bool,
    drain: &mut dyn FnMut(i32) -> i32,
) -> Option<String> {
    if powered {
        return None;
    }
    if c.aspect.is_none() {
        c.progress = 0;
        return None;
    }
    let pull = ((CRYSTAL_TIME - c.progress) / 2).clamp(1, CRYSTAL_PULL_MAX);
    c.progress += 1 + 2 * drain(pull);
    if c.progress < CRYSTAL_TIME {
        return None;
    }
    c.progress = 0;
    c.aspect.take()
}

pub fn range_cells(range: i32, dir: Option<[i32; 3]>) -> Vec<[i32; 3]> {
    let r = range.max(0);
    match dir {
        None => {
            let mut cells = Vec::new();
            for x in -r..=r {
                for y in -r..=r {
                    for z in -r..=r {
                        if (x, y, z) != (0, 0, 0) {
                            cells.push([x, y, z]);
                        }
                    }
                }
            }
            cells
        }
        Some(d) => {
            let axis = d.iter().position(|v| *v != 0).unwrap_or(0);
            let perp: Vec<usize> = (0..3).filter(|i| *i != axis).collect();
            let mut cells = Vec::new();
            for k in 0..r {
                for a in -r..=r {
                    for b in -r..=r {
                        let mut cell = [0; 3];
                        cell[axis] = k * d[axis];
                        cell[perp[0]] = a;
                        cell[perp[1]] = b;
                        cells.push(cell);
                    }
                }
            }
            cells
        }
    }
}

pub fn draw_first(cells: &[[i32; 3]], mut take: impl FnMut(&[i32; 3]) -> bool) -> Option<[i32; 3]> {
    for cell in cells {
        if take(cell) {
            return Some(*cell);
        }
    }
    None
}
