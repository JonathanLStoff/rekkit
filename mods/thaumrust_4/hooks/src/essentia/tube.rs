use super::{offer, seed, take};
use crate::stack;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use tc::essentia::{self, Draw, Jar, Kind, Offer, Tube};

const NS: &str = "thaumrust_4:";
const KEY: &str = "Tube";
const NAMES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const OFFSETS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

fn tube_kind(id: &str) -> Option<Kind> {
    match id.strip_prefix(NS)? {
        "essentia_tube" => Some(Kind::Tube),
        "essentia_valve" => Some(Kind::Valve { open: true }),
        "filtered_essentia_tube" => Some(Kind::Filter { aspect: None }),
        "restricted_essentia_tube" => Some(Kind::Restrict),
        "directional_essentia_tube" => Some(Kind::Oneway),
        _ => None,
    }
}

fn step(pos: [i32; 3], side: usize) -> [i32; 3] {
    let [x, y, z] = OFFSETS[side];
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

fn phase(pos: [i32; 3]) -> i64 {
    i64::from((pos[0] * 31 + pos[1] * 17 + pos[2]).rem_euclid(5))
}

fn neighbour(host: &mut dyn ServerHost, pos: [i32; 3], side: usize) -> Option<Offer> {
    let at = step(pos, side);
    let stored = {
        let mut game = Game::new(host)?;
        let id = game.native_block(at);
        tube_kind(&id).map(|kind| {
            game.native_with_mod_block_entity(at, |e| machine::get::<Tube>(&e.nbt, KEY))
                .flatten()
                .unwrap_or_else(|| Tube::new(kind, 0))
        })
    };
    match stored {
        Some(tube) => Some(tube.offer()),
        None => offer(host, at, side ^ 1),
    }
}

fn move_one(host: &mut dyn ServerHost, pos: [i32; 3], side: usize, aspect: &str, tube: &mut Tube) {
    let at = step(pos, side);
    let from_tube = {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let id = game.native_block(at);
        tube_kind(&id).map(|_| {
            game.native_with_mod_block_entity(at, |e| {
                let mut other: Tube = machine::get(&e.nbt, KEY)?;
                let moved = other.take(aspect);
                if moved {
                    machine::put(&mut e.nbt, KEY, &other);
                }
                Some(moved)
            })
            .flatten()
            .unwrap_or(false)
        })
    };
    let moved = match from_tube {
        Some(moved) => moved,
        None => take(host, at, side ^ 1, aspect, 1) == 1,
    };
    if moved {
        tube.add(aspect);
    }
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let (time, id) = {
        let Some(game) = Game::new(host) else {
            return;
        };
        (game.game_time(), game.native_block(pos))
    };
    let Some(kind) = tube_kind(&id) else {
        return;
    };
    let mut tube: Tube = machine::get(&event.entity.nbt, KEY).unwrap_or_else(|| Tube::new(kind, 0));
    let before = tube.clone();
    let next = tube.count + 1;
    let looks = tube.count == 0 || next % 2 == 0 || next % 5 == 0;
    let sides: [Option<Offer>; 6] = if looks {
        std::array::from_fn(|i| neighbour(host, pos, i))
    } else {
        Default::default()
    };
    if looks && time.rem_euclid(5) == phase(pos) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        for (i, name) in NAMES.into_iter().enumerate() {
            let on = if sides[i].is_some() { "true" } else { "false" };
            game.native_set_block_property(pos, name, on);
        }
        let powered = game.native_neighbor_signal(pos) > 0;
        if let (true, Kind::Valve { open }) = (powered, &mut tube.kind) {
            *open = false;
        }
    }
    let idle = looks
        && tube.amount == 0
        && tube.suction == 0
        && tube.venting == 0
        && sides.iter().all(Option::is_none);
    if !idle {
        let mut dice = seed(pos, time);
        if let Some(Draw { side, aspect }) = essentia::tube_step(&mut tube, &sides, &mut dice) {
            move_one(host, pos, side, &aspect, &mut tube);
        }
    }
    if tube != before {
        machine::put(&mut event.entity.nbt, KEY, &tube);
    }
}

