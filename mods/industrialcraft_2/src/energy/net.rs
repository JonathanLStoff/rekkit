//! `EnergyNet`: which machines a source reaches, and how it shares its packets out.

use super::cable::{join, Kind};
use rekkit_core::frequency::DyeColor;
use rekkit_core::side::Direction;
use std::collections::{HashMap, HashSet, VecDeque};

pub type Pos = [i32; 3];

/// A cable in the world, that is in the net (a powered splitter is not).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cable {
    pub kind: Kind,
    pub color: Option<DyeColor>,
}

/// What the net finds at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Cable(Cable),
    /// It takes energy through the side it was asked for.
    Sink,
    Other,
}

pub trait World {
    /// What is at `pos`, come to through its `side`.
    fn tile(&mut self, pos: Pos, side: Direction) -> Tile;
}

/// The cheapest way from a source to one machine.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub sink: Pos,
    /// The machine's side that the energy comes in by.
    pub side: Direction,
    pub loss: f64,
    pub cables: Vec<(Pos, Kind)>,
}

impl Path {
    fn least(&self, of: impl Fn(Kind) -> i32) -> i32 {
        self.cables
            .iter()
            .map(|&(_, kind)| of(kind))
            .min()
            .unwrap_or(i32::MAX)
    }

    /// Whether `packet` shocks who stands by the way.
    pub fn shocks(&self, packet: i32) -> bool {
        packet > self.least(|kind| kind.numbers().insulation)
    }

    /// The cables that `packet` melts.
    pub fn melted(&self, packet: i32) -> impl Iterator<Item = Pos> + '_ {
        let melts = move |&&(_, kind): &&(Pos, Kind)| packet >= kind.numbers().melts_at;
        self.cables.iter().filter(melts).map(|&(pos, _)| pos)
    }

    /// The energy that `packet` puts through an entity whose box is `low` to `high`: the worst of
    /// the cables within a block of it.
    pub fn shock(&self, packet: i32, low: [f64; 3], high: [f64; 3]) -> i32 {
        let near = |pos: Pos| {
            (0..3).all(|i| high[i] > f64::from(pos[i] - 1) && low[i] < f64::from(pos[i] + 2))
        };
        let near = self.cables.iter().filter(|(pos, _)| near(*pos));
        near.map(|&(_, kind)| packet - kind.numbers().insulation)
            .fold(0, i32::max)
    }

    /// The box in which entities may be shocked.
    pub fn reach(&self) -> Option<(Pos, Pos)> {
        let &(first, _) = self.cables.first()?;
        let grown = self
            .cables
            .iter()
            .fold((first, first), |(low, high), &(pos, _)| {
                (
                    std::array::from_fn(|i| low[i].min(pos[i])),
                    std::array::from_fn(|i| high[i].max(pos[i])),
                )
            });
        Some((grown.0.map(|c| c - 1), grown.1.map(|c| c + 2)))
    }
}

/// The hearts' halves that so much energy costs (`EnergyNet.onTick`).
pub const fn shock_damage(energy: i32) -> i32 {
    (energy + 63) / 64
}

