use super::{bolt, dig};
use crate::creature::{FIRE_BAT, PREFIX};
use crate::device::ward;
use mod_api::*;
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use tc::focus::{FocusKind, FocusStack};

const HOLE: &str = "thaumrust_4:portable_hole";
const HOLE_KEY: &str = "hole";
const AIR: &str = "minecraft:air";
const ICE: &str = "minecraft:block.glass.break";
const HOLE_DEPTH: u8 = 1;
const HOLE_TICKS: u32 = 120;
const BAT_RANGE: f64 = 16.0;
const BAT_LIFT: f64 = 1.0;
const PECH_RANGE: f64 = 8.0;
const PECH_REACH: f64 = 2.0;
const PECH_DAMAGE: f32 = 3.0;
const PRIMAL_RANGE: f64 = 16.0;
const PRIMAL_DAMAGE: f32 = 4.0;

#[derive(Clone, Serialize, Deserialize)]
struct Covers {
    name: String,
    props: Vec<(String, String)>,
}

#[derive(Serialize, Deserialize)]
struct Hole {
    covers: Covers,
    left: u32,
}

pub fn cast(game: &mut Game<'_>, player: u128, focus: &FocusStack) -> bool {
    match focus.kind {
        FocusKind::Warding => warding(game, player),
        FocusKind::PortableHole => portable_hole(game, focus),
        FocusKind::Hellbat => hellbat(game),
        FocusKind::Pech => pech(game, focus),
        FocusKind::Primal => strike(
            game,
            PRIMAL_RANGE,
            PRIMAL_DAMAGE + f32::from(focus.potency()),
        ),
        _ => false,
    }
}

fn warding(game: &mut Game<'_>, player: u128) -> bool {
    let Some(pos) = dig::look(game) else {
        return false;
    };
    ward::cover(&mut *game.host, pos, player)
}

fn covers_of(game: &Game<'_>, pos: [i32; 3]) -> Option<Covers> {
    let state = game.level.block_state(&*game.host, pos)?;
    let nbt = game.host.block_state_nbt(state)?;
    let mut name = None;
    let mut props = Vec::new();
    for (key, value) in nbt.iter() {
        match (key.to_string_lossy().as_str(), value) {
            ("Name", Tag::String(text)) => name = Some(text.to_string_lossy()),
            ("Properties", Tag::Compound(set)) => {
                for (k, v) in set.iter() {
                    let Tag::String(v) = v else {
                        return None;
                    };
                    props.push((k.to_string_lossy(), v.to_string_lossy()));
                }
            }
            _ => {}
        }
    }
    Some(Covers { name: name?, props })
}

fn breakable(game: &Game<'_>, pos: [i32; 3]) -> bool {
    game.level
        .block_state(&*game.host, pos)
        .and_then(|state| game.host.block_states().destroy_speed(state))
        .is_some_and(|hardness| hardness >= 0.0)
}

fn put_back(game: &mut Game<'_>, pos: [i32; 3], covers: &Covers) -> bool {
    let props: Vec<(&str, &str)> = covers
        .props
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    game.set_block_with(pos, &covers.name, &props)
}

fn portable_hole(game: &mut Game<'_>, focus: &FocusStack) -> bool {
    let Some(pos) = dig::look(game) else {
        return false;
    };
    let Some([_, view]) = game.sight() else {
        return false;
    };
    let axis = (0..3usize)
        .max_by(|&a, &b| view[a].abs().total_cmp(&view[b].abs()))
        .unwrap_or(1);
    let step = if view[axis] < 0.0 { -1 } else { 1 };
    let depth = i32::from(HOLE_DEPTH + focus.rank("extend"));
    let width = i32::from(focus.rank("enlarge"));
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut plan = Vec::new();
    for d in 0..depth {
        for u in -width..=width {
            for v in -width..=width {
                let mut at = pos;
                at[axis] += step * d;
                at[a] += u;
                at[b] += v;
                if !game.is_loaded(at) {
                    return false;
                }
                let id = game.native_block(at);
                if id == AIR {
                    continue;
                }
                if id == HOLE
                    || id == ward::STONE
                    || game.host.block_entity(game.level, at).is_some()
                    || !breakable(game, at)
                {
                    return false;
                }
                let Some(covers) = covers_of(game, at) else {
                    return false;
                };
                plan.push((at, covers));
            }
        }
    }
    if plan.is_empty() {
        return false;
    }
    for (at, covers) in plan {
        game.set_block(at, HOLE);
        let hole = Hole {
            covers: covers.clone(),
            left: HOLE_TICKS,
        };
        let saved = game.native_with_mod_block_entity(at, |other| {
            machine::put(&mut other.nbt, HOLE_KEY, &hole)
        });
        if saved != Some(true) {
            put_back(game, at, &covers);
        }
    }
    true
}

struct HolePart;

#[mod_api::horizon_part]
impl BlockPart for HolePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for HolePart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == HOLE {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut hole) = machine::get::<Hole>(&event.entity.nbt, HOLE_KEY) else {
            if let Some(mut game) = Game::new(host) {
                game.set_block(event.pos, AIR);
            }
            return;
        };
        if hole.left > 1 {
            hole.left -= 1;
            machine::put(&mut event.entity.nbt, HOLE_KEY, &hole);
            return;
        }
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if !put_back(&mut game, event.pos, &hole.covers) {
            hole.left = 1;
            machine::put(&mut event.entity.nbt, HOLE_KEY, &hole);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("portable_hole")
        .blocks(&["portable_hole"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, HolePart) {
        log::error!("{HOLE}: {error:?}");
    }
}

fn hellbat(game: &mut Game<'_>) -> bool {
    let Some([eye, view]) = game.sight() else {
        return false;
    };
    let Some(target) = bolt::first_living(game, eye, view, BAT_RANGE) else {
        return false;
    };
    let Some(at) = target.position(&*game.host) else {
        return false;
    };
    let kind = format!("{PREFIX}{FIRE_BAT}");
    let spawn = [at[0], at[1] + BAT_LIFT, at[2]];
    game.play_sound(ICE, at, 0.2, 1.0);
    game.level
        .spawn_mob(&mut *game.host, &kind, spawn, SpawnReason::Event);
    true
}

fn pech(game: &mut Game<'_>, focus: &FocusStack) -> bool {
    let range = PECH_RANGE + PECH_REACH * f64::from(focus.rank("extend"));
    strike(game, range, PECH_DAMAGE + f32::from(focus.potency()))
}

fn strike(game: &mut Game<'_>, range: f64, damage: f32) -> bool {
    let Some([eye, view]) = game.sight() else {
        return false;
    };
    game.play_sound(ICE, eye, 0.4, 0.8);
    if let Some(target) = bolt::first_living(game, eye, view, range) {
        bolt::hurt(game, target, damage);
    }
    true
}
