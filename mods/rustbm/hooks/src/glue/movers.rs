use std::sync::Mutex;

use rustbm::blasts::flying_block::{FlyingBlock, Landing};
use std::f32::consts::FRAC_1_SQRT_2;

<<<<<<< HEAD
=======
use rustbm::blasts::{Act, Class, Name};
use rustbm::fragment::{Fate, Fragment};
use rustbm::grenade::Grenade;
use rustbm::missile::Missile;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Game, machine};
use rustbm::blasts::{Act, Class, Name};
use rustbm::fragment::{Fate, Fragment};
use rustbm::grenade::Grenade;
use rustbm::missile::Missile;
use serde::{Deserialize, Serialize};

use super::blast;
use super::flying_block;
use super::fragment::Engine;
use super::missile;
use super::protection;

const ITEM_DISPLAY: &str = "minecraft:item_display";
const BLOCK_DISPLAY: &str = "minecraft:block_display";

const FRAGMENT_TAG: &str = "icbm_fragment";

const BEAM_TAG: &str = "icbm_beam";

const GRENADE_TAG: &str = "icbm_grenade";

const MISSILE_TAG: &str = "icbm_missile";

const BODY_KIND: &str = "rustbm:missile_body";

const BODY_PATH: &str = "missile_body";

const BODY_SIZE: f64 = 1.0;

const BODY_TRACKING_CHUNKS: i32 = 10;

const FLYING_TAG: &str = "icbm_flying_block";

const TELEPORT_TICKS: i32 = 2;

const BEAM_TICKS: u32 = 400;

const BEAM_HEIGHT: f32 = 64.0;

const REACH_MARGIN: f64 = 2.0;

