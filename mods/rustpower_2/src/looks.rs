//! How a gate looks in each of its states: the wafer's sprite, its torches and what stands on it
//! (`RenderLogicSimple`, `RenderLogicPointer`, `RenderLogicStorage`). A gate block's `look` state
//! names one; `gate_looks.json` lists them all for the models (gen_content.py).
//!
//! Places are the original's: `x` towards the front, `z` to the right, from the middle.

use crate::logic::{Gate, Settings, BACK, FRONT, LEFT, RIGHT};
use crate::LogicGateKind::{self, *};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Torch {
    /// Along the front, up and to the right.
    pub at: [f32; 3],
    /// How much of the torch shows.
    pub height: f32,
    pub lit: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Look {
    /// The sprite: 0 to 255 in logic1.png, then logic2.png, then sensor1.png.
    pub wafer: u16,
    pub torches: Vec<Torch>,
    /// Chips: along the front, to the right, and their sprite in logic1.png.
    pub chips: Vec<(f32, f32, u8)>,
    /// The toggle latch's lever, thrown or not.
    pub lever: Option<bool>,
    /// The light sensor's panel, one for each threshold.
    pub panel: Option<u8>,
    /// Where a pointer turns: along the front and to the right.
    pub pointer: Option<(f32, f32)>,
}

type Places = &'static [(f32, f32, f32, f32)];

const LATCH: Places = &[(-0.3, -0.15, 0.0, 0.8), (0.3, -0.15, 0.0, 0.8)];
const LATCH_2: Places = &[(-0.281, -0.15, -0.0938, 0.8), (0.281, -0.15, 0.0938, 0.8)];
const LATCH_3: Places = &[(-0.281, -0.15, 0.0938, 0.8), (0.281, -0.15, -0.0938, 0.8)];
const NOR: Places = &[(-0.094, -0.25, 0.031, 0.7)];
const OR: Places = &[(-0.094, -0.25, 0.031, 0.7), (0.28, -0.15, 0.0, 0.8)];
const AND: Places = &[
    (-0.031, -0.25, 0.22, 0.7),
    (-0.031, -0.25, 0.0, 0.7),
    (-0.031, -0.25, -0.22, 0.7),
    (0.28, -0.15, 0.0, 0.8),
];
const XNOR: Places = &[
    (-0.031, -0.25, 0.22, 0.7),
    (-0.031, -0.25, -0.22, 0.7),
    (-0.28, -0.25, 0.0, 0.7),
    (0.28, -0.15, 0.0, 0.8),
];
const PULSE: Places = &[
    (-0.09, -0.25, -0.22, 0.7),
    (-0.09, -0.25, 0.22, 0.7),
    (0.28, -0.15, 0.0, 0.8),
];
const TOGGLE: Places = &[(0.28, -0.25, -0.22, 0.7), (-0.28, -0.25, -0.22, 0.7)];
const NOT: Places = &[(-0.031, -0.25, 0.031, 0.7)];
const BUFFER: Places = &[(0.281, -0.15, 0.031, 0.8), (-0.094, -0.25, 0.031, 0.7)];
const MUX: Places = &[
    (-0.031, -0.25, 0.22, 0.7),
    (-0.031, -0.25, -0.22, 0.7),
    (-0.156, -0.25, 0.031, 0.7),
    (0.28, -0.15, 0.0, 0.8),
];
const MUX_2: Places = &[
    (-0.031, -0.25, 0.22, 0.7),
    (-0.031, -0.25, -0.22, 0.7),
    (-0.156, -0.25, -0.031, 0.7),
    (0.28, -0.15, 0.0, 0.8),
];
const SYNC: Places = &[(0.28, -0.25, 0.0, 0.7)];
const D_LATCH: Places = &[
    (-0.28, -0.25, -0.219, 0.7),
    (0.031, -0.25, -0.219, 0.7),
    (0.031, -0.25, -0.031, 0.7),
    (0.031, -0.15, 0.281, 0.8),
    (0.281, -0.15, -0.094, 0.8),
];
const D_LATCH_2: Places = &[
    (-0.28, -0.25, 0.219, 0.7),
    (0.031, -0.25, 0.219, 0.7),
    (0.031, -0.25, 0.031, 0.7),
    (0.031, -0.15, -0.281, 0.8),
    (0.281, -0.15, 0.094, 0.8),
];
const SEQUENCER: Places = &[
    (0.0, 0.125, 0.0, 1.0),
    (0.0, -0.3, 0.3, 0.6),
    (-0.3, -0.3, 0.0, 0.6),
    (0.0, -0.3, -0.3, 0.6),
    (0.3, -0.3, 0.0, 0.6),
];
const TIMER: Places = &[(0.0, 0.125, 0.0, 1.0), (0.3, -0.3, 0.0, 0.6)];
const CELL: Places = &[(0.0, 0.125, 0.25, 1.0), (0.281, -0.3, 0.156, 0.6)];
const CELL_2: Places = &[(0.0, 0.125, -0.25, 1.0), (0.281, -0.3, -0.156, 0.6)];
const COUNTER: Places = &[
    (0.0, 0.125, 0.188, 1.0),
    (0.3, -0.3, 0.0, 0.6),
    (-0.3, -0.3, 0.0, 0.6),
];

/// `bits` without those of `cut`, the rest moved together (`PowerLib.cutBits`).
fn cut_bits(bits: u8, cut: u8) -> u16 {
    let kept = (0..8).filter(|i| cut >> i & 1 == 0);
    kept.enumerate()
        .map(|(to, from)| u16::from(bits >> from & 1) << to)
        .sum()
}

/// Which of the gate's stored power its wafer shows.
fn shown(kind: LogicGateKind, dead: u8) -> u8 {
    match kind {
        RsLatch if dead > 1 => 15,
        RsLatch | Xnor | Xor | ToggleLatch | Counter => RIGHT | LEFT,
        Nor | Or | Nand | And => 7 & !dead,
        Inverter | Buffer | Repeater | Randomizer => BACK,
        Multiplexer | Synchronizer | Timer | StateCell => 7,
        TransparentLatch if dead == 0 => BACK | LEFT,
        TransparentLatch | Sequencer => BACK | RIGHT,
        _ => 0,
    }
}

impl Gate {
    /// What the gate looks like; None for the array cells and the bus transceiver, whose models
    /// are their own.
    pub fn look(&self, set: &Settings) -> Option<Look> {
        let (dead, on) = (self.dead, self.powered);
        let (active, disabled) = (self.active, self.disabled);
        let ps = self.power & shown(self.kind, dead);
        let bit = |yes: bool, value: u16| if yes { value } else { 0 };
        let has = |side: u8| ps & side != 0;
        let p = u16::from(ps);
        // The first sprite for each set of inputs left out.
        let cut =
            |first: [u16; 7], bits: u8| first[usize::from(dead.min(6))] + cut_bits(bits, dead);
        let wafer = match self.kind {
            RsLatch if dead < 2 => {
                let wires = bit(has(RIGHT), 1) | bit(has(LEFT), 2);
                let own = bit(!disabled || active, if on { 2 } else { 1 });
                24 + bit(dead == 1, 4) + (wires | own)
            }
            RsLatch => 96 + bit(dead == 3, 16) + p,
            Nor => cut(
                [272, 288, 296, 312, 304, 316, 320],
                ps | if on { FRONT } else { 0 },
            ),
            Or => cut([376, 384, 388, 416, 392, 418, 420], ps),
            Nand => cut(
                [336, 352, 360, 324, 368, 328, 332],
                ps | if on { FRONT } else { 0 },
            ),
            And => cut([400, 408, 412, 422, 396, 424, 426], ps),
            Xnor => 128 + (p & 1) + ((p & 4) >> 1),
            Xor => 132 + (bit(on, 4) | (p & 12) >> 1 | p & 1),
            PulseFormer => match (on, active) {
                (true, false) => 6,
                (false, true) => 7,
                _ => 5,
            },
            ToggleLatch => 140 + (p & 1) + (p >> 1 & 2),
            Inverter if dead == 0 => 432 + (p | bit(on, 13)),
            Buffer if dead == 0 => 496 + (p | bit(on, 5)),
            Inverter | Buffer => {
                let left_out = cut_bits(dead, BACK);
                let (lit, dark) = if self.kind == Inverter {
                    (478, [432, 448, 456, 472, 464, 476, 428])
                } else {
                    (256, [496, 504, 508, 257, 257, 257, 257])
                };
                if on {
                    lit + (left_out << 1) + (p >> 1)
                } else {
                    dark[usize::from(left_out.min(6))] + cut_bits(ps, dead)
                }
            }
            Multiplexer => 144 + bit(dead > 0, 8) + p,
            Repeater => 492 + (p >> 1) + bit(!on, 2),
            Synchronizer => 160 + p + bit(active, 8) + bit(disabled, 16),
            Randomizer => 192 + (p | bit(active, 1) | bit(on, 4) | bit(disabled, 8)),
            TransparentLatch if dead > 0 => 216 + p + bit(on, 4),
            TransparentLatch => 208 + (p >> 1) + bit(on, 4),
            LightSensor => 513 + bit(on, 1),
            Timer => 16 + (p | bit(on, 5)),
            Sequencer => 3 + bit(dead == 1, 1),
            StateCell => {
                let out = if dead > 0 { 1 } else { 4 };
                32 + (bit(dead > 0, 32)
                    | p
                    | bit(active && on, 8)
                    | bit(!active || on || disabled, 16)
                    | bit(active && !on, out))
            }
            Counter => 224 + bit(dead > 0, 4) + (p & 1) + ((p & 4) >> 1),
            _ => return None,
        };
        let lone = match ps & 5 {
            0 => 4,
            RIGHT => 2,
            LEFT => 1,
            _ => 0,
        };
        let (places, lit): (Places, u16) = match self.kind {
            RsLatch if dead > 1 => (
                if dead == 2 { LATCH_2 } else { LATCH_3 },
                bit(has(BACK), 1) | bit(has(FRONT), 2),
            ),
            RsLatch if disabled || active => (LATCH, 0),
            RsLatch => (LATCH, if (dead == 1) == on { 1 } else { 2 }),
            Nor => (NOR, bit(on, 1)),
            Or => (OR, bit(ps == 0, 1) | bit(on, 2)),
            Nand => (&AND[..3], u16::from(!(self.power | dead) & 7)),
            And => (AND, u16::from(!(self.power | dead) & 7) | bit(on, 8)),
            Xnor => (XNOR, lone | bit(on, 8)),
            Xor => (&XNOR[..3], lone),
            PulseFormer => (
                PULSE,
                if on || active { 2 } else { 1 } | bit(on && !active, 4),
            ),
            ToggleLatch => (TOGGLE, if on { 2 } else { 1 }),
            Inverter => (NOT, bit(on, 1)),
            Buffer => (BUFFER, bit(on, 1) | p & 2),
            Multiplexer if dead == 0 => (
                MUX,
                bit(on, 8) | bit(ps & 3 == 0, 1) | bit(ps & 6 == 2, 2) | bit(!has(BACK), 4),
            ),
            Multiplexer => (
                MUX_2,
                bit(on, 8) | bit(ps & 3 == 2, 1) | bit(ps & 6 == 0, 2) | bit(!has(BACK), 4),
            ),
            Repeater => (&[], 0),
            Synchronizer => (SYNC, bit(on, 1)),
            TransparentLatch => {
                let own = if dead == 0 {
                    // Data from the left, held while the back is off.
                    match ps & 6 {
                        2 => 2,
                        6 => 0,
                        _ => 5,
                    }
                } else {
                    match ps & 3 {
                        2 => 2,
                        3 => 0,
                        _ => 5,
                    }
                };
                // With the output on, the last inner torch goes out for the two outer ones.
                let places = if dead == 0 { D_LATCH } else { D_LATCH_2 };
                (places, if on { 24 | own & 3 } else { own })
            }
            Timer => (TIMER, bit(!disabled, 1) | bit(on && !disabled, 2)),
            Sequencer => (SEQUENCER, 1 | 2 << p),
            StateCell => (
                if dead > 0 { CELL_2 } else { CELL },
                bit(active && !on && !disabled, 1) | bit(active && on, 2),
            ),
            Counter => (
                COUNTER,
                1 | bit(self.count == set.max, 2) | bit(self.count == 0, 4),
            ),
            _ => (&[], 0),
        };
        let mut torches: Vec<_> = places
            .iter()
            .enumerate()
            .map(|(i, &(x, y, z, height))| Torch {
                at: [x, y, z],
                height,
                lit: lit >> i & 1 != 0,
            })
            .collect();
        if self.kind == Repeater {
            // The second torch moves with the delay.
            let along = -0.25 + f32::from(dead) * 0.063;
            for (at, lit) in [
                ([0.313, -0.25, -0.125], on),
                ([along, -0.25, 0.25], ps == 0),
            ] {
                torches.push(Torch {
                    at,
                    height: 0.7,
                    lit,
                });
            }
        }
        let chips = match self.kind {
            Synchronizer => vec![
                (-0.125, -0.1875, if disabled { 2 } else { 1 }),
                (-0.125, 0.1875, if active { 2 } else { 1 }),
            ],
            Randomizer => vec![
                (-0.25, -0.25, if disabled { 9 } else { 8 }),
                (-0.25, 0.25, if active { 9 } else { 8 }),
                (0.125, 0.0, if on { 9 } else { 8 }),
            ],
            StateCell => vec![(
                -0.125,
                if dead > 0 { 0.125 } else { -0.125 },
                if active { 2 } else { 1 },
            )],
            _ => Vec::new(),
        };
        Some(Look {
            wafer,
            torches,
            chips,
            lever: (self.kind == ToggleLatch).then_some(on),
            panel: (self.kind == LightSensor).then_some(dead),
            pointer: match self.kind {
                Timer | Sequencer => Some((0.0, 0.0)),
                StateCell => Some((0.0, if dead > 0 { -0.25 } else { 0.25 })),
                Counter => Some((0.0, 0.188)),
                _ => None,
            },
        })
    }

    /// The `look` state of the gate's block: the sides besides the front it puts out on, then what
    /// tells its looks apart. None for a gate without looks.
    pub fn look_name(&self, set: &Settings) -> Option<String> {
        let look = self.look(set)?;
        let sides = self.out(set) & !FRONT;
        let lit: u32 = (look.torches.iter().zip(0..))
            .map(|(t, i)| u32::from(t.lit) << i)
            .sum();
        let dead = match self.kind {
            RsLatch | Multiplexer | Repeater | TransparentLatch | LightSensor | StateCell => {
                self.dead
            }
            _ => 0,
        };
        let chip = look.chips.iter().any(|c| c.2 == 2 || c.2 == 9);
        let extra = dead * 2 + u8::from(chip);
        Some(format!("{sides}_{}_{lit}_{extra}", look.wafer))
    }

    /// Which way the pointer points at `now` and a part of the next tick, in turns to the right of
    /// the front (`getPointerDirection`, `RenderLogicStorage`).
    pub fn pointer_turn(&self, set: &Settings, now: i64, partial: f32) -> Option<f32> {
        let run = |interval: i64| {
            let ticks = (now - self.start) as f32 + partial;
            (ticks / interval.max(1) as f32).clamp(0.0, 1.0)
        };
        Some(match self.kind {
            Timer if self.powered || self.disabled => 0.0,
            Timer => run(set.interval).fract(),
            Sequencer => {
                let round = set.interval.max(1) * 4;
                let turn = ((now + 6000).rem_euclid(round) as f32 + partial) / round as f32;
                (if self.dead == 1 { 1.0 - turn } else { turn }).rem_euclid(1.0)
            }
            StateCell => {
                let way = if self.dead > 0 { -0.2 } else { 0.2 };
                let rest = if self.dead > 0 { 0.25 } else { 0.75 };
                rest + way
                    * match (self.active && !self.disabled, self.powered) {
                        (false, _) => 0.0,
                        (true, true) => 1.0,
                        (true, false) => run(set.interval),
                    }
            }
            Counter => 0.58 + 0.34 * (self.count as f32 / set.max.max(1) as f32),
            _ => return None,
        })
    }

    /// Every look a gate of `kind` can have, by its name.
    pub fn looks(kind: LogicGateKind) -> std::collections::BTreeMap<String, Look> {
        let mut all = std::collections::BTreeMap::new();
        let set = Settings::of(kind);
        let mut gate = Self::new(kind);
        loop {
            for power in 0..16u8 {
                if power & !shown(kind, gate.dead) != 0 {
                    continue;
                }
                for flags in 0..8u8 {
                    for count in [0, 1, set.max] {
                        let mut g = gate.clone();
                        (g.power, g.count) = (power, count);
                        (g.powered, g.active, g.disabled) =
                            (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
                        if let (Some(name), Some(look)) = (g.look_name(&set), g.look(&set)) {
                            all.insert(name, look);
                        }
                    }
                }
            }
            let more = if kind == Repeater {
                gate.click()
            } else {
                gate.next_variant()
            };
            if !more || gate.dead == 0 {
                return all;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GATES: [&str; 21] = [
        "logic_gate",
        "and_gate",
        "or_gate",
        "nand_gate",
        "nor_gate",
        "xor_gate",
        "xnor_gate",
        "not_gate",
        "buffer_gate",
        "multiplexer",
        "repeater",
        "timer",
        "counter",
        "sequencer",
        "pulse_former",
        "toggle_latch",
        "rs_latch",
        "transparent_latch",
        "state_cell",
        "synchronizer",
        "light_sensor",
    ];

    /// `gate_looks.json` is what the models are made from. REGEN=1 writes it.
    #[test]
    fn the_models_know_every_look() {
        let mut all = std::collections::BTreeMap::new();
        for id in GATES.into_iter().chain(["randomizer"]) {
            let kind = crate::logic::kind(&format!("rustpower_2:{id}")).unwrap();
            let looks = Gate::looks(kind);
            println!("{id}: {}", looks.len());
            let new = Gate::new(kind);
            let first = new.look_name(&Settings::of(kind)).unwrap();
            assert!(looks.contains_key(&first), "{id}");
            all.insert(id, serde_json::json!({ "default": first, "looks": looks }));
        }
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/gate_looks.json");
        let text = serde_json::to_string(&all).unwrap() + "\n";
        if std::env::var_os("REGEN").is_some() {
            std::fs::write(file, &text).unwrap();
        }
        assert!(
            std::fs::read_to_string(file).unwrap() == text,
            "gate_looks.json is old: REGEN=1 cargo test the_models_know, then gen_content.py"
        );
    }

    #[test]
    fn pointers_turn() {
        let mut timer = Gate::new(Timer);
        let set = Settings::of(Timer);
        timer.start = 100;
        assert_eq!(timer.pointer_turn(&set, 100, 0.0), Some(0.0));
        assert_eq!(timer.pointer_turn(&set, 119, 0.0), Some(0.5));
        timer.disabled = true;
        assert_eq!(timer.pointer_turn(&set, 119, 0.0), Some(0.0));
        let mut sequencer = Gate::new(Sequencer);
        let set = Settings::of(Sequencer);
        // A step for each interval, and the torch that is lit is the one it points to.
        for (step, side) in [FRONT, RIGHT, BACK, LEFT].into_iter().enumerate() {
            let now = set.interval * 4 * 100 + step as i64 * set.interval - 6000;
            sequencer.step(
                &crate::logic::Seen {
                    power: 0,
                    now,
                    light: 0,
                    roll: 0,
                },
                &set,
            );
            assert_eq!(sequencer.out(&set), side, "step {step}");
            let turn = sequencer.pointer_turn(&set, now, 0.0);
            assert_eq!(turn, Some(step as f32 * 0.25));
        }
        assert_eq!(Gate::new(And).pointer_turn(&set, 0, 0.0), None);
    }

    #[test]
    fn bits_are_cut_as_in_the_original() {
        assert_eq!(cut_bits(0b1111, 0), 15);
        assert_eq!(cut_bits(0b1010, 0b0010), 0b100);
        assert_eq!(cut_bits(0b1101, 0b0101), 0b10);
    }
}
