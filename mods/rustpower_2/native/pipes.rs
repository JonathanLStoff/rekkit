// What moves on a machine or shows what is beside it: the flanges and joins of pipes (RenderPipe),
// the slide of a pump at work (TilePumpRenderer) and the blades of a wind turbine
// (TileWindTurbineRenderer). The server works it out, the client draws it.

use super::rp2;
use super::world::{facing, offset, opposite};
use rp2::Direction;
use rp2::fluid::{liquid, pipes};
use rp2::render::moving::{self, Quad, Spin};
use rp2::tubes::joins::named;

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Draw = super::super::BlockEntityDraw;
type Nbt = horizon_world::nbt::Compound;
type Tag = horizon_world::nbt::Tag;
type Face = horizon_core::geometry::Direction;

const PIPE: &str = "rustpower_2:pipe";
const PUMP: &str = "rustpower_2:pump";
const TURBINE: &str = "rustpower_2:wind_turbine";
const BLADES: &str = "rustpower_2:block/vawt";
const FLANGE: &str = "rustpower_2:block/machine1_027";
/// The sides of a pipe with a flange, a bit for each direction.
const FLANGES: &str = "flanges";
/// The sides it is joined on, and the liquid seen in it (`liquid::shown`).
const JOINED: &str = "joined";
const LIQUID: &str = "liquid";
/// The game time at which a pump's stroke began; -1 at rest.
const SINCE: &str = "since";
/// The blades of a wind turbine: their phase, when they had it and what they turn by.
const SPIN: [&str; 3] = ["phase", "phase_at", "rate"];
/// The kind of rotor that is unfolded, as the turbine stores it.
const ROTOR: &str = "wmt";

fn number(nbt: &Nbt, key: &str) -> Option<i64> {
    match nbt.get(&key.into()) {
        Some(Tag::Long(n)) => Some(*n),
        Some(Tag::Int(n)) => Some(i64::from(*n)),
        _ => None,
    }
}

/// Joins the pipe at `pos` to the openings beside it: the engine joins it to any side of a pump.
pub fn join(game: &mut Game, pos: [i32; 3]) {
    if game.native_block(pos) != PIPE {
        return;
    }
    for d in Direction::ALL {
        let next = offset(pos, d);
        let block = game.native_block(next);
        let front = game.native_block_property(next, "facing");
        if let Some(joined) = pipes::joins(&block, opposite(d), front.as_deref()) {
            let joined = if joined { "true" } else { "false" };
            game.native_set_block_property(pos, named(d), joined);
        }
    }
}

/// The side of a pipe towards `to` and whether it is joined there, for a neighbour of ours.
pub fn shape(
    to: Face,
    other: &str,
    theirs: impl Fn(&str) -> Option<String>,
) -> Option<(&'static str, &'static str)> {
    let to = super::tubes::toward(to)?;
    let joined = pipes::joins(other, opposite(to), theirs("facing").as_deref())?;
    Some((named(to), if joined { "true" } else { "false" }))
}

/// The sides the pipe at `pos` is joined on, a bit for each direction.
fn joined(game: &Game, pos: [i32; 3]) -> u8 {
    let on = |d| game.native_block_property(pos, named(d)).as_deref() == Some("true");
    let sides = Direction::ALL.into_iter().enumerate();
    sides.fold(0, |all, (i, d)| all | u8::from(on(d)) << i)
}

/// Works out the flanges of the pipe at `pos` and tells the clients of a change.
pub fn pipe(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    // A command puts a pipe down without joining it.
    if game.world.game_time % 20 == 0 || number(&entity.nbt, FLANGES).is_none() {
        join(game, pos);
    }
    let flanges = moving::flanges(joined(game, pos), |i| {
        let next = offset(pos, Direction::ALL[i]);
        let block = game.native_block(next);
        let theirs = if block == PIPE { joined(game, next) } else { 0 };
        pipes::has_flange(&block, theirs)
    });
    let sides = joined(game, pos);
    let open: Vec<Direction> = Direction::ALL
        .into_iter()
        .enumerate()
        .filter(|&(i, _)| sides >> i & 1 != 0)
        .map(|(_, d)| d)
        .collect();
    let liquid = super::liquids::pipe(game, pos, entity, &open);
    let mut changed = false;
    for (key, value) in [
        (FLANGES, i32::from(flanges)),
        (JOINED, i32::from(sides)),
        (LIQUID, liquid),
    ] {
        if number(&entity.nbt, key) != Some(i64::from(value)) {
            entity.nbt.insert(key.into(), Tag::Int(value));
            changed = true;
        }
    }
    if changed {
        game.native_block_entity_sync(pos);
    }
}