pub fn next(pos: Pos, side: Direction) -> Pos {
    let [x, y, z] = side.offset();
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

#[derive(Clone, Copy)]
struct Seen {
    /// The side it was come to by, which points back.
    side: Direction,
    loss: f64,
    cable: Option<Cable>,
}

/// `discover`: every machine that a source at `from`, giving energy out of `sides`, reaches with
/// some of a packet of `packet` left.
pub fn discover(world: &mut dyn World, from: Pos, sides: &[Direction], packet: i32) -> Vec<Path> {
    let mut seen: HashMap<Pos, Seen> = HashMap::new();
    let mut sinks = Vec::new();
    let mut queue = VecDeque::from([from]);
    let mut queued = HashSet::from([from]);
    while let Some(pos) = queue.pop_front() {
        queued.remove(&pos);
        let here = seen.get(&pos).copied();
        let (loss, color) = here.map_or((0.0, None), |seen| {
            (seen.loss, seen.cable.and_then(|cable| cable.color))
        });
        let out = if pos == from {
            sides
        } else {
            &Direction::ALL[..]
        };
        for &way in out {
            let (at, side) = (next(pos, way), way.opposite());
            if at == from {
                continue;
            }
            let (loss, cable) = match world.tile(at, side) {
                Tile::Other => continue,
                Tile::Sink => (loss, None),
                Tile::Cable(cable) => {
                    let loss = loss + cable.kind.numbers().loss;
                    if !join(color, cable.color) || loss >= f64::from(packet) {
                        continue;
                    }
                    (loss, Some(cable))
                }
            };
            let before = seen.get(&at).map(|seen| seen.loss);
            if before.is_some_and(|before| before <= loss) {
                continue;
            }
            seen.insert(at, Seen { side, loss, cable });
            if cable.is_some() {
                if queued.insert(at) {
                    queue.push_back(at);
                }
            } else if before.is_none() {
                sinks.push(at);
            }
        }
    }
    let path = |&sink: &Pos| {
        let end = seen.get(&sink)?;
        let mut cables = Vec::new();
        let mut at = next(sink, end.side);
        while at != from {
            let step = seen.get(&at)?;
            cables.push((at, step.cable?.kind));
            at = next(at, step.side);
        }
        Some(Path {
            sink,
            side: end.side,
            loss: end.loss.max(0.1),
            cables,
        })
    };
    sinks.iter().filter_map(path).collect()
}

/// The machines at the ends of the paths.
pub trait Sinks {
    /// How much more it wants.
    fn demand(&mut self, path: &Path) -> i32;
    /// Gives it a packet; what it leaves comes back.
    fn inject(&mut self, path: &Path, packet: i32) -> i32;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sent {
    /// What the source keeps of its packet.
    pub left: i32,
    /// The paths that carried energy, by their place in the list, and how much came out of each.
    pub carried: Vec<(usize, i32)>,
}

/// `emitEnergyFrom`: shares `packet` between the machines that want energy, the nearer the more.
/// Only whole EU are lost on the way. `below(n)` is a random number under `n`.
pub fn emit(
    paths: &[Path],
    packet: i32,
    sinks: &mut dyn Sinks,
    mut below: impl FnMut(usize) -> usize,
) -> Sent {
    let mut left = packet;
    let mut wanting: Vec<usize> = (0..paths.len())
        .filter(|&i| paths[i].loss < f64::from(packet) && sinks.demand(&paths[i]) > 0)
        .collect();
    for i in (1..wanting.len()).rev() {
        wanting.swap(i, below(i + 1).min(i));
    }
    // A share is at least one EU.
    wanting.truncate(usize::try_from(packet).unwrap_or(0));
    let mut carried = vec![0; paths.len()];
    while !wanting.is_empty() && left > 0 {
        let weights: f64 = wanting.iter().map(|&i| 1.0 / paths[i].loss).sum();
        let (mut used, mut again) = (0, Vec::new());
        for &i in &wanting {
            let path = &paths[i];
            let share = f64::from(left) / weights / path.loss;
            // Rounded first, so that a share such as 31.9999999 is 32.
            let share = ((share * 1e5).round() / 1e5) as i32;
            let given = share - path.loss as i32;
            if given <= 0 {
                again.push(i);
                continue;
            }
            let refused = sinks.inject(path, given).clamp(0, given);
            if refused == 0 && sinks.demand(path) > 0 {
                again.push(i);
            }
            // What the way loses is gone even when all of it is refused.
            used += share - refused;
            carried[i] += given - refused;
        }
        if used == 0 {
            again.pop();
        }
        left -= used;
        wanting = again;
    }
    let carried = carried.into_iter().enumerate();
    Sent {
        left,
        carried: carried.filter(|&(_, energy)| energy > 0).collect(),
    }
}
