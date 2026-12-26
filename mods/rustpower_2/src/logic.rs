//! The logic gates (`TileLogicSimple`, `TileLogicPointer`, `TileLogicStorage`, `TileLogicArray`).
//!
//! A gate has four sides, named from its output: [`FRONT`], and then [`LEFT`], [`BACK`] and
//! [`RIGHT`] as seen from above looking to the front. Inputs and outputs are masks of them; many
//! gates put out on more than the front. A gate answers two ticks after an input changes.

use crate::tubes::joins;
use crate::{Direction, LogicGateKind};
use serde::{Deserialize, Serialize};
use LogicGateKind::*;

pub const RIGHT: u8 = 1;
pub const BACK: u8 = 2;
pub const LEFT: u8 = 4;
pub const FRONT: u8 = 8;

/// The repeater's delays, one step for each click.
const DELAYS: [i64; 9] = [2, 4, 6, 8, 16, 32, 64, 128, 256];
/// The shortest interval the timer screen sets.
const MIN_INTERVAL: i64 = 2;

/// Which side of a gate whose back faces `back` the direction `d` is; 0 for up and down.
pub fn side(back: Direction, d: Direction) -> u8 {
    fn quarter(d: Direction) -> Option<u8> {
        Some(match d {
            Direction::North => 0,
            Direction::East => 1,
            Direction::South => 2,
            Direction::West => 3,
            _ => return None,
        })
    }
    match (quarter(back), quarter(d)) {
        // Clockwise from the back: back, left, front, right.
        (Some(b), Some(q)) => [BACK, LEFT, FRONT, RIGHT][usize::from((q + 4 - b) % 4)],
        _ => 0,
    }
}

/// The sides a gate block gives a signal on: the front while `powered`, and those its `look` names
/// first (an array cell's `sides`). An array cell's `powered` is the run from its back to its front.
pub fn outputs(kind: LogicGateKind, powered: bool, sides: Option<&str>) -> u8 {
    let through = if is_cell(kind) { BACK } else { 0 };
    let front = if powered { FRONT | through } else { 0 };
    let named = sides.and_then(|s| s.split('_').next()?.parse::<u8>().ok());
    front | named.unwrap_or(0)
}

/// Array cells are crossed by two wire runs: back to front, and left to right.
pub fn is_cell(kind: LogicGateKind) -> bool {
    matches!(kind, NullCell | InvertCell | NonInvertCell)
}

pub fn kind(id: &str) -> Option<LogicGateKind> {
    Some(match id.strip_prefix("rustpower_2:")? {
        "not_gate" => Inverter,
        "and_gate" | "logic_gate" => And,
        "or_gate" => Or,
        "nand_gate" => Nand,
        "nor_gate" => Nor,
        "xor_gate" => Xor,
        "xnor_gate" => Xnor,
        "buffer_gate" => Buffer,
        "multiplexer" => Multiplexer,
        "repeater" => Repeater,
        "timer" => Timer,
        "counter" => Counter,
        "sequencer" => Sequencer,
        "pulse_former" => PulseFormer,
        "toggle_latch" => ToggleLatch,
        "rs_latch" => RsLatch,
        "transparent_latch" => TransparentLatch,
        "state_cell" => StateCell,
        "synchronizer" => Synchronizer,
        "light_sensor" => LightSensor,
        "randomizer" => Randomizer,
        "null_cell" => NullCell,
        "invert_cell" => InvertCell,
        "non_invert_cell" => NonInvertCell,
        "bus_transceiver" => BusTransceiver,
        _ => return None,
    })
}

/// Red alloy, insulated and jacketed wire, and the redstone tube.
pub fn is_wire(id: &str) -> bool {
    matches!(
        id,
        "rustpower_2:wire"
            | "rustpower_2:wire_red_alloy"
            | "rustpower_2:wire_insulated"
            | "rustpower_2:wire_jacketed"
            | "rustpower_2:redstone_tube"
            | "rustpower_2:frame_redstone_tube"
    )
}

/// What a run of wire is made of, as the original's connection classes have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    /// Red alloy and jacketed wire, and the redstone tube.
    Bare,
    /// Insulated wire of one colour.
    Insulated(u8),
    /// Bundled cable, plain or of one colour: a line for each colour of insulated wire.
    Cable(Option<u8>),
}

/// The sixteen colours, in the order of the original's damage values.
pub const COLORS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

impl Wire {
    /// `color` is the block's own, asked for only where it matters.
    pub fn of(id: &str, color: impl FnOnce() -> Option<String>) -> Option<Self> {
        let number = |name: Option<String>| {
            let at = COLORS.iter().position(|c| name.as_deref() == Some(*c))?;
            Some(at as u8)
        };
        match id {
            "rustpower_2:wire_insulated" => Some(Self::Insulated(number(color()).unwrap_or(0))),
            "rustpower_2:wire_bundled" => Some(Self::Cable(number(color()))),
            "rustpower_2:cable_jacketed" => Some(Self::Cable(None)),
            _ => is_wire(id).then_some(Self::Bare),
        }
    }

    /// Whether the two touch at all.
    pub fn joins(self, other: Self) -> bool {
        match (self, other) {
            (Self::Insulated(a), Self::Insulated(b))
            | (Self::Cable(Some(a)), Self::Cable(Some(b))) => a == b,
            (Self::Bare, Self::Cable(_)) | (Self::Cable(_), Self::Bare) => false,
            _ => true,
        }
    }

