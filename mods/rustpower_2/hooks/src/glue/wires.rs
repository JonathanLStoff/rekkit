// Red alloy, insulated and jacketed wire and the redstone tube: a connected run is powered while anything beside any
// of its wires puts a signal into it, with no decay (spec 2.2). Each run is worked out once a
// tick and its wires carry `powered`, which `block_signal` reads. Array cells belong to two runs,
// back to front (`powered`) and left to right (`sides`). Bundled cable carries sixteen runs, a line for
// each colour of insulated wire.

use super::gates::input;
use super::world::{facing, offset, opposite};
use rp2;
use rp2::Direction;
use rp2::logic::{self, Wire};
use rp2::tubes::joins;
use std::cell::RefCell;
use std::collections::HashSet;

use crate::Game;

/// The longest run one solve walks.
const MAX_WIRES: usize = 1024;

/// A wire, or one of the two runs through an array cell: the sides that run joins, 0 for a wire,
/// `LINE` and its number for a line of a bundled cable.
type Node = ([i32; 3], u8);

const LINE: u8 = 16;

const ALONG: u8 = logic::BACK | logic::FRONT;
const ACROSS: u8 = logic::LEFT | logic::RIGHT;

fn wire(game: &Game, pos: [i32; 3], block: &str) -> Option<Wire> {
    Wire::of(block, || game.native_block_property(pos, "color"))
}

fn line((_, lane): Node) -> Option<u8> {
    (lane >= LINE).then(|| lane - LINE)
}

/// The run that a signal in `from`, a node of `kind`, is in when it enters the block at `pos`
/// through its side `face`. `Err` for a block that is no part of one, `Ok(None)` where it does not
/// pass: another colour, or a cell's top and bottom.
fn run_at(
    game: &Game,
    from: Node,
    kind: Wire,
    pos: [i32; 3],
    block: &str,
    face: Direction,
) -> Result<Option<Node>, ()> {
    if let Some(next) = wire(game, pos, block) {
        let lane = kind.passes(line(from), next);
        return Ok(lane.map(|l| (pos, l.map_or(0, |l| LINE + l))));
    }
    if !logic::kind(block).is_some_and(logic::is_cell) {
        return Err(());
    }
    if !kind.joins(Wire::Bare) {
        return Ok(None);
    }
    let side = logic::side(facing(game, pos), face);
    let lane = [ALONG, ACROSS].into_iter().find(|lane| lane & side != 0);
    Ok(lane.map(|lane| (pos, lane)))
}

fn is_on(game: &Game, (pos, lane): Node) -> bool {
    let (key, on) = if lane == ACROSS {
        ("sides", "5")
    } else {
        ("powered", "true")
    };
    game.native_block_property(pos, key).as_deref() == Some(on)
}

thread_local! {
    /// The wires already solved in the tick of this number.
    static SOLVED: RefCell<(i64, HashSet<Node>)> = RefCell::new((-1, HashSet::new()));
}

pub fn tick(game: &mut Game, pos: [i32; 3]) {
    let block = game.native_block(pos);
    let kind = wire(game, pos, &block);
    if let Some(kind @ (Wire::Insulated(_) | Wire::Cable(_))) = kind {
        part(game, pos, kind);
    }
    if matches!(kind, Some(Wire::Cable(_))) {
        // The wires it joins work out its lines.
    } else if kind.is_some() {
        solve(game, (pos, 0));
    } else {
        solve(game, (pos, ALONG));
        solve(game, (pos, ACROSS));
    }
}

/// The engine draws a join to any wire of a kind that this one takes; one of another colour is
/// taken off again.
fn part(game: &mut Game, pos: [i32; 3], kind: Wire) {
    for d in Direction::ALL {
        let side = joins::named(d);
        if game.native_block_property(pos, side).as_deref() != Some("true") {
            continue;
        }
        let next = offset(pos, d);
        let other = wire(game, next, &game.native_block(next));
        if other.is_some_and(|other| !kind.joins(other)) {
            game.native_set_block_property(pos, side, "false");
        }
    }
}

/// The property and value the wire `block` takes for its neighbour `other` towards `to`: the engine
/// joins it to any wire, the mod only to one it passes a signal to. None for the engine to decide.
pub fn shape(
    block: &str,
    own: impl Fn(&str) -> Option<String>,
    to: Direction,
    other: &str,
    theirs: impl Fn(&str) -> Option<String>,
) -> Option<(&'static str, &'static str)> {
    if other == "rustpower_2:transformer" && block.contains("blutricity") {
        // Its 100 V side is in front, the 10 kV one behind.
        let end = if block == "rustpower_2:wire_blutricity_insulated" {
            to
        } else {
            opposite(to)
        };
        let meets = theirs("facing").as_deref() == Some(joins::named(end));
        return (!meets).then_some((joins::named(to), "false"));
    }
    let mine = Wire::of(block, || own("color"))?;
    let other = Wire::of(other, || theirs("color"))?;
    (!mine.joins(other)).then_some((joins::named(to), "false"))
}

