use std::sync::{Mutex, OnceLock, PoisonError};

<<<<<<< HEAD
=======
use rustbm::blasts::{Body, Class};
use rustbm::missile::{
    Act, Boom, Fate, Id, Item, Missile, Moved, Pad, Payload, Scene, Seen, Stuff, Touch,
};
use rustbm::protection::Carrier;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::blasts::{Body, Class};
use rustbm::missile::{
    Act, Boom, Fate, Id, Item, Missile, Moved, Pad, Payload, Scene, Seen, Stuff, Touch,
};
use rustbm::protection::Carrier;

use super::blast;
use super::launcher;
use super::movers::{self, Look, Mover, MoverData};
use super::protection;

static TICKETS: OnceLock<TicketController> = OnceLock::new();

static HOLDS: Mutex<Vec<Hold>> = Mutex::new(Vec::new());

struct Hold {
    uuid: u128,
    level: LevelRef,
    chunk: [i32; 2],
}

pub fn register(r: &mut dyn Registrar) {
    let _ = TICKETS.set(r.register_ticket_controller("rustbm:missile", false));
}

fn force(host: &mut dyn ServerHost, level: LevelRef, uuid: u128, chunk: [i32; 2], on: bool) {
    let Some(&tickets) = TICKETS.get() else {
        return;
    };
    for dx in -1..=1 {
        for dz in -1..=1 {
            ChunkRef::new(level, [chunk[0] + dx, chunk[1] + dz]).set_mod_forced(
                host,
                tickets,
                TicketOwner::Entity(uuid),
                on,
                false,
            );
        }
    }
}

fn chunk_of(pos: [f64; 3]) -> [i32; 2] {
    [(pos[0].floor() as i32) >> 4, (pos[2].floor() as i32) >> 4]
}

pub(super) fn keep_loaded(host: &mut dyn ServerHost, level: LevelRef, kept: &[Mover]) {
    let mut wanted = Vec::new();
    for mover in kept {
        if !matches!(mover.data, MoverData::Missile(_)) {
            continue;
        }
        let uuid = host.entity(mover.id).and_then(|entity| entity.uuid(host));
        if let Some(uuid) = uuid {
            wanted.push((uuid, chunk_of(mover.pos)));
        }
    }
    let dimension = level.dimension_id();
    let mut acts = Vec::new();
    {
        let mut holds = HOLDS.lock().unwrap_or_else(PoisonError::into_inner);
        holds.retain(|hold| {
            let keep = hold.level.dimension_id() != dimension
                || wanted.iter().any(|(uuid, _)| *uuid == hold.uuid);
            if !keep {
                acts.push((hold.level, hold.uuid, hold.chunk, false));
            }
            keep
        });
        for (uuid, chunk) in wanted {
            match holds.iter_mut().find(|hold| hold.uuid == uuid) {
                Some(hold) if hold.chunk == chunk => {}
                Some(hold) => {
                    acts.push((hold.level, uuid, hold.chunk, false));
                    hold.level = level;
                    hold.chunk = chunk;
                    acts.push((level, uuid, chunk, true));
                }
                None => {
                    holds.push(Hold { uuid, level, chunk });
                    acts.push((level, uuid, chunk, true));
                }
            }
        }
    }
    for (level, uuid, chunk, on) in acts {
        force(host, level, uuid, chunk, on);
    }
}

pub(super) fn release_leftover(
    host: &mut dyn ServerHost,
    level: LevelRef,
    uuid: u128,
    pos: Option<[f64; 3]>,
) {
    if let Some(pos) = pos {
        force(host, level, uuid, chunk_of(pos), false);
    }
}

const RANDOM_STEPS: u32 = 1 << 20;

pub(super) type Other = (Id, [f64; 3], Seen);

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Tracked {
    pub id: u32,
    pub pos: [f64; 3],
    pub target: Option<[f64; 3]>,
    pub item: Item,
}