    /// The line of `next` that a signal in this wire goes on in; `line` is the one it is in here,
    /// for a cable. `None` where it does not pass, `Some(None)` into a wire that has no lines.
    pub fn passes(self, line: Option<u8>, next: Self) -> Option<Option<u8>> {
        if !self.joins(next) {
            return None;
        }
        match (self, next) {
            (Self::Insulated(color), Self::Cable(_)) => Some(Some(color)),
            (Self::Cable(_), Self::Cable(_)) => Some(line),
            (Self::Cable(_), Self::Insulated(color)) => (line == Some(color)).then_some(None),
            _ => Some(None),
        }
    }
}

/// Whether one of our blocks, in the state `prop` reads, puts a signal out of its side `face`.
/// None if it never does.
pub fn our_signal(
    id: &str,
    prop: impl Fn(&str) -> Option<String>,
    face: Direction,
) -> Option<bool> {
    let on = |key: &str| prop(key).as_deref() == Some("true");
    if let Some(kind) = kind(id) {
        let back = prop("facing").and_then(|f| named(&f))?;
        let out = outputs(
            kind,
            on("powered"),
            prop("look").or_else(|| prop("sides")).as_deref(),
        );
        return Some(out & side(back, face) != 0);
    }
    if is_wire(id) {
        return Some(on("powered"));
    }
    match id {
        "rustpower_2:item_detector" | "rustpower_2:manager" | "rustpower_2:regulator" => {
            Some(on("triggered"))
        }
        _ => None,
    }
}

/// [`our_signal`] for any block, for an engine that does not tell. Doors, rails and the like are
/// `powered` too, but only take a signal.
pub fn gives_signal(id: &str, prop: impl Fn(&str) -> Option<String>, face: Direction) -> bool {
    if id.starts_with("rustpower_2:") {
        return our_signal(id, prop, face).unwrap_or(false);
    }
    let on = |key: &str| prop(key).as_deref() == Some("true");
    let level = || prop("power").is_some_and(|p| p != "0");
    match id.strip_prefix("minecraft:") {
        Some("redstone_block") => true,
        Some("redstone_torch" | "redstone_wall_torch") => on("lit"),
        // Out of the side opposite the one they face.
        Some("repeater" | "comparator" | "observer") => {
            let faces = prop("facing").and_then(|f| named(&f));
            on("powered") && faces.is_some_and(|f| f.opposite() == face)
        }
        Some("lever" | "tripwire_hook" | "lectern" | "detector_rail") => on("powered"),
        Some(b) if b.ends_with("_button") || b.ends_with("lightning_rod") => on("powered"),
        Some(b) if b.ends_with("_pressure_plate") => on("powered") || level(),
        Some(
            "redstone_wire"
            | "daylight_detector"
            | "target"
            | "sculk_sensor"
            | "calibrated_sculk_sensor",
        ) => level(),
        Some(_) => false,
        None => on("powered"),
    }
}

fn named(name: &str) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|&d| joins::named(d) == name)
}

/// How much of the sky's light the time of day and the weather take away
/// (`World.calculateSkylightSubtracted`); `rain` and `thunder` are 0 to 1.
pub fn sky_darken(day_time: i64, rain: f32, thunder: f32) -> u8 {
    let day = day_time.rem_euclid(24000) as f32 / 24000.0 - 0.25;
    let day = if day < 0.0 { day + 1.0 } else { day };
    let eased = 1.0 - ((day * std::f32::consts::PI).cos() + 1.0) / 2.0;
    let angle = (day + (eased - day) / 3.0) * std::f32::consts::TAU;
    let bright = (angle.cos() * 2.0 + 0.5).clamp(0.0, 1.0);
    let bright = bright * (1.0 - rain * 5.0 / 16.0) * (1.0 - thunder * 5.0 / 16.0);
    ((1.0 - bright) * 11.0) as u8
}

/// The original's daytime (`World.isDaytime`): dusk and a thunderstorm end it, rain alone does not.
pub fn is_daytime(day_time: i64, rain: f32, thunder: f32) -> bool {
    sky_darken(day_time, rain, thunder) < 4
}

/// The bus transceiver (`LogicAdvXcvr`): two bundled cables, one behind and one in front, whose
/// sixteen lines it passes on while redstone at its sides lets it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Transceiver {
    /// The lines it puts on the cable in front, taken from the one behind.
    pub front: u16,
    /// The lines it puts on the cable behind, taken from the one in front.
    pub back: u16,
    /// Ticks a change has been waiting.
    pub wait: u8,
}

impl Transceiver {
    const DELAY: u8 = 2;

    /// One tick: what other blocks put on the two cables, the redstone at its sides (`RIGHT` and
    /// `LEFT` of `power`), and whether a screwdriver has swapped what the sides open.
    pub fn step(&mut self, behind: u16, ahead: u16, power: u8, swapped: bool) {
        let (mut front, mut back) = (RIGHT, LEFT);
        if swapped {
            std::mem::swap(&mut front, &mut back);
        }
        let open = |side: u8, lines: u16| if power & side != 0 { lines } else { 0 };
        // It hears itself on both cables: open both ways, it holds a line until one side closes.
        let next = (
            open(front, behind | self.back),
            open(back, ahead | self.front),
        );
        if next == (self.front, self.back) {
            self.wait = 0;
            return;
        }
        self.wait += 1;
        if self.wait >= Self::DELAY {
            (self.front, self.back) = next;
            self.wait = 0;
        }
    }

    /// What it puts on the cable at its side `side`.
    pub fn lines(&self, side: u8) -> u16 {
        match side {
            FRONT => self.front,
            BACK => self.back,
            _ => 0,
        }
    }

