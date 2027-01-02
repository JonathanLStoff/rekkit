use crate::aspect::AspectList;
use crate::trees::Pos;

pub const SOURCE_RANGE: i32 = 8;
pub const RELAY_RANGE: i32 = 8;
pub const COLOURS: [u32; 6] = [16777086, 16727041, 37119, 40960, 15650047, 5592439];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertex {
    Source(usize),
    Relay(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub pos: Pos,
    pub base: AspectList,
    pub vis: AspectList,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relay {
    pub pos: Pos,
    pub colour: Option<u8>,
    pub parent: Option<Vertex>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Network {
    pub sources: Vec<Source>,
    pub relays: Vec<Relay>,
}

fn sq(a: Pos, b: Pos) -> i64 {
    (0..3)
        .map(|k| {
            let d = i64::from(a[k]) - i64::from(b[k]);
            d * d
        })
        .sum()
}

fn in_range(a: Pos, b: Pos, range: i32) -> bool {
    sq(a, b) <= i64::from(range) * i64::from(range)
}

fn compatible(a: Option<u8>, b: Option<u8>) -> bool {
    a.is_none() || b.is_none() || a == b
}

impl Network {
    pub fn add_source(&mut self, pos: Pos, base: AspectList) -> usize {
        self.sources.push(Source {
            pos,
            vis: base.clone(),
            base,
        });
        self.sources.len() - 1
    }

    pub fn add_relay(
        &mut self,
        pos: Pos,
        colour: Option<u8>,
        sight: &dyn Fn(Pos, Pos) -> bool,
    ) -> usize {
        self.relays.push(Relay {
            pos,
            colour,
            parent: None,
        });
        let index = self.relays.len() - 1;
        self.link(index, sight);
        index
    }

    pub fn link(&mut self, relay: usize, sight: &dyn Fn(Pos, Pos) -> bool) -> bool {
        let pos = self.relays[relay].pos;
        let colour = self.relays[relay].colour;
        let mut best: Option<(i64, Vertex)> = None;
        for (i, s) in self.sources.iter().enumerate() {
            if in_range(s.pos, pos, RELAY_RANGE) && sight(s.pos, pos) {
                let d = sq(s.pos, pos);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, Vertex::Source(i)));
                }
            }
        }
        for (j, r) in self.relays.iter().enumerate() {
            if j != relay
                && in_range(r.pos, pos, RELAY_RANGE)
                && compatible(colour, r.colour)
                && sight(r.pos, pos)
                && !self.reaches(Vertex::Relay(j), relay)
            {
                let d = sq(r.pos, pos);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, Vertex::Relay(j)));
                }
            }
        }
        self.relays[relay].parent = best.map(|(_, v)| v);
        best.is_some()
    }

    fn reaches(&self, from: Vertex, target: usize) -> bool {
        let mut at = from;
        for _ in 0..=self.relays.len() {
            match at {
                Vertex::Source(_) => return false,
                Vertex::Relay(r) => {
                    if r == target {
                        return true;
                    }
                    match self.relays[r].parent {
                        Some(p) => at = p,
                        None => return false,
                    }
                }
            }
        }
        false
    }

    pub fn root(&self, relay: usize) -> Option<usize> {
        let mut at = Vertex::Relay(relay);
        for _ in 0..=self.relays.len() {
            match at {
                Vertex::Source(s) => return Some(s),
                Vertex::Relay(r) => at = self.relays[r].parent?,
            }
        }
        None
    }

    pub fn nearest_source(&self, at: Pos) -> Option<usize> {
        let mut best: Option<(i64, usize)> = None;
        for (i, s) in self.sources.iter().enumerate() {
            if in_range(s.pos, at, SOURCE_RANGE) {
                let d = sq(s.pos, at);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, i));
                }
            }
        }
        for (j, r) in self.relays.iter().enumerate() {
            if in_range(r.pos, at, RELAY_RANGE) {
                if let Some(src) = self.root(j) {
                    let d = sq(r.pos, at);
                    if best.is_none_or(|(b, _)| d < b) {
                        best = Some((d, src));
                    }
                }
            }
        }
        best.map(|(_, s)| s)
    }

    pub fn tick(&mut self) {
        for s in &mut self.sources {
            s.vis = s.base.clone();
        }
    }

    pub fn drain(&mut self, at: Pos, tag: &str, amount: i32) -> i32 {
        let Some(s) = self.nearest_source(at) else {
            return 0;
        };
        let take = self.sources[s].vis.amount(tag).min(amount).max(0);
        if take > 0 {
            self.sources[s].vis.add(tag, -take);
            self.sources[s].vis.retain_positive();
        }
        take
    }

    pub fn draw(&mut self, at: Pos, want: &AspectList) -> AspectList {
        let mut got = AspectList::new();
        for (tag, n) in want.iter() {
            let taken = self.drain(at, tag, n);
            if taken > 0 {
                got.add(tag, taken);
            }
        }
        got
    }
}