static TRACKED: Mutex<Vec<(String, Tracked)>> = Mutex::new(Vec::new());

const SPECIAL: [&str; 4] = [
    "anti_ballistic_missile",
    "cluster_missile",
    "nuclear_cluster_missile",
    "homing_missile",
];

struct Air<'a, 'b, 'c> {
    game: &'a mut Game<'b>,
    others: &'c [Other],
}

impl Air<'_, '_, '_> {
    fn stopped(&self, from: [f64; 3], to: [f64; 3]) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        self.game
            .level
            .clip(host, from, to, ClipBlock::Collider, ClipFluid::None)
            .is_some_and(|hit| {
                !hit.miss && (to[1] <= from[1] || hit.block != from.map(|c| c.floor() as i32))
            })
    }
}

impl Scene for Air<'_, '_, '_> {
    fn stuff(&self, at: [i32; 3]) -> Stuff {
        if !self.game.is_loaded(at) {
            return Stuff::Air;
        }
        let host: &dyn ServerHost = &*self.game.host;
        let level = self.game.level;
        let Some(state) = level.block_state(host, at) else {
            return Stuff::Air;
        };
        let states = host.block_states();
        if states.is_air(state).unwrap_or(true) {
            Stuff::Air
        } else if level
            .fluid_state(host, at)
            .is_some_and(|fluid| !fluid.is_empty())
        {
            Stuff::Fluid
        } else {
            Stuff::Solid
        }
    }

    fn banned(&self, at: [i32; 3], payload: Payload) -> bool {
        let host: &dyn ServerHost = &*self.game.host;
        let dimension = self.game.level.dimension_id();
        protection::banned_carrier(host, dimension, at, Carrier::Missile)
            || matches!(payload, Payload::Kind(kind) if protection::banned_kind(host, dimension, at, kind))
    }

    fn sweep(&self, from: [f64; 3], delta: [f64; 3], free: bool) -> Moved {
        let len = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
        let steps = (len * 2.0).ceil().max(1.0) as u32;
        let mut at = from;
        for i in 1..=steps {
            let t = f64::from(i) / f64::from(steps);
            let next: [f64; 3] = std::array::from_fn(|k| from[k] + delta[k] * t);
            if !free && self.stopped(at, next) {
                return Moved { at, hit: true };
            }
            at = next;
        }
        Moved { at, hit: false }
    }

    fn pad(&self, at: [i32; 3]) -> Pad {
        launcher::pad_at(&*self.game, at)
    }

    fn nearest_missile(&self, me: Id, at: [f64; 3], range: f64) -> Option<Id> {
        self.others
            .iter()
            .filter(|(id, pos, _)| *id != me && (0..3).all(|k| (pos[k] - at[k]).abs() <= range))
            .min_by(|a, b| sq(a.1, at).total_cmp(&sq(b.1, at)))
            .map(|(id, _, _)| *id)
    }

    fn missile(&self, id: Id) -> Option<Seen> {
        self.others
            .iter()
            .find(|(other, _, _)| *other == id)
            .map(|(_, _, seen)| *seen)
    }

    fn entity_at(&self, id: Id) -> Option<[f64; 3]> {
        if let Some(other) = self.others.iter().find(|(other, _, _)| *other == id) {
            return Some(other.1);
        }
        let host: &dyn ServerHost = &*self.game.host;
        let entity = host.entity(id)?;
        entity.position(host)
    }

    fn random(&mut self) -> f64 {
        f64::from(blast::roll(self.game, RANDOM_STEPS)) / f64::from(RANDOM_STEPS)
    }
}

fn sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

pub(super) fn others(movers: &[Mover]) -> Vec<Other> {
    movers
        .iter()
        .filter_map(|mover| match &mover.data {
            MoverData::Missile(missile) => Some((mover.id, missile.pos(), seen(missile))),
            _ => None,
        })
        .collect()
}