    /// The lit lamps on its two chips, four lines to a square of two pixels: the square's corner
    /// (along the front, to the right) in pixels and its lines.
    pub fn lamps(&self, swapped: bool) -> Vec<([u8; 2], u8)> {
        let (left, right) = if swapped {
            (self.front, self.back)
        } else {
            (self.back, self.front)
        };
        let squares = [[6, 2], [6, 4], [8, 2], [8, 4]];
        [(left, 0), (right, 8)]
            .into_iter()
            .flat_map(|(lines, by)| {
                squares.into_iter().enumerate().map(move |(i, [x, z])| {
                    let four = (lines >> (4 * i)) as u8 & 15;
                    ([x, z + by], four)
                })
            })
            .filter(|&(_, four)| four != 0)
            .collect()
    }
}

/// The ends of an array cell's high wire that stand on a post, 1 to the left and 2 to the right:
/// those where no cell beside it, lying the same way, carries the wire on.
pub fn posts(back: Direction, beside: impl Fn(Direction) -> Option<Direction>) -> u8 {
    let mut posts = 0;
    for d in Direction::ALL {
        let bit = match side(back, d) {
            LEFT => 1,
            RIGHT => 2,
            _ => continue,
        };
        let on = beside(d).is_some_and(|other| side(back, other) & (BACK | FRONT) != 0);
        if !on {
            posts |= bit;
        }
    }
    posts
}

/// What the gate's screen has set.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub interval: i64,
    pub max: i64,
    pub up: i64,
    pub down: i64,
}

impl Settings {
    pub fn of(kind: LogicGateKind) -> Self {
        Self {
            interval: if kind == Timer { 38 } else { 40 },
            max: 10,
            up: 1,
            down: 1,
        }
    }
}

/// What the world shows a gate on one tick.
#[derive(Debug, Clone, Copy)]
pub struct Seen {
    /// The sides a signal comes in on.
    pub power: u8,
    pub now: i64,
    pub light: u8,
    pub roll: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gate {
    pub kind: LogicGateKind,
    /// The variant a sneaking screwdriver picks (`Deadmap`): inputs left out, sides swapped,
    /// or the repeater's delay.
    pub dead: u8,
    pub(crate) powered: bool,
    pub(crate) disabled: bool,
    pub(crate) active: bool,
    pub(crate) power: u8,
    due: Option<i64>,
    pub(crate) start: i64,
    pub count: i64,
}

impl Gate {
    pub fn new(kind: LogicGateKind) -> Self {
        Self {
            kind,
            dead: 0,
            powered: false,
            disabled: kind == StateCell,
            active: false,
            power: 0,
            due: None,
            start: 0,
            count: 0,
        }
    }

    /// One tick: what a neighbour change, the scheduled tick and the update of the original do.
    pub fn step(&mut self, seen: &Seen, set: &Settings) {
        if self.due.is_some_and(|t| t <= seen.now) {
            self.due = None;
            self.ticked(seen, set);
        } else {
            self.changed(seen);
        }
        match self.kind {
            Timer => {
                if !self.powered && !self.disabled && self.elapsed(seen.now, set) {
                    self.powered = true;
                    self.schedule(2, seen.now);
                }
            }
            Sequencer => {
                let turn = (seen.now + 6000).div_euclid(set.interval.max(MIN_INTERVAL));
                let i = if self.dead == 1 { 3 - turn } else { turn + 3 };
                self.power = (i & 3) as u8;
            }
            StateCell => {
                if self.active && !self.powered && !self.disabled && self.elapsed(seen.now, set) {
                    self.powered = true;
                    self.schedule(2, seen.now);
                }
            }
            LightSensor if self.due.is_none() => self.schedule(8, seen.now),
            _ => {}
        }
    }

    /// The sides it puts a signal out on (`getPoweringMask`).
    pub fn out(&self, set: &Settings) -> u8 {
        let on = |mask: u8| if self.powered { mask } else { 0 };
        match self.kind {
            RsLatch => match (self.active, self.disabled) {
                _ if self.dead > 1 => self.power & (BACK | FRONT),
                (false, true) => 0,
                (true, _) if self.powered => LEFT,
                (true, _) => RIGHT,
                _ if self.dead == 1 && self.powered => BACK | LEFT,
                _ if self.dead == 1 => RIGHT | FRONT,
                _ if self.powered => LEFT | FRONT,
                _ => RIGHT | BACK,
            },
            ToggleLatch if self.powered => BACK,
            ToggleLatch => FRONT,
            Inverter | Buffer => on((RIGHT | LEFT | FRONT) & !self.dead),
            Randomizer => {
                let also = |yes: bool, side: u8| if yes { side } else { 0 };
                on(FRONT) | also(self.active, RIGHT) | also(self.disabled, LEFT)
            }
            TransparentLatch if self.dead == 0 => on(RIGHT | FRONT),
            TransparentLatch => on(LEFT | FRONT),
            Timer if self.disabled => 0,
            Timer => on(RIGHT | LEFT | FRONT),
            Sequencer => 1 << (self.power & 3),
            StateCell if !self.active => 0,
            StateCell if self.powered => FRONT,
            StateCell if self.dead == 0 => LEFT,
            StateCell => RIGHT,
            Counter => {
                let empty = if self.count == 0 { BACK } else { 0 };
                empty | if self.count == set.max { FRONT } else { 0 }
            }
            // What an array cell's inverter puts on the run from left to right.
            InvertCell | NonInvertCell => on(RIGHT | LEFT),
            NullCell => 0,
            _ => on(FRONT),
        }
    }

