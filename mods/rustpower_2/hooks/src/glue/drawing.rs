// What the client draws of a block entity: a gate's pointer or lamps, and what travels in a tube.
// The server sends it what that takes (`sent`).

use super::world::offset;
use super::{bridge, gates, pipes, tubes};
use crate::game;
use mod_api::{
    BlockEntityDrawContext, ClientHost, Compound as Nbt, Identifier, ItemDisplayContext,
    ModBlockEntity,
};
use rp2::logic;
use rp2::machine::tube_flow::Load;
use rp2::{Direction, LogicGateKind};

type Draw<'a> = dyn BlockEntityDrawContext + 'a;

/// The atlas keeps vanilla sprites without their namespace.
const SPRITE: &str = "block/smooth_stone";
/// Lamps of the bus transceiver, by the four lines each square shows.
const LAMPS: &str = "rustpower_2:block/array1_015";
const CAPSULE: &str = "rustpower_2:block/tube_capsule";

/// What clients get of a block entity, or None for one they need nothing of.
pub fn sent(entity: &ModBlockEntity) -> Option<Nbt> {
    gate_sent(entity)
        .or_else(|| tubes::sent(entity))
        .or_else(|| pipes::sent(entity))
        .or_else(|| super::computer::sent(entity))
}

/// Whether a gate of `kind` has a pointer.
pub fn has(kind: LogicGateKind) -> bool {
    use LogicGateKind::*;
    matches!(kind, Timer | Sequencer | StateCell | Counter)
}

/// Whether something is drawn on the gate `entity`.
pub fn on_gate(entity: &ModBlockEntity) -> bool {
    logic::kind(entity.id()).is_some_and(|kind| has(kind) || kind == LogicGateKind::BusTransceiver)
}

/// What the client needs of the gate to draw its pointer.
fn gate_sent(entity: &ModBlockEntity) -> Option<Nbt> {
    let kind = logic::kind(entity.id())?;
    let keys: &[&str] = match kind {
        LogicGateKind::BusTransceiver => &["gate", "s1", "s2"],
        _ if has(kind) => &["gate", "interval", "max_count"],
        _ => return None,
    };
    let mut tag = Nbt::default();
    for &key in keys {
        if let Some(value) = entity.nbt.get(&key.into()) {
            tag.insert(key.into(), value.clone());
        }
    }
    Some(tag)
}

/// How far to turn what is drawn with its front to the north, for a gate whose back faces `back`.
fn turned(back: &str) -> f32 {
    match back {
        "west" => 90.0,
        "north" => 180.0,
        "east" => 270.0,
        _ => 0.0,
    }
}

/// Draws the lit lamps of the bus transceiver `entity` over its dark ones.
fn draw_lamps(entity: &ModBlockEntity, back: &str, draw: &mut Draw<'_>) {
    let swapped = gates::load(LogicGateKind::BusTransceiver, &entity.nbt).dead != 0;
    let lamps = gates::load_transceiver(&entity.nbt).lamps(swapped);
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], -turned(back), [0.5; 3]);
    for ([front, right], lines) in lamps {
        let (left, top) = (f32::from(right), 14.0 - f32::from(front));
        let corner = |x: f32, z: f32| [(left + x) / 16.0, 4.05 / 16.0, (top + z) / 16.0];
        let square = [
            corner(0.0, 0.0),
            corner(0.0, 2.0),
            corner(2.0, 2.0),
            corner(2.0, 0.0),
        ];
        let (u, v) = (f32::from(lines % 8) * 2.0, f32::from(lines / 8) * 2.0);
        let uv = [u, v, u + 2.0, v + 2.0];
        draw.quad(LAMPS, square, uv, 0x00FF_FFFF);
    }
    draw.pop();
}