pub(super) fn contacts(movers: &mut [Mover]) {
    let at: Vec<(usize, [f64; 3])> = movers
        .iter()
        .enumerate()
        .filter_map(|(i, mover)| match &mover.data {
            MoverData::Missile(missile) => Some((i, missile.pos())),
            _ => None,
        })
        .collect();
    for &(a, pa) in &at {
        for &(b, pb) in &at {
            if a == b || (0..3).any(|k| (pa[k] - pb[k]).abs() >= 1.0) {
                continue;
            }
            let touched = match &mut movers[a].data {
                MoverData::Missile(missile) => missile.touch(Touch::Missile),
                _ => false,
            };
            if !touched {
                continue;
            }
            if let MoverData::Missile(other) = &mut movers[b].data {
                other.mark_plain();
            }
        }
    }
}

pub(super) fn bump(mover: &mut Mover, bodies: &[Body]) {
    const GAP: f64 = 0.25;
    let MoverData::Missile(missile) = &mut mover.data else {
        return;
    };
    if !missile.flying() {
        return;
    }
    let [x, y, z] = missile.pos();
    let hit = bodies.iter().any(|body| {
        let half = body.size.map(|side| side / 2.0);
        body.class == Class::Other
            && !body.kind.ends_with("_display")
            && !matches!(&*body.kind, "minecraft:interaction" | "minecraft:marker")
            && (body.pos[0] - x).abs() < 0.5 + GAP + half[0]
            && (body.pos[2] - z).abs() < 0.5 + GAP + half[2]
            && body.pos[1] < y + 1.0 + GAP
            && body.pos[1] + body.size[1] > y - GAP
    });
    if hit {
        missile.touch(Touch::Other);
    }
}

fn seen(missile: &Missile) -> Seen {
    Seen {
        detonating: missile.detonating(),
        can_lock: missile.can_lock(),
        ahead: missile.ahead(),
    }
}

