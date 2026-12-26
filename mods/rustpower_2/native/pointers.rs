// The pointers of the timer, sequencer, state cell and counter (TilePointerRenderer,
// RenderLib.renderPointer): they turn, so the client draws them from the gate it was sent.

use super::gates;
use super::rp2;
use rp2::LogicGateKind;
use rp2::logic;

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Draw = super::super::BlockEntityDraw;
type Nbt = horizon_world::nbt::Compound;

/// The atlas keeps vanilla sprites without their namespace.
const SPRITE: &str = "block/smooth_stone";
/// Lamps of the bus transceiver, by the four lines each square shows.
const LAMPS: &str = "rustpower_2:block/array1_015";

/// Whether a gate of `kind` has a pointer.
pub fn has(kind: LogicGateKind) -> bool {
    use LogicGateKind::*;
    matches!(kind, Timer | Sequencer | StateCell | Counter)
}

/// What the client needs of the gate to draw its pointer.
pub fn sent(entity: &Entity) -> Option<Nbt> {
    let kind = logic::kind(&entity.id)?;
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
fn draw_lamps(game: &Game, entity: &Entity, back: &str, draw: &mut Draw) {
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
        game.native_draw_quad(draw, LAMPS, square, uv, 0x00FF_FFFF);
    }
    draw.pop();
}

/// Draws what moves or shines on the gate `entity`, whose back faces `back`: its pointer or lamps.
pub fn draw(game: &Game, entity: &Entity, back: &str, draw: &mut Draw) {
    if logic::kind(&entity.id) == Some(LogicGateKind::BusTransceiver) {
        return draw_lamps(game, entity, back, draw);
    }
    let Some(kind) = logic::kind(&entity.id).filter(|&kind| has(kind)) else {
        return;
    };
    let gate = gates::load(kind, &entity.nbt);
    let set = gates::settings(&gate, &mut entity.nbt.clone());
    let at = gate.look(&set).and_then(|look| look.pointer);
    let turn = gate.pointer_turn(&set, draw.game_time, draw.partial);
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
    game.native_draw_quad(draw, SPRITE, top, [4.0, 4.0, 12.0, 12.0], 0x00E6_E6E6);
    for i in 0..4 {
        let (a, b) = (kite[i], kite[(i + 1) % 4]);
        let side = [point(a, 0.5), point(a, 0.4), point(b, 0.4), point(b, 0.5)];
        game.native_draw_quad(draw, SPRITE, side, [4.0, 4.0, 12.0, 6.0], 0x00FF_FFFF);
    }
    draw.pop();
}
