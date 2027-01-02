use std::collections::{BTreeMap, BTreeSet};

pub const FREQ_MAX: i32 = 5000;
const BLOCK_SWEEP: u64 = 600;
const ENTITY_SWEEP: u64 = 10;
const TICKS_PER_SECOND: f64 = 20.0;
const TIMEOUT_JITTER: u64 = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transmitter,
    Receiver,
    Jammer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Device {
    Remote(u128),
    Tracker(u128),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Block([i32; 3]),
    Living(u128),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strike {
    pub from: [i32; 3],
    pub to: Target,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    pub pos: [f64; 3],
    pub owner: Option<u128>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub receivers: Vec<([i32; 3], bool)>,
    pub frequencies: Vec<(i32, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JamConfig {
    pub range: f64,
    pub timeout_s: f64,
    pub block_delay_s: f64,
    pub entity_delay_s: f64,
    pub entity_retry_s: f64,
}

#[derive(Clone, Copy, Debug)]
struct Block {
    kind: Kind,
    freq: Option<i32>,
    powered: bool,
    jammed: Option<u64>,
    due: Option<(u64, [i32; 3])>,
    lit: bool,
}

#[derive(Clone, Copy, Debug)]
struct Dev {
    pos: [f64; 3],
    carrier: u128,
    freq: Option<i32>,
    sending: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Living {
    due: Option<(u64, [i32; 3])>,
    until: Option<u64>,
    retry_at: u64,
}

#[derive(Debug)]
pub struct Ether {
    cfg: JamConfig,
    blocks: BTreeMap<[i32; 3], Block>,
    devices: BTreeMap<Device, Dev>,
    living: BTreeMap<u128, Living>,
    receivers: BTreeMap<i32, BTreeSet<[i32; 3]>>,
    active: BTreeMap<i32, u32>,
    on: BTreeSet<i32>,
}

fn ticks(seconds: f64) -> u64 {
    (seconds * TICKS_PER_SECOND).max(0.0).round() as u64
}

fn valid(freq: Option<i32>) -> Option<i32> {
    freq.filter(|f| (1..=FREQ_MAX).contains(f))
}

fn centre(p: [i32; 3]) -> [f64; 3] {
    p.map(|c| f64::from(c) + 0.5)
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

fn in_box(centre: [f64; 3], p: [f64; 3], range: f64) -> bool {
    (0..3).all(|i| (centre[i] - p[i]).abs() <= range)
}

fn draw(rng: &mut dyn FnMut() -> f64, max: u64) -> u64 {
    (rng().clamp(0.0, 1.0) * max as f64) as u64
}

fn block_out(b: &Block) -> Option<i32> {
    if b.kind == Kind::Transmitter && b.powered && b.jammed.is_none() {
        b.freq
    } else {
        None
    }
}

impl Ether {
    pub fn new(cfg: JamConfig) -> Self {
        Self {
            cfg,
            blocks: BTreeMap::new(),
            devices: BTreeMap::new(),
            living: BTreeMap::new(),
            receivers: BTreeMap::new(),
            active: BTreeMap::new(),
            on: BTreeSet::new(),
        }
    }

    pub fn set_node(
        &mut self,
        pos: [i32; 3],
        kind: Kind,
        freq: Option<i32>,
        powered: bool,
    ) -> Change {
        let mut t = Vec::new();
        self.drop_block(pos, &mut t);
        let b = Block {
            kind,
            freq: valid(freq),
            powered,
            jammed: None,
            due: None,
            lit: false,
        };
        self.put_block(pos, b, &mut t);
        self.settle(t)
    }

    pub fn remove_node(&mut self, pos: [i32; 3]) -> Change {
        let mut t = Vec::new();
        self.drop_block(pos, &mut t);
        self.settle(t)
    }

    pub fn set_frequency(&mut self, pos: [i32; 3], freq: Option<i32>) -> Change {
        let mut t = Vec::new();
        self.edit_block(pos, &mut t, |b| b.freq = valid(freq));
        self.settle(t)
    }

    pub fn set_powered(&mut self, pos: [i32; 3], powered: bool) -> Change {
        let mut t = Vec::new();
        self.edit_block(pos, &mut t, |b| b.powered = powered);
        self.settle(t)
    }

    pub fn set_device(
        &mut self,
        dev: Device,
        pos: [f64; 3],
        carrier: u128,
        freq: Option<i32>,
        sending: bool,
    ) -> Change {
        let mut t = Vec::new();
        self.drop_dev(dev, &mut t);
        let d = Dev {
            pos,
            carrier,
            freq: valid(freq),
            sending,
        };
        self.put_dev(dev, d, &mut t);
        self.settle(t)
    }

    pub fn remove_device(&mut self, dev: Device) -> Change {
        let mut t = Vec::new();
        self.drop_dev(dev, &mut t);
        self.settle(t)
    }

    pub fn sweep(
        &mut self,
        tick: u64,
        living: &[(u128, [f64; 3])],
        rng: &mut dyn FnMut() -> f64,
    ) -> (Vec<Strike>, Change) {
        let mut t = Vec::new();
        let mut strikes = Vec::new();
        let range = self.cfg.range;
        let jammers: Vec<[i32; 3]> = self
            .blocks
            .iter()
            .filter(|(_, b)| b.kind == Kind::Jammer && !b.powered)
            .map(|(k, _)| *k)
            .collect();

        let expired: Vec<[i32; 3]> = self
            .blocks
            .iter()
            .filter(|(_, b)| b.jammed.is_some_and(|u| u <= tick))
            .map(|(k, _)| *k)
            .collect();
        for p in expired {
            self.edit_block(p, &mut t, |b| b.jammed = None);
        }

        let ended: Vec<u128> = self
            .living
            .iter()
            .filter(|(_, l)| l.until.is_some_and(|u| u <= tick))
            .map(|(k, _)| *k)
            .collect();
        for id in ended {
            self.edit_living(id, &mut t, |l| l.until = None);
        }

        let due_blocks: Vec<([i32; 3], [i32; 3])> = self
            .blocks
            .iter()
            .filter_map(|(k, b)| match b.due {
                Some((d, from)) if d <= tick => Some((*k, from)),
                _ => None,
            })
            .collect();
        for (p, from) in due_blocks {
            if let Some(b) = self.blocks.get_mut(&p) {
                b.due = None;
            }
            strikes.push(Strike {
                from,
                to: Target::Block(p),
            });
        }

        let due_living: Vec<(u128, [i32; 3])> = self
            .living
            .iter()
            .filter_map(|(k, l)| match l.due {
                Some((d, from)) if d <= tick => Some((*k, from)),
                _ => None,
            })
            .collect();
        for (id, from) in due_living {
            if let Some(l) = self.living.get_mut(&id) {
                l.due = None;
            }
            strikes.push(Strike {
                from,
                to: Target::Living(id),
            });
        }

        if tick.is_multiple_of(BLOCK_SWEEP) {
            let r2 = range * range;
            let keys: Vec<[i32; 3]> = self
                .blocks
                .iter()
                .filter(|(_, b)| b.kind != Kind::Jammer)
                .map(|(k, _)| *k)
                .collect();
            for p in keys {
                let from = jammers
                    .iter()
                    .copied()
                    .find(|j| dist2(centre(*j), centre(p)) <= r2);
                let jammed = self.blocks.get(&p).is_some_and(|b| b.jammed.is_some());
                match from {
                    Some(j) if !jammed => {
                        let delay = draw(rng, ticks(self.cfg.block_delay_s));
                        if let Some(b) = self.blocks.get_mut(&p) {
                            if b.due.is_none() {
                                b.due = Some((tick + delay, j));
                            }
                        }
                    }
                    Some(_) => {}
                    None => {
                        if let Some(b) = self.blocks.get_mut(&p) {
                            b.due = None;
                        }
                        if jammed {
                            self.edit_block(p, &mut t, |b| b.jammed = None);
                        }
                    }
                }
            }
        }

        if tick.is_multiple_of(ENTITY_SWEEP) {
            let here: BTreeSet<u128> = living.iter().map(|(id, _)| *id).collect();
            let gone: Vec<u128> = self
                .living
                .keys()
                .copied()
                .filter(|id| !here.contains(id))
                .collect();
            for id in gone {
                self.edit_living(id, &mut t, |l| {
                    l.due = None;
                    l.until = None;
                });
                self.living.remove(&id);
            }
            for &(id, pos) in living {
                let Some(j) = jammers
                    .iter()
                    .copied()
                    .find(|j| in_box(centre(*j), pos, range))
                else {
                    if self
                        .living
                        .get(&id)
                        .is_some_and(|l| l.until.is_some() || l.due.is_some())
                    {
                        self.edit_living(id, &mut t, |l| {
                            l.due = None;
                            l.until = None;
                        });
                    }
                    continue;
                };
                let l = self.living.get(&id).copied().unwrap_or_default();
                match l.until {
                    Some(u) if u > tick => {
                        if tick >= l.retry_at && l.due.is_none() {
                            self.living.entry(id).or_default().due = Some((tick, j));
                        }
                    }
                    _ => {
                        if l.due.is_none() {
                            let delay = draw(rng, ticks(self.cfg.entity_delay_s));
                            self.living.entry(id).or_default().due = Some((tick + delay, j));
                        }
                    }
                }
            }
        }

        let change = self.settle(t);
        (strikes, change)
    }

    pub fn land(&mut self, target: Target, tick: u64, rng: &mut dyn FnMut() -> f64) -> Change {
        let mut t = Vec::new();
        match target {
            Target::Block(p) => {
                if self.blocks.contains_key(&p) {
                    let until = tick + self.timeout(rng);
                    self.edit_block(p, &mut t, |b| {
                        b.due = None;
                        b.jammed = Some(until);
                    });
                }
            }
            Target::Living(id) => {
                if self.living.contains_key(&id) {
                    let until = tick + self.timeout(rng);
                    let retry_at = tick + ticks(self.cfg.entity_retry_s);
                    self.edit_living(id, &mut t, |l| {
                        l.due = None;
                        l.until = Some(until);
                        l.retry_at = retry_at;
                    });
                }
            }
        }
        self.settle(t)
    }

    pub fn frequency_on(&self, freq: i32) -> bool {
        self.active.contains_key(&freq)
    }

    pub fn is_jammed(&self, id: u128) -> bool {
        self.living.get(&id).is_some_and(|l| l.until.is_some())
    }

    pub fn on_sources(&self) -> Vec<(i32, Source)> {
        let blocks = self.blocks.iter().filter_map(|(p, b)| {
            block_out(b).map(|f| {
                (
                    f,
                    Source {
                        pos: centre(*p),
                        owner: None,
                    },
                )
            })
        });
        let devices = self.devices.values().filter_map(|d| {
            self.dev_out(d).map(|f| {
                (
                    f,
                    Source {
                        pos: d.pos,
                        owner: Some(d.carrier),
                    },
                )
            })
        });
        blocks.chain(devices).collect()
    }

    pub fn bitfield(&self) -> Vec<u8> {
        let mut bits = vec![0u8; (FREQ_MAX as usize).div_ceil(8)];
        for f in &self.on {
            let i = (f - 1) as usize;
            bits[i / 8] |= 1 << (i % 8);
        }
        bits
    }

    fn timeout(&self, rng: &mut dyn FnMut() -> f64) -> u64 {
        ticks(self.cfg.timeout_s).saturating_sub(TIMEOUT_JITTER) + draw(rng, 2 * TIMEOUT_JITTER)
    }

    fn dev_out(&self, d: &Dev) -> Option<i32> {
        if d.sending && !self.is_jammed(d.carrier) {
            d.freq
        } else {
            None
        }
    }

    fn bump(&mut self, freq: i32, up: bool) {
        if up {
            *self.active.entry(freq).or_insert(0) += 1;
        } else if let Some(c) = self.active.get_mut(&freq) {
            *c -= 1;
            if *c == 0 {
                self.active.remove(&freq);
            }
        }
    }

    fn edit_block(&mut self, pos: [i32; 3], t: &mut Vec<i32>, edit: impl FnOnce(&mut Block)) {
        if let Some(mut b) = self.drop_block(pos, t) {
            edit(&mut b);
            self.put_block(pos, b, t);
        }
    }

    fn drop_block(&mut self, pos: [i32; 3], t: &mut Vec<i32>) -> Option<Block> {
        let b = self.blocks.remove(&pos)?;
        if let Some(f) = block_out(&b) {
            self.bump(f, false);
        }
        if let Some(f) = b.freq {
            t.push(f);
            if b.kind == Kind::Receiver {
                if let Some(set) = self.receivers.get_mut(&f) {
                    set.remove(&pos);
                    if set.is_empty() {
                        self.receivers.remove(&f);
                    }
                }
            }
        }
        Some(b)
    }

    fn put_block(&mut self, pos: [i32; 3], b: Block, t: &mut Vec<i32>) {
        if let Some(f) = block_out(&b) {
            self.bump(f, true);
        }
        if let Some(f) = b.freq {
            t.push(f);
            if b.kind == Kind::Receiver {
                self.receivers.entry(f).or_default().insert(pos);
            }
        }
        self.blocks.insert(pos, b);
    }

    fn drop_dev(&mut self, key: Device, t: &mut Vec<i32>) -> Option<Dev> {
        let d = self.devices.remove(&key)?;
        if let Some(f) = self.dev_out(&d) {
            self.bump(f, false);
        }
        if let Some(f) = d.freq {
            t.push(f);
        }
        Some(d)
    }

    fn put_dev(&mut self, key: Device, d: Dev, t: &mut Vec<i32>) {
        if let Some(f) = self.dev_out(&d) {
            self.bump(f, true);
        }
        if let Some(f) = d.freq {
            t.push(f);
        }
        self.devices.insert(key, d);
    }

    fn edit_living(&mut self, id: u128, t: &mut Vec<i32>, edit: impl FnOnce(&mut Living)) {
        let keys: Vec<Device> = self
            .devices
            .iter()
            .filter(|(_, d)| d.carrier == id)
            .map(|(k, _)| *k)
            .collect();
        let mut held = Vec::with_capacity(keys.len());
        for k in keys {
            if let Some(d) = self.drop_dev(k, t) {
                held.push((k, d));
            }
        }
        edit(self.living.entry(id).or_default());
        for (k, d) in held {
            self.put_dev(k, d, t);
        }
    }

    fn settle(&mut self, mut t: Vec<i32>) -> Change {
        t.sort_unstable();
        t.dedup();
        let mut change = Change::default();
        for f in t {
            let now = self.active.contains_key(&f);
            if now != self.on.contains(&f) {
                if now {
                    self.on.insert(f);
                } else {
                    self.on.remove(&f);
                }
                change.frequencies.push((f, now));
            }
            let positions: Vec<[i32; 3]> = self
                .receivers
                .get(&f)
                .map(|set| set.iter().copied().collect())
                .unwrap_or_default();
            for p in positions {
                if let Some(b) = self.blocks.get_mut(&p) {
                    let lit = now && b.jammed.is_none();
                    if b.lit != lit {
                        b.lit = lit;
                        change.receivers.push((p, lit));
                    }
                }
            }
        }
        change
    }
}