/// Draws what moves or shines on the gate `entity`, whose back faces `back`: its pointer or lamps.
pub fn gate(entity: &ModBlockEntity, back: &str, draw: &mut Draw<'_>) {
    if logic::kind(entity.id()) == Some(LogicGateKind::BusTransceiver) {
        return draw_lamps(entity, back, draw);
    }
    let Some(kind) = logic::kind(entity.id()).filter(|&kind| has(kind)) else {
        return;
    };
    let gate = gates::load(kind, &entity.nbt);
    let set = gates::settings(&gate, &mut entity.nbt.clone());
    let at = gate.look(&set).and_then(|look| look.pointer);
    let turn = gate.pointer_turn(&set, draw.game_time(), draw.partial());
    let (Some((front, right)), Some(turn)) = (at, turn) else {
        return;
    };
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], -turned(back), [0.5; 3]);
    let (x, z) = (0.5 + right, 0.5 - front);
    draw.rotate_about([0.0, 1.0, 0.0], -360.0 * turn, [x, 0.0, z]);
    // Tip, left, tail and right, as seen from above.
    let kite = [(0.0, -0.4), (-0.2, 0.0), (0.0, 0.2), (0.2, 0.0)];
    let point = |(dx, dz): (f32, f32), y: f32| [x + dx, y, z + dz];
    let top = kite.map(|p| point(p, 0.5));
    draw.quad(SPRITE, top, [4.0, 4.0, 12.0, 12.0], 0x00E6_E6E6);
    for i in 0..4 {
        let (a, b) = (kite[i], kite[(i + 1) % 4]);
        let side = [point(a, 0.5), point(a, 0.4), point(b, 0.4), point(b, 0.5)];
        draw.quad(SPRITE, side, [4.0, 4.0, 12.0, 6.0], 0x00FF_FFFF);
    }
    draw.pop();
}

/// Draws what is inside a tube (`TileTubeRenderer`): the item, in a box of its tag's colour.
pub fn load(host: &dyn ClientHost, entity: &ModBlockEntity, draw: &mut Draw<'_>) {
    if tubes::weight(entity.id()).is_none() {
        return;
    }
    let Some(load) = tubes::read(&entity.nbt) else {
        return;
    };
    let after = (draw.game_time() - load.at) as f32 + draw.partial();
    for ti in &load.contents {
        let Some(&d) = Direction::ALL.get(usize::from(ti.side)) else {
            continue;
        };
        let out = Load::out(ti, after);
        let at = offset([0; 3], d).map(|c| c as f32 * out);
        draw.push();
        draw.translate(at);
        draw.push();
        // The ground pose lifts an item by two texels and a block by three.
        draw.translate([0.5, 0.5 - 2.5 / 16.0, 0.5]);
        let stack = bridge::engine_stack(&ti.item);
        let key = Identifier::parse(&stack.item)
            .ok()
            .and_then(|id| host.item_key(&id));
        if let Some(item) = key.and_then(|key| game::build(key, &stack)) {
            draw.item(&item, ItemDisplayContext::Ground, None, 0);
        }
        draw.pop();
        if let Some(&tint) = usize::from(ti.color)
            .checked_sub(1)
            .and_then(|i| rp2::machine::filter::PAINT_COLORS.get(i))
        {
            capsule(draw, tint);
        }
        draw.pop();
    }
}

fn capsule(draw: &mut Draw<'_>, tint: u32) {
    const A: f32 = 0.26;
    const B: f32 = 0.74;
    let uv = [A * 16.0, A * 16.0, B * 16.0, B * 16.0];
    // Top left, bottom left, bottom right and top right of each face, seen from outside.
    let faces = [
        [[A, B, A], [A, B, B], [B, B, B], [B, B, A]],
        [[A, A, B], [A, A, A], [B, A, A], [B, A, B]],
        [[B, B, A], [B, A, A], [A, A, A], [A, B, A]],
        [[A, B, B], [A, A, B], [B, A, B], [B, B, B]],
        [[A, B, A], [A, A, A], [A, A, B], [A, B, B]],
        [[B, B, B], [B, A, B], [B, A, A], [B, B, A]],
    ];
    for face in faces {
        draw.quad(CAPSULE, face, uv, tint);
    }
}