    /// Whether a tick that found the gate as `was` made it click (`playSound("random.click")`).
    pub fn clicked(&self, was: &Self) -> bool {
        match self.kind {
            RsLatch if self.dead > 1 => false,
            RsLatch => {
                let over = self.powered != was.powered && !self.disabled && self.active;
                let settled = was.disabled && !was.active && !self.disabled;
                over || settled && matches!(self.power & (RIGHT | LEFT), RIGHT | LEFT)
            }
            ToggleLatch => self.powered != was.powered,
            Timer => self.powered && !was.powered,
            StateCell => self.powered && !was.powered && was.active,
            Sequencer => self.power != was.power,
            Counter => self.count != was.count,
            _ => false,
        }
    }

    /// A click on the gate: a toggle latch flips, a repeater takes its next delay.
    pub fn click(&mut self) -> bool {
        match self.kind {
            ToggleLatch => self.powered = !self.powered,
            Repeater => self.dead = (self.dead + 1) % DELAYS.len() as u8,
            _ => return false,
        }
        true
    }

    /// A sneaking screwdriver: the gate's next variant (`setPartRotation`, second).
    pub fn next_variant(&mut self) -> bool {
        let order: &[u8] = match self.kind {
            RsLatch => &[0, 1, 2, 3],
            Nor | Or | Nand | And => &[0, 1, 2, 4, 6, 5, 3],
            Inverter => &[0, 1, 8, 4, 12, 5, 9],
            Buffer => &[0, 1, 4, 5],
            LightSensor => &[0, 1, 2, 3],
            Multiplexer | TransparentLatch | Sequencer | StateCell | Counter | BusTransceiver => {
                &[0, 1]
            }
            _ => return false,
        };
        let at = order.iter().position(|&d| d == self.dead).unwrap_or(0);
        self.dead = order[(at + 1) % order.len()];
        if self.kind == RsLatch {
            (self.power, self.active, self.powered) = (0, false, false);
        }
        true
    }

    fn elapsed(&mut self, now: i64, set: &Settings) -> bool {
        self.start = self.start.min(now);
        self.start + set.interval.max(MIN_INTERVAL) <= now
    }

    /// An earlier tick already waiting stays.
    fn schedule(&mut self, ticks: i64, now: i64) {
        let at = now + ticks;
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
    }

    fn changed(&mut self, seen: &Seen) {
        let now = seen.now;
        match self.kind {
            RsLatch if self.dead < 2 => self.latch_changed(seen),
            RsLatch => self.latch2_changed(seen),
            PulseFormer => {
                let on = seen.power & BACK != 0;
                if self.active {
                    self.active = on;
                } else if !self.powered && on {
                    self.powered = true;
                    self.schedule(2, now);
                }
            }
            ToggleLatch => self.toggle_changed(seen),
            Repeater => self.repeater_changed(seen),
            Synchronizer => {
                let ps = seen.power & 7;
                let rising = ps & !self.power;
                self.power = ps;
                let before = (self.active, self.disabled);
                if ps & BACK != 0 {
                    if !self.powered {
                        (self.active, self.disabled) = (false, false);
                    }
                } else {
                    self.active |= rising & RIGHT != 0;
                    self.disabled |= rising & LEFT != 0;
                }
                if before != (self.active, self.disabled) {
                    self.schedule(2, now);
                }
            }
            Randomizer => self.random_changed(seen),
            Timer => {
                let ps = seen.power & 7;
                self.power = ps;
                if self.powered {
                    if self.disabled && ps == 0 {
                        (self.powered, self.disabled) = (false, false);
                        self.start = now;
                    }
                } else if self.disabled && ps == 0 {
                    self.disabled = false;
                    self.start = now;
                } else if ps != 0 {
                    self.disabled = true;
                }
            }
            StateCell => {
                let ps = seen.power & 7;
                self.power = ps;
                let hold = ps & if self.dead == 0 { 3 } else { 6 } != 0;
                if self.disabled && !hold {
                    self.disabled = false;
                    self.start = now;
                } else if hold {
                    self.disabled = true;
                }
                if !self.active && !self.powered && ps & BACK != 0 {
                    self.powered = true;
                    self.schedule(2, now);
                }
            }
            Sequencer => {}
            Counter => self.counter_changed(seen),
            _ => self.simple_changed(seen),
        }
    }

    fn ticked(&mut self, seen: &Seen, set: &Settings) {
        let now = seen.now;
        match self.kind {
            RsLatch if self.dead < 2 => self.latch_ticked(seen),
            RsLatch => {
                if self.power == 0 {
                    self.power = if seen.roll & 1 == 0 { RIGHT } else { LEFT };
                }
                self.power = self.latch2_next();
                self.latch2_changed(seen);
            }
            PulseFormer => {
                if self.powered {
                    self.powered = false;
                    self.active = seen.power & BACK != 0;
                }
            }
            ToggleLatch => {
                if self.active {
                    self.powered = !self.powered;
                    self.active = false;
                }
                self.toggle_changed(seen);
            }
            Repeater => {
                if self.active {
                    self.powered = !self.powered;
                    self.active = false;
                }
                self.repeater_changed(seen);
            }
            Synchronizer => {
                if self.active && self.disabled && !self.powered {
                    (self.powered, self.active, self.disabled) = (true, false, false);
                    self.schedule(2, now);
                } else {
                    self.powered = false;
                }
            }
            Randomizer => {
                if self.power & BACK != 0 {
                    self.disabled = seen.roll & 1 != 0;
                    self.active = seen.roll & 2 != 0;
                    self.powered = seen.roll & 4 != 0;
                    self.random_changed(seen);
                    if self.power & BACK != 0 {
                        self.schedule(4, now);
                    }
                }
            }
            Timer => {
                let ps = seen.power & 7;
                self.power = ps;
                if self.powered {
                    if !self.disabled {
                        if ps == 0 {
                            self.powered = false;
                        } else {
                            self.disabled = true;
                            self.schedule(2, now);
                        }
                        self.start = now;
                    } else {
                        self.powered = false;
                        if ps == 0 {
                            self.disabled = false;
                            self.start = now;
                        }
                    }
                } else if self.disabled && ps == 0 {
                    self.disabled = false;
                    self.start = now;
                } else if ps != 0 {
                    self.disabled = true;
                }
            }
            StateCell => {
                if self.powered {
                    self.powered = false;
                    self.active = !self.active;
                    if self.active {
                        self.start = now;
                    }
                }
            }
            Counter => {
                let (up, down) = match self.dead {
                    0 => (self.active, self.disabled),
                    _ => (self.disabled, self.active),
                };
                (self.active, self.disabled) = (false, false);
                let add = if up { set.up } else { 0 } - if down { set.down } else { 0 };
                self.count = (self.count + add).max(0).min(set.max);
                self.counter_changed(seen);
            }
            LightSensor => {
                self.active = seen.light > self.dead * 4;
                self.powered = self.active;
            }
            Sequencer => {}
            _ => {
                self.powered = self.wants();
                self.simple_changed(seen);
            }
        }
    }