/// Shows the pump at `pos` as charged or at work, `tick` ticks into its stroke.
pub fn pump(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    charged: bool,
    stroke: Option<u8>,
) {
    let yes = |on: bool| if on { "true" } else { "false" };
    game.native_set_block_property(pos, "charged", yes(charged));
    game.native_set_block_property(pos, "active", yes(stroke.is_some()));
    let running = number(&entity.nbt, SINCE).is_some_and(|at| at >= 0);
    if running != stroke.is_some() {
        let since = stroke.map_or(-1, |tick| game.world.game_time - i64::from(tick));
        entity.nbt.insert(SINCE.into(), Tag::Long(since));
        game.native_block_entity_sync(pos);
    }
}

fn spinning(nbt: &Nbt) -> Spin {
    let [phase, at, rate] = SPIN.map(|key| number(nbt, key).unwrap_or(0));
    Spin { phase, at, rate }
}

/// Tells the clients when the blades of the turbine at `pos` turn at another speed.
pub fn spin(game: &mut Game, pos: [i32; 3], entity: &mut Entity, speed: i32, brakes: bool) {
    let Some(spin) = spinning(&entity.nbt).changed(game.world.game_time, speed, brakes) else {
        return;
    };
    for (key, value) in SPIN.into_iter().zip([spin.phase, spin.at, spin.rate]) {
        entity.nbt.insert(key.into(), Tag::Long(value));
    }
    game.native_block_entity_sync(pos);
}

/// What clients need to draw a pipe's flanges or a pump's slide.
pub fn sent(entity: &Entity) -> Option<Nbt> {
    let keys: &[&str] = match entity.id.as_str() {
        PIPE => &[FLANGES, JOINED, LIQUID],
        PUMP => &[SINCE],
        TURBINE => &[ROTOR, SPIN[0], SPIN[1], SPIN[2]],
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

fn rotor(entity: &Entity) -> u8 {
    match entity.nbt.get(&ROTOR.into()) {
        Some(Tag::String(s)) => String::from_utf16_lossy(&s.0).parse().unwrap_or(0),
        _ => 0,
    }
}

/// Where the turbine `entity` draws; None for anything that stays in its block.
pub fn reach(entity: &Entity, front: &str) -> Option<[f32; 6]> {
    let turbine = entity.id == TURBINE;
    turbine
        .then(|| moving::reach(rotor(entity), front))
        .flatten()
}

/// Draws the flanges of a pipe, the slide of a pump or the blades of a turbine whose front faces
/// `front`.
pub fn draw(game: &Game, pos: [i32; 3], entity: &Entity, front: &str, draw: &mut Draw) {
    const PLAIN: u32 = 0x00FF_FFFF;
    let show = |draw: &mut Draw, sprite: &str, (corners, uv): Quad, dye: u32| {
        game.native_draw_quad(draw, sprite, corners, uv, dye);
    };
    match entity.id.as_str() {
        PIPE => {
            let seen = |key| number(&entity.nbt, key).unwrap_or(0);
            let (kind, level) = liquid::seen(seen(LIQUID) as i32);
            if let Some((sprite, tint)) = liquid::sprite(kind) {
                for quad in liquid::inside(seen(JOINED) as u8, level) {
                    show(draw, sprite, quad, tint);
                }
            }
            let flanges = seen(FLANGES);
            for (i, d) in Direction::ALL.into_iter().enumerate() {
                if flanges >> i & 1 != 0 {
                    for quad in moving::flange(d) {
                        show(draw, FLANGE, quad, PLAIN);
                    }
                }
            }
        }
        PUMP => {
            let Some(since) = number(&entity.nbt, SINCE).filter(|&at| at >= 0) else {
                return;
            };
            let age = (draw.game_time - since) as f32 + draw.partial;
            draw.push();
            let (axis, turn) = moving::turn(front);
            draw.rotate_about(axis, turn, [0.5; 3]);
            draw.translate([0.0, 0.0, -moving::slide(age)]);
            for (plate, quad) in moving::pump_slide() {
                let sprite = if plate { moving::PLATE } else { moving::EDGE };
                show(draw, sprite, quad, PLAIN);
            }
            draw.pop();
        }
        TURBINE => {
            let kind = rotor(entity);
            let turned = spinning(&entity.nbt).degrees(draw.game_time, draw.partial);
            // A turbine turns against the clock seen from above, a windmill with it.
            let turned = if kind == 1 { -turned } else { turned };
            // Its own block is solid, so dark inside: the blades are lit where they are.
            let (block, sky) = game.native_light(offset(pos, facing(game, pos)));
            draw.light = 16 * u32::from(sky) | (16 * u32::from(block)) << 8;
            draw.push();
            let (axis, turn) = moving::lay(front);
            draw.rotate_about(axis, turn, [0.5; 3]);
            draw.rotate_about([0.0, 1.0, 0.0], turned, [0.5; 3]);
            for (quad, dye) in moving::rotor(kind) {
                show(draw, BLADES, quad, dye);
            }
            draw.pop();
        }
        _ => {}
    }
}