fn cancel(event: &mut RightClickBlockEvent<'_>) {
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

pub fn with_tube<R>(
    host: &mut dyn ServerHost,
    at: [i32; 3],
    f: impl FnOnce(&mut Tube) -> R,
) -> Option<R> {
    let mut game = Game::new(host)?;
    let kind = tube_kind(&game.native_block(at))?;
    game.native_with_mod_block_entity(at, |e| {
        let mut tube = machine::get::<Tube>(&e.nbt, KEY).unwrap_or_else(|| Tube::new(kind, 0));
        let out = f(&mut tube);
        machine::put(&mut e.nbt, KEY, &tube);
        Some(out)
    })
    .flatten()
}

pub fn pull(host: &mut dyn ServerHost, at: [i32; 3], below: i32) -> Option<String> {
    with_tube(host, at, |t| {
        if t.suction >= below || t.amount <= 0 {
            return None;
        }
        let aspect = t.aspect.clone()?;
        t.take(&aspect).then_some(aspect)
    })
    .flatten()
}

pub fn fill_jar(host: &mut dyn ServerHost, at: [i32; 3], jar: &mut Jar) -> bool {
    let below = jar.offer().suction;
    with_tube(host, at, |t| {
        let open = !matches!(t.kind, Kind::Valve { open: false });
        let Some(aspect) = t.aspect.clone().filter(|a| t.amount > 0 && jar.accepts(a)) else {
            return false;
        };
        open && t.suction < below && t.take(&aspect) && jar.add(&aspect, 1) == 0
    })
    .unwrap_or(false)
}

pub fn push(host: &mut dyn ServerHost, at: [i32; 3], above: i32, aspect: &str) -> bool {
    with_tube(host, at, |t| t.suction > above && t.add(aspect)).unwrap_or(false)
}

pub fn right_click(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player, held, hand) = (
        event.click.pos,
        event.click.player,
        event.click.stack,
        event.click.hand,
    );
    if hand != Hand::Main {
        return;
    }
    let wand = crate::wand::held(host, player).is_some();
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, held);
    let id = game.native_block(pos);
    if tube_kind(&id).is_none() {
        return;
    }
    let filter = held
        .and_then(|s| stack::read::<Vec<(String, i32)>>(s, "aspects"))
        .and_then(|v| v.into_iter().next())
        .map(|(aspect, _)| aspect);
    let sneak = game.is_sneaking();
    let empty = game.held().is_none();
    let Some(mut tube) = game
        .native_with_mod_block_entity(pos, |e| machine::get::<Tube>(&e.nbt, KEY))
        .flatten()
    else {
        return;
    };
    let acted = match &mut tube.kind {
        Kind::Valve { open } => {
            *open = !*open;
            true
        }
        Kind::Filter { aspect } => {
            if let Some(a) = filter {
                *aspect = Some(a);
                true
            } else if sneak && empty {
                *aspect = None;
                true
            } else {
                false
            }
        }
        Kind::Oneway if wand => {
            tube.facing = (tube.facing + 1) % 6;
            true
        }
        _ => false,
    };
    if !acted {
        return;
    }
    cancel(event);
    game.native_with_mod_block_entity(pos, |e| machine::put(&mut e.nbt, KEY, &tube));
    game.sync(pos);
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("essentia_tube")
        .blocks(&[
            "essentia_tube",
            "essentia_valve",
            "filtered_essentia_tube",
            "restricted_essentia_tube",
            "directional_essentia_tube",
        ])
        .build();
    if let Err(error) = r.block_entity_part(&entity, TubePart) {
        log::error!("{NS}essentia_tube: {error:?}");
    }
}

struct TubePart;

#[mod_api::horizon_part]
impl BlockPart for TubePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TubePart {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        crate::hud::seen_block(event.pos, &event.entity.nbt);
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if tube_kind(event.block).is_some() {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }
}