    /// Whether a plain gate's inputs call for its output (`simpleWantsPower`).
    fn wants(&self) -> bool {
        let ps = self.power;
        match self.kind {
            Nor => ps & 7 & !self.dead == 0,
            Or => ps & !self.dead != 0,
            Nand => ((ps & 7) | self.dead) < 7,
            And => ps | self.dead == 7,
            Xnor => ps & 5 == 5 || ps & 5 == 0,
            Xor => ps & 5 == 4 || ps & 5 == 1,
            Inverter | InvertCell => ps & BACK == 0,
            Buffer | NonInvertCell | BusTransceiver => ps & BACK != 0,
            // The back picks between the sides.
            Multiplexer if self.dead == 0 => ps & 3 == 1 || ps & 6 == 6,
            Multiplexer => ps & 3 == 3 || ps & 6 == 4,
            // The back lets the data through, and holds it when it falls.
            TransparentLatch if ps & BACK == 0 => self.powered,
            TransparentLatch if self.dead == 0 => ps & LEFT != 0,
            TransparentLatch => ps & RIGHT != 0,
            LightSensor => self.active,
            _ => false,
        }
    }

    fn simple_changed(&mut self, seen: &Seen) {
        self.power = seen.power & 7;
        if self.kind != NullCell && self.wants() != self.powered {
            self.schedule(2, seen.now);
        }
    }

    fn latch_changed(&mut self, seen: &Seen) {
        let ps = seen.power & 5;
        if self.disabled && !self.active || ps == self.power {
            return;
        }
        self.power = ps;
        if self.active {
            self.disabled = ps == 5;
        } else if ps == 1 && self.powered || ps == 4 && !self.powered || ps == 5 {
            self.powered = !self.powered;
            self.active = true;
            self.disabled = ps == 5;
            self.schedule(2, seen.now);
        }
    }

    fn latch_ticked(&mut self, seen: &Seen) {
        if self.active {
            self.active = false;
            if self.disabled {
                self.schedule(2, seen.now);
            }
        } else if self.disabled {
            self.power = seen.power & 5;
            if self.power == 5 {
                self.schedule(4, seen.now);
                return;
            }
            self.disabled = false;
            self.powered = match self.power {
                1 => false,
                4 => true,
                _ => seen.roll & 1 == 0,
            };
        }
    }

    /// The latches whose sides are only inputs, and the back and front their outputs.
    fn latch2_next(&self) -> u8 {
        let ps = self.power & 5;
        if ps == 0 {
            return self.power;
        }
        let (by_right, by_left) = match self.dead {
            2 => (FRONT, BACK),
            _ => (BACK, FRONT),
        };
        let mut next = ps | BACK | FRONT;
        if ps & RIGHT != 0 {
            next &= !by_right;
        }
        if ps & LEFT != 0 {
            next &= !by_left;
        }
        next
    }

    fn latch2_changed(&mut self, seen: &Seen) {
        self.power = (self.power & (BACK | FRONT)) | (seen.power & 5);
        // Let go of, it keeps the output it has; only one that never had any draws lots.
        if self.latch2_next() != self.power || self.power == 0 {
            self.schedule(2, seen.now);
        }
    }

    fn toggle_changed(&mut self, seen: &Seen) {
        let ps = seen.power & 5;
        let rising = ps & !self.power;
        self.active |= rising == 1 || rising == 4;
        self.power = ps;
        if self.active {
            self.schedule(2, seen.now);
        }
    }

    fn repeater_changed(&mut self, seen: &Seen) {
        if self.active {
            return;
        }
        self.power = seen.power & BACK;
        if (self.power != 0) != self.powered {
            self.active = true;
            let delay = DELAYS[usize::from(self.dead).min(DELAYS.len() - 1)];
            self.schedule(delay, seen.now);
        }
    }

    fn random_changed(&mut self, seen: &Seen) {
        let rising = seen.power & !self.power;
        self.power = seen.power;
        if rising & BACK != 0 {
            self.schedule(2, seen.now);
        }
    }