/// Whether the block at `pos`, which lies `d` from a wire, gives it power. A solid block gives on
/// what others put in it, but not what wires, cells and dust do: a run would hold itself on
/// (`RedPowerLib.isSearching`).
fn source(game: &Game, pos: [i32; 3], d: Direction) -> bool {
    let (level, host) = (game.level, &*game.host);
    if level.is_redstone_conductor(host, pos) != Some(true) {
        return game.signal(pos, d);
    }
    if level.direct_signal_to(host, pos).unwrap_or(0) == 0 {
        // Power of its own, if any.
        return game.signal(pos, d);
    }
    Direction::ALL.into_iter().any(|e| {
        let from = offset(pos, e);
        let block = game.native_block(from);
        block != "minecraft:redstone_wire"
            && wire(game, from, &block).is_none()
            && !logic::kind(&block).is_some_and(logic::is_cell)
            && level
                .direct_signal(host, from, rekkit_hooks::game::face(e))
                .is_some_and(|power| power > 0)
    })
}

fn solve(game: &mut Game, start: Node) {
    let now = game.game_time();
    let fresh = SOLVED.with_borrow_mut(|(tick, seen)| {
        if *tick != now {
            *tick = now;
            seen.clear();
        }
        !seen.contains(&start)
    });
    if !fresh {
        return;
    }
    let mut run = vec![start];
    let mut seen = HashSet::from([start]);
    // Signal from anything but dust, and the places dust touches the run.
    let mut hard = false;
    let mut dust = Vec::new();
    let mut next_index = 0;
    while next_index < run.len() {
        let (at, lane) = run[next_index];
        next_index += 1;
        // An array cell's gate drives the run across it.
        hard |= lane == ACROSS && game.native_block_property(at, "lit").as_deref() == Some("true");
        let back = matches!(lane, ALONG | ACROSS).then(|| facing(game, at));
        let kind = wire(game, at, &game.native_block(at)).unwrap_or(Wire::Bare);
        // The line of an expander or transceiver this wire takes.
        let takes = match kind {
            Wire::Bare => None,
            Wire::Insulated(color) => Some(color),
            Wire::Cable(_) => line((at, lane)),
        };
        for d in Direction::ALL {
            if back.is_some_and(|back| logic::side(back, d) & lane == 0) {
                continue;
            }
            let next = offset(at, d);
            let block = game.native_block(next);
            match run_at(game, (at, lane), kind, next, &block, opposite(d)) {
                Ok(Some(node)) => {
                    if seen.len() < MAX_WIRES && seen.insert(node) {
                        run.push(node);
                    }
                }
                Ok(None) => {}
                Err(()) if super::computer::drives(&block) => {
                    let lines = super::computer::output(game, next, opposite(d));
                    hard |= takes.is_some_and(|n| lines >> n & 1 != 0);
                }
                // A cable takes nothing from the blocks beside it.
                Err(()) if lane >= LINE => {}
                Err(()) if block == "minecraft:redstone_wire" => dust.push((at, d)),
                Err(()) => hard = hard || source(game, next, d),
            }
        }
    }
    SOLVED.with_borrow_mut(|(_, done)| done.extend(seen));
    let was = is_on(game, start);
    let mut powered = hard || dust.iter().any(|&(at, d)| input(game, at, d));
    // Dust the run itself powers would hold it on for ever: as vanilla's dust does, look
    // again with the run off.
    if was && powered && !hard {
        show(game, &run, false);
        powered = dust.iter().any(|&(at, d)| input(game, at, d));
    }
    show(game, &run, powered);
}

/// Shows the run on or off where that changes, and tells the neighbours.
fn show(game: &mut Game, run: &[Node], powered: bool) {
    let changed: Vec<Node> = run
        .iter()
        .copied()
        // A cable does not show what its lines carry.
        .filter(|&node| line(node).is_none() && is_on(game, node) != powered)
        .collect();
    for &(at, lane) in &changed {
        let (key, value) = match (lane == ACROSS, powered) {
            (true, true) => ("sides", "5"),
            (true, false) => ("sides", "0"),
            (false, true) => ("powered", "true"),
            (false, false) => ("powered", "false"),
        };
        game.native_set_block_property(at, key, value);
    }
    for (at, _) in changed {
        game.native_update_signal_neighbors(at);
    }
}