pub(super) fn tracked(dimension: &str) -> Vec<Tracked> {
    TRACKED
        .lock()
        .map(|all| {
            all.iter()
                .filter(|(d, _)| d == dimension)
                .map(|(_, t)| t.clone())
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn begin(dimension: &str) {
    if let Ok(mut all) = TRACKED.lock() {
        all.retain(|(d, _)| d != dimension);
    }
}

pub(super) mod save {
    use rustbm::missile::{Missile, Saved};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    struct Form {
        saved: Saved,
        pos: [f64; 3],
        aim: [f64; 2],
    }

    pub fn serialize<S: Serializer>(missile: &Missile, s: S) -> Result<S::Ok, S::Error> {
        Form {
            saved: missile.saved(),
            pos: missile.pos(),
            aim: missile.aim(),
        }
        .serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Box<Missile>, D::Error> {
        let mut form = Form::deserialize(d)?;

        form.saved.motion = [0.0; 3];
        form.saved.cruise = [0.0; 3];
        form.saved.target = None;
        let missile = Missile::restore(&form.saved, form.pos, form.aim)
            .ok_or_else(|| serde::de::Error::custom("a missile with no kind or no finite place"))?;
        Ok(Box::new(missile))
    }
}

pub(super) fn label(item: Item) -> String {
<<<<<<< HEAD
    let words = item_key(item)
        .trim_start_matches("rustbm:")
        .replace('_', " ");
=======
    let words = item_key(item).trim_start_matches("rustbm:").replace('_', " ");
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    let mut rest = words.chars();
    let first = rest.next();
    first
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(rest)
        .collect()
}

pub(super) fn item_key(item: Item) -> String {
    match item {
<<<<<<< HEAD
        Item::Missile(id) => {
            rustbm::explosive::Kind::from_id(id).map_or_else(String::new, |kind| {
                format!(
                    "rustbm:{}_missile",
                    kind.block().trim_end_matches("_explosives")
                )
            })
        }
=======
        Item::Missile(id) => rustbm::explosive::Kind::from_id(id).map_or_else(String::new, |kind| {
            format!(
                "rustbm:{}_missile",
                kind.block().trim_end_matches("_explosives")
            )
        }),
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        Item::Special(meta) => {
            let index = usize::from(meta.saturating_sub(1).min(3));
            format!("rustbm:{}", SPECIAL[index])
        }
    }
}

fn items() -> impl Iterator<Item = Item> {
    let kinds = rustbm::explosive::Kind::ALL.into_iter();
    kinds
        .filter(|kind| *kind != rustbm::explosive::Kind::SMine)
        .map(|kind| Item::Missile(kind.id()))
        .chain((1..=SPECIAL.len() as u8).map(Item::Special))
}

pub(super) fn item_of(id: &str) -> Option<Item> {
    items().find(|item| item_key(*item) == id)
}

pub(super) fn keys(r: &mut dyn Registrar) -> Vec<(ItemKey, Item)> {
    items()
        .map(|item| (r.item_key(&item_key(item)), item))
        .collect()
}

fn turn_of(aim: [f64; 2]) -> [f32; 2] {
    aim.map(|a| -a as f32)
}

fn mover_of(missile: Missile) -> Mover {
    let look = Look::Item(item_key(missile.payload().item()));
    let aim = turn_of(missile.aim());
    Mover::new(
        look,
        missile.pos(),
        missile.saved().motion,
        aim,
        MoverData::Missile(Box::new(missile)),
    )
}

fn spawn(game: &mut Game, missile: Missile) -> Option<u32> {
    movers::spawn(game.host, game.level, mover_of(missile))
}

pub(super) fn wait_on_pad(game: &mut Game, missile: Missile) -> Option<u32> {
    spawn(game, missile)
}

pub(super) fn launch(game: &mut Game, id: u32, target: [f64; 3], climb: f64) -> bool {
    edit(game, id, |missile, scene, acts| {
        missile.launch(target, climb, scene, acts)
    })
    .unwrap_or(false)
}

pub(super) fn fire(game: &mut Game, missile: Missile, target: [f64; 3], climb: f64) -> bool {
    let Some(id) = spawn(game, missile) else {
        return false;
    };
    launch(game, id, target, climb)
}

pub(super) fn lock(game: &mut Game, pad: [i32; 3], target: u32) -> bool {
    let dimension = game.level.dimension_id().to_string();
    movers::ensure(game.host, game.level);
    let pad = pad.map(f64::from);
    let ids: Vec<Id> = movers::seen(&dimension)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    ids.into_iter().any(|id| {
        edit(game, id, |m, _, _| {
            m.saved().pad == Some(pad) && m.aim_at(target)
        })
        .unwrap_or(false)
    })
}

pub(super) fn lock_body(game: &mut Game, body: u32, target: u32) -> bool {
    let dimension = game.level.dimension_id().to_string();
    movers::missile_of_body(&dimension, body)
        .and_then(|id| edit(game, id, |m, _, _| m.aim_at(target)))
        .unwrap_or(false)
}

pub(super) fn remove(game: &mut Game, id: u32) {
    let dimension = game.level.dimension_id().to_string();
    movers::ensure(game.host, game.level);
    let Some(mover) = movers::take_missile(&dimension, id) else {
        return;
    };
    movers::discard_mover(game.host, &mover);
}

fn edit<R>(
    game: &mut Game,
    id: Id,
    f: impl FnOnce(&mut Missile, &mut dyn Scene, &mut Vec<Act>) -> R,
) -> Option<R> {
    let dimension = game.level.dimension_id().to_string();
    movers::ensure(game.host, game.level);
    let mut mover = movers::take_missile(&dimension, id)?;
    let others = movers::seen(&dimension);
    let mut acts = Vec::new();
    let mut out = None;
    if let MoverData::Missile(missile) = &mut mover.data {
        let mut scene = Air {
            game: &mut *game,
            others: &others,
        };
        out = Some(f(missile, &mut scene, &mut acts));
    }
    finish(game, &mut mover, acts);
    movers::put(&dimension, mover);
    out
}

pub(super) fn step(mover: &mut Mover, game: &mut Game, others: &[Other]) -> Fate {
    let me = mover.id;
    let mut acts = Vec::new();
    let fate = {
        let MoverData::Missile(missile) = &mut mover.data else {
            return Fate::Gone;
        };
        let mut scene = Air {
            game: &mut *game,
            others,
        };
        missile.tick(me, &mut scene, &mut acts)
    };
    finish(game, mover, acts);
    fate
}

fn finish(game: &mut Game, mover: &mut Mover, acts: Vec<Act>) {
    let MoverData::Missile(missile) = &mover.data else {
        return;
    };
    let view = Tracked {
        id: mover.id,
        pos: missile.pos(),
        target: missile.saved().target,
        item: missile.payload().item(),
    };
    let (pos, aim, motion) = (missile.pos(), missile.aim(), missile.saved().motion);
    mover.pos = pos;
    mover.rot = turn_of(aim);
    mover.motion = motion;
    carry(game, view, acts);
}

fn carry(game: &mut Game, view: Tracked, acts: Vec<Act>) {
    let dimension = game.level.dimension_id().to_string();
    for act in acts {
        match act {
            Act::Boom { at, boom } => match boom {
                Boom::Plain(power) => {
                    let _ = game.level.explode(
                        game.host,
                        None,
                        at,
                        power,
                        false,
                        ExplosionInteraction::Block,
                        ExplosionSettings::default(),
                    );
                }
                Boom::Blast { what, source } => blast::start(&dimension, what, source, at),
            },
            Act::Sound {
                name,
                at,
                volume,
                pitch,
            } => game.play_sound(name, at, volume, pitch),
            Act::Track => {
                if let Ok(mut all) = TRACKED.lock() {
                    all.push((dimension.clone(), view.clone()));
                }
            }
            Act::Claim(cell) => launcher::claim(game, cell, view.id),
            Act::Drop { item, at, kick } => drop_item(game, item, at, kick),
            Act::Spawn(missile) => {
                let _ = spawn(game, *missile);
            }
        }
    }
}

fn drop_item(game: &mut Game, item: Item, at: [f64; 3], kick: [f64; 3]) {
    if let Some(entity) =
        protection::drop_item(game, &item_key(item), at, 10).and_then(|id| game.host.entity(id))
    {
        let _ = entity.set_velocity(game.host, kick);
    }
}

pub(super) fn emp(game: &mut Game, centre: [f64; 3], radius: f64) {
    let dimension = game.level.dimension_id().to_string();
    movers::ensure(game.host, game.level);
    for (id, pos, _) in movers::seen(&dimension) {
        if (pos[0] - centre[0]).hypot(pos[2] - centre[2]) > radius {
            continue;
        }
        let Some(mover) = movers::take_missile(&dimension, id) else {
            continue;
        };

        let item = match &mover.data {
            MoverData::Missile(missile) if missile.flying() => item_key(missile.payload().item()),
            _ => {
                movers::put(&dimension, mover);
                continue;
            }
        };
        let _ = protection::drop_item(game, &item, mover.pos, 10);
        movers::discard_mover(game.host, &mover);
    }
}

pub(super) fn set_off(game: &mut Game, entity: EntityRef) {
    let tags = entity.tags(&*game.host).unwrap_or_default();
    if let Some((kind, facing)) = super::explosive::lit_of(&tags) {
        super::explosive::burst(game.host, entity, kind, facing);
        return;
    }
    if entity
        .kind(&*game.host)
        .is_some_and(|kind| kind.id(&*game.host) == "minecraft:tnt")
    {
        entity.discard(game.host);
        return;
    }
    let _ = edit(game, entity.id(), |missile, _, _| missile.set_off());
}