    fn counter_changed(&mut self, seen: &Seen) {
        let ps = seen.power & 5;
        let rising = ps & !self.power;
        self.active |= rising & RIGHT != 0;
        self.disabled |= rising & LEFT != 0;
        self.power = ps;
        if self.active || self.disabled {
            self.schedule(2, seen.now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Bench {
        gate: Gate,
        set: Settings,
        now: i64,
        light: u8,
    }

    impl Bench {
        fn new(kind: LogicGateKind) -> Self {
            let (gate, set) = (Gate::new(kind), Settings::of(kind));
            Self {
                gate,
                set,
                now: 1000,
                light: 0,
            }
        }

        /// Holds the inputs for `ticks` and gives the output of each.
        fn run(&mut self, power: u8, ticks: usize) -> Vec<u8> {
            let step = |_| {
                let (now, light) = (self.now, self.light);
                let seen = Seen {
                    power,
                    now,
                    light,
                    roll: 5,
                };
                self.gate.step(&seen, &self.set);
                self.now += 1;
                self.gate.out(&self.set)
            };
            (0..ticks).map(step).collect()
        }

        fn settle(&mut self, power: u8) -> u8 {
            self.run(power, 6)[5]
        }
    }

    fn table(kind: LogicGateKind, dead: u8) -> Vec<u8> {
        (0..8)
            .map(|power| {
                let mut b = Bench::new(kind);
                b.gate.dead = dead;
                b.settle(power) & FRONT
            })
            .map(|out| out / FRONT)
            .collect()
    }

    #[test]
    fn sides_go_round_from_the_back() {
        use Direction::*;
        // Its back to the west, it faces east: north is on its left.
        assert_eq!(
            [West, North, East, South].map(|d| side(West, d)),
            [BACK, LEFT, FRONT, RIGHT]
        );
        assert_eq!(
            [South, West, North, East].map(|d| side(South, d)),
            [BACK, LEFT, FRONT, RIGHT]
        );
        assert_eq!(side(West, Up), 0);
    }

    #[test]
    fn a_block_signals_only_where_it_puts_out() {
        use Direction::*;
        let state = |text: &'static str| {
            move |key: &str| {
                let mut pairs = text.split(',').filter_map(|p| p.split_once('='));
                pairs.find(|(k, _)| *k == key).map(|(_, v)| v.to_string())
            }
        };
        let gives = |id: &str, text, face| gives_signal(id, state(text), face);
        let not = "facing=west,powered=true,sides=5";
        let out = [East, North, South, West].map(|d| gives("rustpower_2:not_gate", not, d));
        assert_eq!(out, [true, true, true, false]);
        let cell = "facing=west,powered=true,sides=0,lit=true";
        let out = [East, North, South, West].map(|d| gives("rustpower_2:null_cell", cell, d));
        assert_eq!(out, [true, false, false, true]);
        assert!(gives(
            "minecraft:repeater",
            "facing=west,powered=true",
            East
        ));
        assert!(!gives(
            "minecraft:repeater",
            "facing=west,powered=true",
            West
        ));
        assert!(!gives(
            "minecraft:repeater",
            "facing=west,powered=true",
            North
        ));
        assert!(gives("minecraft:lever", "powered=true", Up));
        assert!(!gives("minecraft:oak_door", "powered=true", Up));
        assert!(gives("rustpower_2:manager", "triggered=true", Up));
        assert!(!gives("rustpower_2:frame_motor", "powered=true", Up));
        assert_eq!([6000, 18000].map(|t| sky_darken(t, 0.0, 0.0)), [0, 11]);
    }

    #[test]
    fn plain_gates_follow_their_truth_tables() {
        // Inputs count up through right (1), back (2) and left (4).
        assert_eq!(table(Nor, 0), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(table(Or, 0), [0, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(table(Nand, 0), [1, 1, 1, 1, 1, 1, 1, 0]);
        assert_eq!(table(And, 0), [0, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(table(Xnor, 0), [1, 0, 1, 0, 0, 1, 0, 1]);
        assert_eq!(table(Xor, 0), [0, 1, 0, 1, 1, 0, 1, 0]);
        // With the back off it follows the right, with it on the left.
        assert_eq!(table(Multiplexer, 0), [0, 1, 0, 0, 0, 1, 1, 1]);
        // An and gate without its back input.
        assert_eq!(table(And, BACK), [0, 0, 0, 0, 0, 1, 0, 1]);
    }

    #[test]
    fn a_gate_answers_two_ticks_later() {
        let mut b = Bench::new(Buffer);
        assert_eq!(b.run(BACK, 4), [0, 0, 13, 13]);
        assert_eq!(b.run(0, 4), [13, 13, 0, 0]);
        let mut b = Bench::new(Inverter);
        assert_eq!(b.settle(0), RIGHT | LEFT | FRONT);
        assert!(b.gate.next_variant());
        assert_eq!(b.settle(0), LEFT | FRONT);
    }

    #[test]
    fn a_repeater_waits_its_delay() {
        let mut b = Bench::new(Repeater);
        assert!(b.gate.click() && b.gate.click());
        assert_eq!(b.run(BACK, 8), [0, 0, 0, 0, 0, 0, 8, 8]);
        // A short pulse is stretched, not lost.
        let mut b = Bench::new(Repeater);
        b.gate.dead = 3;
        b.run(BACK, 1);
        assert_eq!(b.run(0, 20).iter().filter(|&&o| o == FRONT).count(), 8);
    }

    #[test]
    fn the_rs_latch_keeps_the_side_last_set() {
        let mut b = Bench::new(RsLatch);
        assert_eq!(b.settle(0), RIGHT | BACK);
        assert_eq!(b.settle(LEFT), LEFT | FRONT);
        assert_eq!(b.settle(0), LEFT | FRONT);
        assert_eq!(b.settle(RIGHT), RIGHT | BACK);
        assert_eq!(b.settle(0), RIGHT | BACK);
        // Both at once: nothing until one lets go.
        assert_eq!(b.settle(RIGHT | LEFT), 0);
        assert_eq!(b.run(LEFT, 10)[9], LEFT | FRONT);
        // Its third form puts out only at the back and front.
        b.gate.next_variant();
        b.gate.next_variant();
        assert_eq!(b.settle(RIGHT), BACK);
        assert_eq!(b.settle(0), BACK);
        assert_eq!(b.settle(LEFT), FRONT);
    }

    #[test]
    fn latches_and_pulses() {
        let mut b = Bench::new(ToggleLatch);
        assert_eq!(b.settle(0), FRONT);
        assert_eq!(b.settle(RIGHT), BACK);
        assert_eq!(b.settle(0), BACK);
        assert_eq!(b.settle(LEFT), FRONT);
        assert!(b.gate.click());
        assert_eq!(b.settle(LEFT), BACK);

        let mut b = Bench::new(PulseFormer);
        assert_eq!(b.run(BACK, 6), [8, 8, 0, 0, 0, 0]);
        b.settle(0);
        assert_eq!(b.run(BACK, 3), [8, 8, 0]);

        let mut b = Bench::new(TransparentLatch);
        assert_eq!(b.settle(LEFT), 0);
        assert_eq!(b.settle(LEFT | BACK), RIGHT | FRONT);
        assert_eq!(b.settle(0), RIGHT | FRONT);
        assert_eq!(b.settle(BACK), 0);

        let mut b = Bench::new(Synchronizer);
        assert_eq!(b.settle(LEFT), 0);
        assert!(b.run(RIGHT, 6).contains(&FRONT));
        b.settle(0);
        b.settle(LEFT);
        b.settle(BACK);
        assert!(!b.run(RIGHT, 8).contains(&FRONT));
    }

    #[test]
    fn a_timer_ticks_every_interval_and_two() {
        let mut b = Bench::new(Timer);
        let out = b.run(0, 200);
        let rises: Vec<usize> = (1..200)
            .filter(|&i| out[i] != 0 && out[i - 1] == 0)
            .collect();
        assert!(rises.windows(2).all(|w| w[1] - w[0] == 40), "{rises:?}");
        assert!(out.contains(&(RIGHT | LEFT | FRONT)));
        // Any input stops it.
        b.run(LEFT, 5);
        assert!(b.run(LEFT, 100).iter().all(|&o| o == 0));
    }

    #[test]
    fn a_sequencer_goes_round() {
        let mut b = Bench::new(Sequencer);
        b.set.interval = 10;
        let mut out = b.run(0, 40);
        out.dedup();
        assert_eq!(out, [FRONT, RIGHT, BACK, LEFT]);
    }

    #[test]
    fn a_state_cell_runs_once_its_back_lets_go() {
        let mut b = Bench::new(StateCell);
        assert_eq!(b.settle(0), 0);
        assert_eq!(b.settle(BACK), LEFT);
        // Held, it waits.
        assert!(b.run(BACK, 100).iter().all(|&o| o == LEFT));
        let out = b.run(0, 60);
        assert_eq!(out.iter().filter(|&&o| o == FRONT).count(), 2);
        assert_eq!((out[30], out[59]), (LEFT, 0));
    }

    #[test]
    fn a_counter_shows_empty_and_full() {
        let mut b = Bench::new(Counter);
        b.set.max = 2;
        assert_eq!(b.settle(0), BACK);
        assert_eq!(b.settle(RIGHT), 0);
        b.settle(0);
        assert_eq!(b.settle(RIGHT), FRONT);
        b.settle(0);
        assert_eq!((b.settle(RIGHT), b.gate.count), (FRONT, 2));
        assert_eq!((b.settle(LEFT), b.gate.count), (0, 1));
    }

    #[test]
    fn a_transceiver_opens_each_way_by_its_side() {
        let mut t = Transceiver::default();
        let run = |t: &mut Transceiver, behind, ahead, power, swapped| {
            for _ in 0..4 {
                t.step(behind, ahead, power, swapped);
            }
            (t.front, t.back)
        };
        assert_eq!(run(&mut t, 5, 8, 0, false), (0, 0));
        assert_eq!(run(&mut t, 5, 8, RIGHT, false), (5, 0));
        assert_eq!(run(&mut t, 5, 8, LEFT, false), (0, 8));
        assert_eq!(run(&mut t, 5, 8, RIGHT, true), (0, 8));
        assert_eq!((t.lines(FRONT), t.lines(BACK), t.lines(LEFT)), (0, 8, 0));
        // Open both ways it keeps what it heard; closing one side lets go.
        run(&mut t, 5, 0, LEFT | RIGHT, false);
        assert_eq!(run(&mut t, 0, 0, LEFT | RIGHT, false).0 & 5, 5);
        assert_eq!(run(&mut t, 0, 0, LEFT, false), (0, 0));
    }

    #[test]
    fn light_and_chance() {
        let mut b = Bench::new(LightSensor);
        b.run(0, 20);
        assert_eq!(b.gate.out(&b.set), 0);
        b.light = 5;
        assert_eq!(b.run(0, 20)[19], FRONT);
        b.gate.next_variant();
        b.gate.next_variant();
        assert_eq!(b.run(0, 20)[19], 0);
        // The roll here is 0b101: left and front.
        assert_eq!(Bench::new(Randomizer).settle(BACK), LEFT | FRONT);
        assert_eq!(Bench::new(Randomizer).settle(LEFT), 0);
    }

    #[test]
    fn every_output_has_a_block_state() {
        let ids = [
            ("rs_latch", RsLatch),
            ("nor_gate", Nor),
            ("or_gate", Or),
            ("nand_gate", Nand),
            ("and_gate", And),
            ("xnor_gate", Xnor),
            ("xor_gate", Xor),
            ("pulse_former", PulseFormer),
            ("toggle_latch", ToggleLatch),
            ("not_gate", Inverter),
            ("buffer_gate", Buffer),
            ("multiplexer", Multiplexer),
            ("repeater", Repeater),
            ("synchronizer", Synchronizer),
            ("randomizer", Randomizer),
            ("transparent_latch", TransparentLatch),
            ("light_sensor", LightSensor),
            ("timer", Timer),
            ("sequencer", Sequencer),
            ("state_cell", StateCell),
            ("counter", Counter),
            ("null_cell", NullCell),
            ("invert_cell", InvertCell),
            ("non_invert_cell", NonInvertCell),
        ];
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/content/data/rustpower_2/horizon/block"
        );
        for (id, kind) in ids {
            let json = std::fs::read_to_string(format!("{dir}/{id}.json")).unwrap();
            let json: serde_json::Value = serde_json::from_str(&json).unwrap();
            let has = |key: &str, value: &str| {
                json["state_properties"][key]["values"]
                    .as_array()
                    .is_some_and(|v| v.iter().any(|v| *v == *value))
            };
            if is_cell(kind) {
                assert!(has("sides", "5"), "{id}");
                continue;
            }
            for first in 0..8 {
                for second in 0..8 {
                    let mut b = Bench::new(kind);
                    loop {
                        for (power, ticks) in [(first, 50), (second, 12)] {
                            for _ in 0..ticks {
                                b.run(power, 1);
                                let look = b.gate.look_name(&b.set).unwrap();
                                assert!(has("look", &look), "{id} looks like {look}");
                            }
                        }
                        if !b.gate.next_variant() || b.gate.dead == 0 {
                            break;
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn wires_join_by_colour() {
        let wire = |id: &str, color: &str| {
            Wire::of(&format!("rustpower_2:{id}"), || Some(color.into())).unwrap()
        };
        let red = wire("wire_red_alloy", "");
        let (white, blue) = (
            wire("wire_insulated", "white"),
            wire("wire_insulated", "blue"),
        );
        let plain = wire("wire_bundled", "none");
        let (green, pink) = (wire("wire_bundled", "green"), wire("wire_bundled", "pink"));
        assert_eq!(blue, Wire::Insulated(11));
        assert_eq!(plain, wire("cable_jacketed", ""));
        // Red alloy takes every colour, one colour not another, and no bare wire a cable.
        assert!(red.joins(white) && blue.joins(red) && blue.joins(blue));
        assert!(!white.joins(blue) && !red.joins(plain) && !plain.joins(red));
        // Plain cable takes every cable.
        assert!(plain.joins(green) && green.joins(plain) && !green.joins(pink));
        // A colour goes in its own line and comes out in its own wire only.
        assert_eq!(blue.passes(None, green), Some(Some(11)));
        assert_eq!(green.passes(Some(11), plain), Some(Some(11)));
        assert_eq!(plain.passes(Some(11), blue), Some(None));
        assert_eq!(plain.passes(Some(11), white), None);
        assert_eq!(Wire::of("minecraft:stone", || None), None);
    }

    #[test]
    fn rain_alone_does_not_end_the_day() {
        assert!(is_daytime(6000, 0.0, 0.0) && is_daytime(6000, 1.0, 0.0));
        assert!(!is_daytime(6000, 1.0, 1.0));
        assert!(!is_daytime(18000, 0.0, 0.0));
    }

    #[test]
    fn only_what_moves_clicks() {
        let heard = |kind, power: &dyn Fn(i64) -> u8| {
            let set = Settings::of(kind);
            let mut gate = Gate::new(kind);
            let mut clicks = 0;
            for now in 1..=100 {
                let was = gate.clone();
                let seen = Seen {
                    power: power(now),
                    now,
                    light: 0,
                    roll: 1,
                };
                gate.step(&seen, &set);
                clicks += i32::from(gate.clicked(&was));
            }
            clicks
        };
        let pulses = |now: i64| if now % 20 < 10 { LEFT } else { 0 };
        assert!(heard(Timer, &|_| 0) >= 2, "each time it fires");
        assert_eq!(heard(Timer, &|_| BACK), 0, "held");
        assert!(heard(ToggleLatch, &pulses) >= 4);
        assert_eq!(heard(Counter, &pulses), 0, "at none already");
        let up = |now: i64| if now % 20 < 10 { RIGHT } else { 0 };
        assert!(heard(Counter, &up) >= 4);
        assert_eq!(heard(And, &pulses), 0);
        // Over to one side, once.
        assert!(heard(RsLatch, &|_| LEFT) + heard(RsLatch, &|_| RIGHT) >= 1);
        assert!(heard(RsLatch, &|_| LEFT) <= 1);
    }

    #[test]
    fn a_transceivers_lamps_show_what_it_passes() {
        let t = Transceiver {
            front: 0x8001,
            back: 0x0030,
            wait: 0,
        };
        assert_eq!(t.lamps(false), [([6, 4], 3), ([6, 10], 1), ([8, 12], 8)]);
        assert_eq!(t.lamps(true), [([6, 2], 1), ([8, 4], 8), ([6, 12], 3)]);
        assert!(Transceiver::default().lamps(false).is_empty());
    }

    #[test]
    fn posts_stand_where_the_high_wire_ends() {
        use Direction::*;
        assert_eq!(posts(North, |_| None), 3);
        // A gate facing south has the east on its left.
        assert_eq!(side(North, East), LEFT);
        assert_eq!(posts(North, |d| (d == East).then_some(South)), 2);
        assert_eq!(posts(North, |d| (d == West).then_some(North)), 1);
        assert_eq!(posts(North, |_| Some(East)), 3, "lying across");
        assert_eq!(posts(North, |_| Some(North)), 0);
    }
}