const CLUSTER: f64 = 32.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) enum Look {
    Item(String),

    Block(String),
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "FlyingBlock")]
struct FlyingBlockDef {
    block: Name,
    metadata: i32,
    gravity: f32,
    yaw_change: f32,
    pitch_change: f32,
    yaw: f32,
    pitch: f32,
    age: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) enum MoverData {
    Fragment(Fragment),

    Flying {
        #[serde(with = "FlyingBlockDef")]
        block: FlyingBlock,
        collided: bool,
    },

    Grenade(Grenade),

    Missile(#[serde(with = "super::missile::save")] Box<Missile>),

    Beam(u32),
}

impl MoverData {
    fn tag(&self) -> &'static str {
        match self {
            Self::Fragment(_) => FRAGMENT_TAG,
            Self::Flying { .. } => FLYING_TAG,
            Self::Grenade(_) => GRENADE_TAG,
            Self::Missile(_) => MISSILE_TAG,
            Self::Beam(_) => BEAM_TAG,
        }
    }

    fn transform(&self) -> Transformation {
        match self {
            Self::Fragment(_) => Transformation {
                scale: [0.5; 3],
                ..Transformation::IDENTITY
            },
            Self::Flying { .. } => Transformation {
                translation: [-0.49, 0.0, -0.49],
                scale: [0.98; 3],
                ..Transformation::IDENTITY
            },
            Self::Grenade(_) => Transformation::IDENTITY,

            Self::Missile(_) => Transformation {
                left_rotation: [FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2],
                ..Transformation::IDENTITY
            },
            Self::Beam(_) => Transformation {
                translation: [0.45, 0.0, 0.45],
                scale: [0.1, BEAM_HEIGHT, 0.1],
                ..Transformation::IDENTITY
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Mover {
    #[serde(skip)]
    pub(super) id: u32,

    #[serde(skip)]
    pub(super) body: u32,
    look: Look,
    pub(super) pos: [f64; 3],
    pub(super) motion: [f64; 3],

    pub(super) rot: [f32; 2],
    pub(super) data: MoverData,
}

pub(super) enum Step {
    Fly,

    Gone,

    Land(Landing),
}

impl Mover {
    pub(super) fn new(
        look: Look,
        pos: [f64; 3],
        motion: [f64; 3],
        rot: [f32; 2],
        data: MoverData,
    ) -> Self {
        Self {
            id: 0,
            body: 0,
            look,
            pos,
            motion,
            rot,
            data,
        }
    }

    fn step(
        &mut self,
        scene: &mut Engine,
        acts: &mut Vec<Act>,
        impacts: &mut Vec<(u32, i32)>,
    ) -> Step {
        if !scene.loaded(self.pos) {
            return Step::Gone;
        }
        match &mut self.data {
            MoverData::Fragment(fragment) => {
                fragment.pos = self.pos;
                fragment.motion = self.motion;
                let fate = super::fragment::step(fragment, scene, acts);
                self.pos = fragment.pos;
                self.motion = fragment.motion;
                self.rot = [fragment.yaw as f32, fragment.pitch as f32];
                if fate == Fate::Gone {
                    Step::Gone
                } else {
                    Step::Fly
                }
            }
            MoverData::Flying { block, collided } => {
                let Look::Block(name) = &self.look else {
                    return Step::Gone;
                };
                let step = flying_block::step(
                    block,
                    collided,
                    name,
                    &mut self.pos,
                    &mut self.motion,
                    &*scene,
                    impacts,
                );
                self.rot = [block.yaw, block.pitch];
                step
            }
            MoverData::Grenade(grenade) => {
                grenade.pos = self.pos;
                grenade.motion = self.motion;
                let fate = grenade.tick(scene, acts);
                self.pos = grenade.pos;
                self.motion = grenade.motion;
                self.rot = [grenade.yaw as f32, grenade.pitch as f32];
                if fate == Fate::Gone {
                    Step::Gone
                } else {
                    Step::Fly
                }
            }

            MoverData::Missile(_) => Step::Fly,
            MoverData::Beam(age) => {
                *age += 1;
                if *age >= BEAM_TICKS {
                    Step::Gone
                } else {
                    Step::Fly
                }
            }
        }
    }
}

static SAVED: AttachmentType<Vec<Mover>> = AttachmentType {
    namespace: "rustbm",
    name: "movers",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |saved| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, saved);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

struct Lane {
    dimension: String,
    ready: bool,
    movers: Vec<Mover>,
}

static LANES: Mutex<Vec<Lane>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let declared = r
        .declare_general_entity(
            BODY_PATH,
            GeneralEntityCategory::Misc,
            BODY_SIZE,
            BODY_SIZE,
            GeneralSavePolicy::NoSave,
            true,
            BODY_TRACKING_CHUNKS,
            1,
            1,
            &[],
        )
        .and_then(|()| r.set_general_entity_pickable(BODY_PATH, true));
    if let Err(error) = declared {
        log::error!("{BODY_KIND}: {error:?}");
    }
}

fn lane<R>(dimension: &str, f: impl FnOnce(&mut Lane) -> R) -> Option<R> {
    let mut all = LANES.lock().ok()?;
    let index = match all.iter().position(|lane| lane.dimension == dimension) {
        Some(index) => index,
        None => {
            all.push(Lane {
                dimension: dimension.to_string(),
                ready: false,
                movers: Vec::new(),
            });
            all.len() - 1
        }
    };
    Some(f(&mut all[index]))
}

pub fn forget(dimension: &str) {
    if let Ok(mut all) = LANES.lock() {
        all.retain(|lane| lane.dimension != dimension);
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    ensure(host, level);
    let dimension = level.dimension_id();
    let Some(mut movers) = lane(dimension, |lane| std::mem::take(&mut lane.movers)) else {
        return;
    };
    movers.retain(|mover| !ban_grenade(host, level, mover));
    movers.retain(|mover| !lost(host, mover));
    missile::begin(dimension);
    if movers.is_empty() {
        missile::keep_loaded(host, level, &[]);
        return;
    }
    missile::contacts(&mut movers);
    let others = missile::others(&movers);
    movers.sort_by_key(|mover| cluster(mover.pos));
    let mut groups: Vec<Vec<Mover>> = Vec::new();
    for mover in movers {
        match groups.last_mut() {
            Some(group) if cluster(group[0].pos) == cluster(mover.pos) => group.push(mover),
            _ => groups.push(vec![mover]),
        }
    }
    let mut kept = Vec::new();
    let mut pending = Vec::new();
    for group in groups {
        advance(host, level, group, &others, &mut kept, &mut pending);
    }

    for (id, motion) in pending {
        if let Some(mover) = kept.iter_mut().find(|mover| mover.id == id) {
            add_motion(mover, motion);
        }
    }

    if let Err(error) = SAVED.set(host, Holder::Level, kept.clone()) {
        log::error!("rustbm's movers were not saved: {error:?}");
    }
    missile::keep_loaded(host, level, &kept);
    let _ = lane(dimension, |lane| lane.movers.extend(kept));
}

fn advance(
    host: &mut dyn ServerHost,
    level: LevelRef,
    group: Vec<Mover>,
    others: &[missile::Other],
    kept: &mut Vec<Mover>,
    pending: &mut Vec<(u32, [f64; 3])>,
) {
    let (lo, hi) = bounds(&group);
    let centre = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.0);
    let reach = (0..3).map(|i| (hi[i] - lo[i]) / 2.0).fold(0.0, f64::max);
    let (entities, bodies) = blast::bodies_near(host, level, centre, reach);
    let mut game = Game::at(host, level);
    let mut acts = Vec::new();
    let mut impacts = Vec::new();
    let mut moved = Vec::new();
    let mut gone = Vec::new();
    let mut landed = Vec::new();
    let mut missiles = Vec::new();
    {
        let mut scene = Engine::new(&mut game, &bodies);
        for mut mover in group {
            if matches!(mover.data, MoverData::Missile(_)) {
                missiles.push(mover);
                continue;
            }
            match mover.step(&mut scene, &mut acts, &mut impacts) {
                Step::Gone => gone.push(mover),
                Step::Fly => moved.push(mover),
                Step::Land(landing) => landed.push((mover, landing)),
            }
        }
    }
    for mut mover in missiles {
        missile::bump(&mut mover, &bodies);
        match missile::step(&mut mover, &mut game, others) {
            rustbm::missile::Fate::Flying => moved.push(mover),
            rustbm::missile::Fate::Gone => gone.push(mover),
        }
    }
    acts.retain(|act| match *act {
        Act::Push { body, motion } => {
            match (bodies.get(body as usize), entities.get(body as usize)) {
                (Some(body), Some(entity)) if body.class == Class::Flying => {
                    pending.push((entity.id(), motion));
                    false
                }
                _ => true,
            }
        }
        _ => true,
    });
    blast::carry(&mut game, &entities, acts);
    for (body, amount) in impacts {
        if let Some(&entity) = entities.get(body as usize) {
            entity.hurt(game.host, flying_block::DAMAGE, amount as f32, None, None);
        }
    }
    for mover in &moved {
        if let Some(entity) = game.host.entity(mover.id) {
            entity.teleport_to(game.host, mover.pos, Some(mover.rot));
        }
        if let Some(body) = body_entity(&*game.host, mover.body) {
            body.teleport_to(game.host, mover.pos, None);
        }
    }
    for mover in &gone {
        discard_mover(game.host, mover);
    }
    for (mover, landing) in landed {
        if let Look::Block(name) = &mover.look {
            flying_block::land(&mut game, &landing, name);
        }
        discard_mover(game.host, &mover);
    }
    kept.extend(moved);
}

fn ban_grenade(host: &mut dyn ServerHost, level: LevelRef, mover: &Mover) -> bool {
    let MoverData::Grenade(grenade) = &mover.data else {
        return false;
    };
    if !super::grenade::banned(&*host, level.dimension_id(), mover.pos, grenade.kind) {
        return false;
    }
    if let Some(entity) = host.entity(mover.id) {
        entity.discard(host);
    }
    let id = format!(
        "rustbm:{}_grenade",
        grenade.kind.block().trim_end_matches("_explosives")
    );
    protection::drop_item(&mut Game::at(host, level), &id, mover.pos, 10);
    true
}

fn lost(host: &mut dyn ServerHost, mover: &Mover) -> bool {
    if !matches!(mover.data, MoverData::Missile(_)) || host.entity(mover.id).is_some() {
        return false;
    }
    discard_mover(host, mover);
    true
}

pub(super) fn settle(host: &mut dyn ServerHost, level: LevelRef, center: [f64; 3], range: f64) {
    settle_if(host, level, |m| blast::within(center, m.pos, range));
}

pub(super) fn settle_floating(
    host: &mut dyn ServerHost,
    level: LevelRef,
    centre: [f64; 3],
    radius: f64,
    up: f64,
) {
    settle_if(host, level, |m| {
        let p = m.pos;
        matches!(&m.data, MoverData::Flying { block, .. } if block.gravity == 0.0)
            && (p[0] - centre[0]).abs() <= radius
            && (p[2] - centre[2]).abs() <= radius
            && p[1] >= centre[1] - radius
            && p[1] <= centre[1] + up
    });
}

fn settle_if(host: &mut dyn ServerHost, level: LevelRef, keep: impl Fn(&Mover) -> bool) {
    let Some(near) = lane(level.dimension_id(), |lane| {
        let (near, far): (Vec<Mover>, Vec<Mover>) = std::mem::take(&mut lane.movers)
            .into_iter()
            .partition(|m| matches!(m.data, MoverData::Flying { .. }) && keep(m));
        lane.movers = far;
        near
    }) else {
        return;
    };
    let mut game = Game::at(host, level);
    for mover in near {
        if let Some(entity) = game.host.entity(mover.id) {
            entity.discard(game.host);
        }
        if let Look::Block(name) = &mover.look {
            game.set_block(mover.pos.map(|c| c.floor() as i32), name);
        }
    }
}

fn bounds(group: &[Mover]) -> ([f64; 3], [f64; 3]) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for mover in group {
        for i in 0..3 {
            for c in [mover.pos[i], mover.pos[i] + mover.motion[i]] {
                lo[i] = lo[i].min(c);
                hi[i] = hi[i].max(c);
            }
        }
    }
    (lo.map(|c| c - REACH_MARGIN), hi.map(|c| c + REACH_MARGIN))
}

fn cluster(pos: [f64; 3]) -> [i32; 2] {
    [
        (pos[0] / CLUSTER).floor() as i32,
        (pos[2] / CLUSTER).floor() as i32,
    ]
}

pub(super) fn is_shot(kind: &str, tags: &[String]) -> bool {
    kind == BODY_KIND
        || tags
            .iter()
            .any(|tag| tag == FRAGMENT_TAG || tag == BEAM_TAG)
}

fn body_entity(host: &dyn ServerHost, id: u32) -> Option<EntityRef> {
    if id == 0 {
        return None;
    }
    let entity = host.entity(id)?;
    (entity.kind(host)?.id(host) == BODY_KIND).then_some(entity)
}

pub(super) fn discard_mover(host: &mut dyn ServerHost, mover: &Mover) {
    if let Some(entity) = host.entity(mover.id) {
        entity.discard(host);
    }
    if let Some(body) = body_entity(&*host, mover.body) {
        body.discard(host);
    }
}

fn summon_body(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3]) -> Option<u32> {
    let Some(body) =
        level.spawn_entity(host, BODY_KIND, pos, &EntitySpawn::new(SpawnBody::General))
    else {
        log::error!("{BODY_KIND}: no body spawned at {pos:?}");
        return None;
    };
    Some(body.id())
}

fn add_motion(mover: &mut Mover, motion: [f64; 3]) {
    for (velocity, push) in mover.motion.iter_mut().zip(motion) {
        *velocity += push;
    }
}

pub(super) fn push(entity: EntityRef, motion: [f64; 3]) -> bool {
    let id = entity.id();
    let Ok(mut all) = LANES.lock() else {
        return false;
    };
    let Some(mover) = all
        .iter_mut()
        .flat_map(|lane| lane.movers.iter_mut())
        .find(|mover| mover.id == id)
    else {
        return false;
    };
    add_motion(mover, motion);
    true
}

pub(super) fn spawn(host: &mut dyn ServerHost, level: LevelRef, mover: Mover) -> Option<u32> {
    ensure(host, level);
    let mover = summon(host, level, mover)?;
    let id = mover.id;
    let _ = lane(level.dimension_id(), |lane| lane.movers.push(mover));
    Some(id)
}

pub(super) fn take_missile(dimension: &str, id: u32) -> Option<Mover> {
    lane(dimension, |lane| {
        let index = lane
            .movers
            .iter()
            .position(|mover| mover.id == id && matches!(mover.data, MoverData::Missile(_)))?;
        Some(lane.movers.remove(index))
    })
    .flatten()
}

pub(super) fn missile_of_body(dimension: &str, body: u32) -> Option<u32> {
    lane(dimension, |lane| {
        lane.movers
            .iter()
            .find(|mover| body != 0 && mover.body == body)
            .map(|mover| mover.id)
    })
    .flatten()
}

pub(super) fn put(dimension: &str, mover: Mover) {
    let _ = lane(dimension, |lane| lane.movers.push(mover));
}

pub(super) fn seen(dimension: &str) -> Vec<missile::Other> {
    lane(dimension, |lane| missile::others(&lane.movers)).unwrap_or_default()
}

pub(super) fn remove_beams(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) {
    ensure(host, level);
    let gone = lane(level.dimension_id(), |lane| {
        let (gone, kept): (Vec<Mover>, Vec<Mover>) = std::mem::take(&mut lane.movers)
            .into_iter()
            .partition(|mover| mover.pos == at && matches!(mover.data, MoverData::Beam(_)));
        lane.movers = kept;
        gone
    })
    .unwrap_or_default();
    for mover in gone {
        if let Some(entity) = host.entity(mover.id) {
            entity.discard(host);
        }
    }
}

pub(super) fn ensure(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id();
    if lane(dimension, |lane| lane.ready).unwrap_or(true) {
        return;
    }
    let saved = SAVED
        .get_existing(host, Holder::Level)
        .ok()
        .flatten()
        .unwrap_or_default();
    clear_leftovers(host, level, &saved);
    let restored: Vec<Mover> = saved
        .into_iter()
        .filter_map(|mover| summon(host, level, mover))
        .collect();
    let _ = lane(dimension, |lane| {
        lane.ready = true;
        lane.movers.extend(restored);
    });
}

fn clear_leftovers(host: &mut dyn ServerHost, level: LevelRef, saved: &[Mover]) {
    if saved.is_empty() {
        return;
    }
    let (lo, hi) = bounds(saved);
    let found = level.entities_in(host, lo, hi).unwrap_or_default();
    for entity in found {
        let kind = entity.kind(&*host).map(|k| k.id(&*host));
        let kind = kind.as_deref().unwrap_or_default();
        if is_shot(kind, &entity.tags(&*host).unwrap_or_default()) {
            let (uuid, pos) = (entity.uuid(host), entity.position(&*host));
            if let Some(uuid) = uuid {
                missile::release_leftover(host, level, uuid, pos);
            }
            entity.discard(host);
        }
    }
}

fn summon(host: &mut dyn ServerHost, level: LevelRef, mut mover: Mover) -> Option<Mover> {
    let kind = match mover.look {
        Look::Item(_) => ITEM_DISPLAY,
        Look::Block(_) => BLOCK_DISPLAY,
    };
    let mut nbt = Compound::default();
    nbt.insert(
        "Tags".into(),
        Tag::List(vec![Tag::String(mover.data.tag().into())]),
    );
    let id = host.summon(level.dimension_id(), kind, mover.pos, nbt)?;
    let entity = host.entity(id)?;
    let game = Game::at(host, level);
    let Some(display) = game.host.display(entity) else {
        entity.discard(game.host);
        return None;
    };
    match &mover.look {
        Look::Item(name) => {
            if let Some(stack) = game.key(name).map(ItemStack::of) {
                let _ = display.set_item(game.host, Some(stack));

                if matches!(mover.data, MoverData::Missile(_)) {
                    let _ = display.set_item_context(game.host, ItemDisplayContext::Fixed);
                }
            }
        }
        Look::Block(name) => {
            if let Some(state) = game.host.block_state_id(name) {
                let _ = display.set_block_state(game.host, state);
            }
        }
    }
    let _ = display.set_teleport_duration(game.host, TELEPORT_TICKS);
    let _ = display.set_transformation(game.host, mover.data.transform());
    mover.id = id;
    if matches!(mover.data, MoverData::Missile(_)) {
        mover.body = summon_body(host, level, mover.pos).unwrap_or(0);
    }
    Some(mover)
}
