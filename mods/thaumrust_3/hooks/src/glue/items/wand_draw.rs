//! What the held wands look like: the scorch of the Wand of Fire, the bolts of the Wand of Lightning, and the beam and
//! the cracks of the Wand of Excavation. What they do is in `attack_wands` and `world_wands`.
//!
//! A client knows only of its own player that it uses something, so the server tells everyone near, each held tick.

use super::attack_wands::{LIGHTNING_RANGE, pointed};
use super::world_wands::{aim_at, block_hit, look_hit};
use crate::glue::client::glow::{self, Glow};
use crate::glue::client::{particle_light, particles};
use crate::glue::entities::mobs::wisp_look;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};
use tc::items::charged_wand::ChargedWand;
use tc::items::excavation::{self as digging, Aim};
use tc::net::{self, EFFECT_RANGE};
use tc::render::arcane_bore::{FLASH_ALPHA, FLASH_FRAMES};
use tc::render::crystals::blades;
use tc::render::lightning::{Bolt, Strip};

type Vec3 = [f64; 3];

/// How far off a player's stream is drawn, as the beam's on fancy graphics.
const SIGHT: f64 = 50.0;
/// The ticks a stream goes on without a word from the server.
const PATIENCE: i32 = 10;

static WORDS: OnceLock<ToClient<Word>> = OnceLock::new();
static CRACKS: LazyLock<Mutex<HashMap<u128, Crack>>> = LazyLock::new(Mutex::default);
static SCENE: LazyLock<Mutex<Scene>> = LazyLock::new(Mutex::default);

fn cracks() -> MutexGuard<'static, HashMap<u128, Crack>> {
    CRACKS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn scene() -> MutexGuard<'static, Scene> {
    SCENE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    for kind in [Kind::Fire, Kind::Lightning, Kind::Excavation] {
        let item = r.item_key(kind.wand().id());
        r.item_part(item, Held(kind));
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let words = view.play_to_client_typed::<Word>(
        PayloadId("thaumrust_3:wand_stream".into()),
        |word, _| {
            scene().hear(word);
            Ok(())
        },
    );
    let _ = WORDS.set(words);
}

/// `server_stopped`.
pub fn stopped() {
    cracks().clear();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Fire,
    Lightning,
    Excavation,
}

impl Kind {
    fn wand(self) -> ChargedWand {
        match self {
            Self::Fire => ChargedWand::Fire,
            Self::Lightning => ChargedWand::Lightning,
            Self::Excavation => ChargedWand::Excavation,
        }
    }
}

/// What the server tells of a player: the wand in use, or that it rests, and what the lightning hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Word {
    user: u32,
    kind: Option<Kind>,
    target: Option<u32>,
}

const WORD_BYTES: usize = 9;
/// No entity has this id.
const NOTHING: u32 = u32::MAX;

impl Word {
    fn pack(self) -> [u8; WORD_BYTES] {
        let mut bytes = [0; WORD_BYTES];
        bytes[0] = match self.kind {
            None => 0,
            Some(Kind::Fire) => 1,
            Some(Kind::Lightning) => 2,
            Some(Kind::Excavation) => 3,
        };
        bytes[1..5].copy_from_slice(&self.user.to_le_bytes());
        bytes[5..].copy_from_slice(&self.target.unwrap_or(NOTHING).to_le_bytes());
        bytes
    }

    /// What is missing from a word that is too short reads as nothing.
    fn unpack(bytes: &[u8]) -> Self {
        let number = |at: usize| {
            let part = bytes.get(at..at + 4).and_then(|part| part.try_into().ok());
            part.map_or(NOTHING, u32::from_le_bytes)
        };
        Self {
            user: number(1),
            kind: match bytes.first() {
                Some(1) => Some(Kind::Fire),
                Some(2) => Some(Kind::Lightning),
                Some(3) => Some(Kind::Excavation),
                _ => None,
            },
            target: Some(number(5)).filter(|id| *id != NOTHING),
        }
    }
}

impl PayloadCodec for Word {
    fn encode(&self, out: &mut PayloadWriter) {
        out.bytes(&self.pack(), WORD_BYTES);
    }

    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        input.bytes(WORD_BYTES).map(Self::unpack)
    }

    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        payload_schema_leaf("thaumrust_3:wand_stream/1")
    }
}

// The server's side.

/// A second part on each of the three wands, beside the one that does its work.
struct Held(Kind);

#[mod_api::horizon_part]
impl ItemPart for Held {
    fn on_use_tick(&self, host: HostSide<'_>, event: &mut OnUseTickEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().filter(|_| event.entity.is_none()) else {
            return;
        };
        let target = match self.0 {
            Kind::Lightning => pointed(&*host, player).map(|target| target.id()),
            Kind::Fire | Kind::Excavation => None,
        };
        tell(host, player, Some(self.0), target);
        if self.0 == Kind::Excavation {
            let potency = super::attack_wands::enchants(event.stack).potency;
            let aim = aim(host, player, potency);
            let mark = cracks().entry(player.uuid()).or_default().dig(aim);
            show(host, player, mark);
        }
    }

    fn on_stop_using(&self, host: HostSide<'_>, event: &mut OnStopUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().filter(|_| event.entity.is_none()) else {
            return;
        };
        tell(host, player, None, None);
        // The digging goes on where it was after a pull that ran its whole time.
        if self.0 == Kind::Excavation && event.time_left > 0 {
            let crack = cracks().remove(&player.uuid());
            show(host, player, crack.and_then(|mut crack| crack.clear()));
        }
    }
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, kind: Option<Kind>, target: Option<u32>) {
    let me = player.entity();
    let word = Word {
        user: me.id(),
        kind,
        target,
    };
    let (Some(level), Some(from)) = (me.level(&*host), me.position(&*host)) else {
        return;
    };
    let Some(words) = WORDS.get() else {
        return;
    };
    for viewer in level.online_players(&*host).unwrap_or_default() {
        let at = viewer.entity().position(&*host);
        if at.is_some_and(|at| net::receives(from, at, EFFECT_RANGE))
            && let Err(error) = words.send(host, viewer, &word)
        {
            log::debug!("a wand's stream was not told: {error:?}");
        }
    }
}

/// How far a player has dug, for the cracks: the same sum as in `excavation::Digs`, which keeps its own to itself.
#[derive(Debug, Default)]
struct Crack {
    pos: Option<[i32; 3]>,
    sum: f32,
    /// The stage the clients show, from 0 to 9.
    shown: Option<i32>,
}

/// A block and the stage of its cracks; `OFF` takes them off.
type Mark = ([i32; 3], i32);
const OFF: i32 = -1;

impl Crack {
    fn clear(&mut self) -> Option<Mark> {
        let last = std::mem::take(self);
        last.shown.and(last.pos).map(|pos| (pos, OFF))
    }

    /// One held tick (`ItemWandExcavation#onUsingItemTick`). Gives what the clients must hear, if anything.
    fn dig(&mut self, aim: Option<Aim>) -> Option<Mark> {
        let Some(aim) = aim else {
            return self.clear();
        };
        let needed = aim.needed?;
        if self.pos != Some(aim.pos) {
            let mark = self.clear();
            self.pos = Some(aim.pos);
            return mark;
        }
        if self.sum >= needed {
            return self.clear();
        }
        let stage = (self.sum > 0.0).then(|| (self.sum / needed * 9.0) as i32);
        self.sum += aim.speed;
        if stage.is_none() || stage == self.shown {
            return None;
        }
        self.shown = stage;
        stage.map(|stage| (aim.pos, stage))
    }
}

fn show(host: &mut dyn ServerHost, player: PlayerRef, mark: Option<Mark>) {
    if let Some((pos, stage)) = mark
        && let Some(level) = player.entity().level(&*host)
    {
        // Not the player's own id: the game does not send players the cracks they make themselves.
        let breaker = i32::MIN.wrapping_add(player.entity().id().cast_signed());
        level.set_break_progress(host, breaker, pos, stage);
    }
}

fn aim(host: &mut dyn ServerHost, player: PlayerRef, potency: u32) -> Option<Aim> {
    let level = player.entity().level(&*host)?;
    let pos = look_hit(&*host, level, player)?.block;
    aim_at(host, level, player, pos, potency)
}

// Both sides.

fn along(from: Vec3, look: Vec3, far: f64) -> Vec3 {
    std::array::from_fn(|i| from[i] + look[i] * far)
}

// The client's side: what there is to see.

#[derive(Default)]
struct Scene {
    dimension: String,
    streams: HashMap<u32, Stream>,
    scorches: Vec<Scorch>,
    bolts: Vec<Bolt>,
    beams: HashMap<u32, Beam>,
}

/// A wand in use.
#[derive(Debug, Clone, Copy)]
struct Stream {
    kind: Kind,
    target: Option<u32>,
    ticks: i32,
    /// The ticks since the server's last word.
    silent: i32,
}

impl Scene {
    fn hear(&mut self, word: Word) {
        let Some(kind) = word.kind else {
            self.streams.remove(&word.user);
            return;
        };
        let known = self.streams.get(&word.user);
        let ticks = known.filter(|known| known.kind == kind);
        let stream = Stream {
            kind,
            target: word.target,
            ticks: ticks.map_or(0, |known| known.ticks),
            silent: 0,
        };
        self.streams.insert(word.user, stream);
    }

    /// The streams that go on this tick, each with its count from 1.
    fn running(&mut self) -> Vec<(u32, Stream)> {
        self.streams.retain(|_, stream| {
            stream.silent += 1;
            stream.ticks += 1;
            stream.silent <= PATIENCE
        });
        self.streams.iter().map(|(id, of)| (*id, *of)).collect()
    }
}

/// `client_tick_post`.
pub fn client_tick(host: &mut dyn ClientHost) {
    if host.is_paused() {
        return;
    }
    // Taken out, so that no lock is held over a call of the host.
    let mut now = std::mem::take(&mut *scene());
    if host.local_player().is_none() {
        return;
    }
    if now.dimension != host.dimension() {
        now = Scene {
            dimension: host.dimension().into(),
            streams: now.streams,
            ..Scene::default()
        };
    }
    now.bolts.retain_mut(Bolt::tick);
    now.beams.retain(|_, beam| beam.tick());
    for (user, stream) in now.running() {
        stream_tick(host, &mut now, user, stream);
    }
    let solid = |at: Vec3| {
        let level = host.level(host.dimension());
        let pos = at.map(|part| part.floor() as i32);
        let state = level.and_then(|level| level.block_state(&*host, pos));
        state.and_then(|state| host.block_states().is_redstone_conductor(state)) == Some(true)
    };
    now.scorches
        .retain_mut(|scorch| scorch.tick(&solid, particles::draws()));
    *scene() = now;
}

/// One tick of a player's stream; `None` if the player is not to be seen.
fn stream_tick(
    host: &mut dyn ClientHost,
    scene: &mut Scene,
    user: u32,
    stream: Stream,
) -> Option<()> {
    let me = host.entity(user)?;
    if !particles::in_sight(&*host, me.position(&*host)?, SIGHT) {
        return None;
    }
    let (eyes, look) = (me.eye_position(&*host)?, me.view_vector(&*host)?);
    let hand = hand(&*host, me)?;
    match stream.kind {
        Kind::Fire => {
            for _ in 0..SCORCHES {
                let scorch = Scorch::new(hand, look, particles::draws());
                scene.scorches.push(scorch);
            }
        }
        Kind::Lightning if stream.ticks % 2 == 1 => {
            let mut end = along(eyes, look, LIGHTNING_RANGE);
            if let Some(hit) = block_hit(&*host, me.level(&*host)?, eyes, look) {
                end = hit.location;
                sparkles(host, end, 0.3);
            }
            let target = stream.target.and_then(|target| host.entity(target));
            if let Some([min, max]) = target.and_then(|target| target.bounding_box(&*host)) {
                end = [0, 1, 2].map(|i| (min[i] + max[i]) / 2.0);
                sparkles(host, end, 0.6);
            }
            let from = along(lowered(hand, 0.05), look, 0.25);
            let mut draw = || {
                let [draw] = particles::draws();
                draw
            };
            let bolt = Bolt::new(
                from,
                end,
                BOLT_SPEED,
                BOLT_MULTIPLIER,
                BOLT_DURATION,
                &mut draw,
            );
            scene.bolts.push(bolt);
        }
        Kind::Lightning => {}
        Kind::Excavation => {
            let hit = block_hit(&*host, me.level(&*host)?, eyes, look);
            let hits = hit.is_some();
            let to = hit.map_or(along(eyes, look, digging::RANGE), |hit| hit.location);
            let from = along(lowered(hand, 0.01), look, 0.24);
            let beam = scene.beams.entry(user);
            beam.or_insert_with(|| Beam::new(from, to))
                .aim(from, to, hits);
        }
    }
    Some(())
}

fn lowered([x, y, z]: Vec3, by: f64) -> Vec3 {
    [x, y - by, z]
}

/// The place beside the eyes, or for another player the chest, where the streams start.
fn hand(host: &dyn ClientHost, user: EntityRef) -> Option<Vec3> {
    let mine = host.local_player().is_some_and(|me| me.entity() == user);
    let middle = if mine {
        user.eye_position(host)?
    } else {
        let [x, y, z] = user.position(host)?;
        let [min, max] = user.bounding_box(host)?;
        [x, y + (max[1] - min[1]) / 2.0 + 0.25, z]
    };
    let [yaw, _] = user.rotation(host)?;
    Some(beside(middle, yaw))
}

fn beside([x, y, z]: Vec3, yaw: f32) -> Vec3 {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    [x - cos * 0.16, y, z - sin * 0.16]
}

/// Five where a bolt ends, up to `spread` off.
fn sparkles(host: &mut dyn ClientHost, at: Vec3, spread: f64) {
    for _ in 0..5 {
        let d: [f32; 8] = particles::draws();
        let at = std::array::from_fn(|i| at[i] + f64::from(d[2 * i] - d[2 * i + 1]) * spread);
        particle_light::sparkle(host, at, 2.0 + d[6], 2, 0.05 + d[7] * 0.05);
    }
}

// Fire (`FXScorch`).

/// The scorches a tick.
const SCORCHES: usize = 3;
const FIRE_RANGE: f64 = 17.0;
const SCORCH_TICKS: i32 = 50;
/// The most drawn in one view, which all the mods share 4,096 of.
const MOST_SCORCHES: usize = 512;

#[derive(Debug, Clone, Copy)]
struct Scorch {
    at: Vec3,
    before: Vec3,
    /// The far place it flies towards.
    to: Vec3,
    age: i32,
    base: f32,
    /// Lava's sprite instead of the flame's.
    lava: bool,
}

impl Scorch {
    fn new(hand: Vec3, look: Vec3, d: [f32; 8]) -> Self {
        let spread = |i: usize| f64::from(d[2 * i] - d[2 * i + 1]) * FIRE_RANGE;
        Self {
            at: along(hand, look, 0.6),
            before: along(hand, look, 0.3),
            to: std::array::from_fn(|i| hand[i] + look[i] * 100.0 + spread(i)),
            age: 0,
            base: d[6] * 0.5 + 2.0,
            lava: d[7] >= 0.5,
        }
    }

    /// False once it is out. It stops in a solid block and is soon over.
    fn tick(&mut self, solid: &dyn Fn(Vec3) -> bool, d: [f32; 3]) -> bool {
        self.before = self.at;
        if self.age > 1 && solid(self.at) {
            self.age += 10;
        } else {
            let way: Vec3 = std::array::from_fn(|i| self.to[i] - self.at[i]);
            let far = way.iter().map(|part| part * part).sum::<f64>().sqrt();
            let left = f64::from(SCORCH_TICKS - self.age) / f64::from(SCORCH_TICKS);
            for i in 0..3 {
                self.at[i] += way[i] / (far * 1.25) * left + f64::from(d[i]) * 0.07 - 0.035;
            }
        }
        self.age += 1;
        self.age < SCORCH_TICKS
    }

    /// Half its width in blocks: it grows as it flies.
    fn half(&self) -> f64 {
        let age = self.age as f32 / SCORCH_TICKS as f32;
        f64::from(0.1 * self.base * (age + 0.25) * 2.0)
    }

    /// Blue at first, and then in the colours of its sprite.
    fn rgb(&self) -> [f32; 3] {
        let warm = (self.age as f32 * 9.0 / SCORCH_TICKS as f32).min(1.0);
        [warm, warm, 1.0]
    }
}

// Lightning.

const BOLT_SPEED: i32 = 5;
const BOLT_MULTIPLIER: f64 = 0.5;
const BOLT_DURATION: i32 = 6;
/// How much wider it is than the bolts of `Bolt`: 0.125 to 0.03.
const BOLT_WIDER: f64 = 0.125 / 0.03;
/// The original's type 2: the wide glow and the narrow core.
const BOLT_COLORS: [[f32; 3]; 2] = [[0.1, 0.1, 0.6], [0.1, 0.1, 1.0]];
/// The most quads of all bolts in one pass.
const MOST_BOLTS: usize = 1024;

/// The point `part` of the way from `a` to `b`.
fn between(a: Vec3, b: Vec3, part: f64) -> Vec3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
}

/// The strip `wider` times as wide, and a cap at an end as much longer.
fn widened(strip: &Strip, wider: f64) -> [Vec3; 4] {
    let [a, b, c, d] = strip.corners;
    let (mut to, mut from) = (between(a, d, 0.5), between(b, c, 0.5));
    let half = |edge: Vec3, middle: Vec3| -> Vec3 {
        std::array::from_fn(|i| (edge[i] - middle[i]) * wider)
    };
    let (far, near) = (half(a, to), half(b, from));
    // The caps are the strips on which the sprite runs out: to 0 on the side that is free.
    if strip.uv[0][0] == 0.0 {
        to = between(from, to, wider);
    } else if strip.uv[1][0] == 0.0 {
        from = between(to, from, wider);
    }
    [
        along(to, far, 1.0),
        along(from, near, 1.0),
        along(from, near, -1.0),
        along(to, far, -1.0),
    ]
}

// Digging (`FXBeamWand`).

/// 65382.
const BEAM_RGB: [f32; 3] = [0.0, 1.0, 0.4];
const BEAM_HALF: f64 = 0.15;
/// How many times wider the beam is where it hits a block. It runs to a point where it hits none.
const BEAM_END: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Beam {
    /// The hand and the end, a tick ago and now.
    before: [Vec3; 2],
    now: [Vec3; 2],
    hits: bool,
    age: i32,
    max_age: i32,
    impact: i32,
}

impl Beam {
    fn new(from: Vec3, to: Vec3) -> Self {
        Self {
            before: [from, to],
            now: [from, to],
            hits: false,
            age: 0,
            max_age: 8,
            impact: 0,
        }
    }

    /// A held tick, after [`Self::tick`]. The original aims first, so its 5 and 4 ticks are one less here.
    fn aim(&mut self, from: Vec3, to: Vec3, hits: bool) {
        self.now = [from, to];
        self.hits = hits;
        self.impact = if hits { 4 } else { 0 };
        self.max_age = self.max_age.max(self.age + 3);
    }

    /// False once it is over.
    fn tick(&mut self) -> bool {
        self.before = self.now;
        self.impact = (self.impact - 1).max(0);
        self.age += 1;
        self.age <= self.max_age
    }

    /// The hand and the end, between two ticks.
    fn ends(&self, partial: f32) -> [Vec3; 2] {
        [0, 1].map(|end| between(self.before[end], self.now[end], partial.into()))
    }

    /// It shoots out in its first four ticks, 0 to 1.
    fn size(&self, partial: f32) -> f64 {
        (f64::from(self.age as f32 - 1.0 + partial) / 4.0).clamp(0.0, 1.0)
    }

    /// It fades in its last four.
    fn alpha(&self) -> f32 {
        0.4 - (4 - (self.max_age - self.age)).max(0) as f32 * 0.1
    }

    /// Half the size of the flash where it hits, and its frame.
    fn flash(&self) -> Option<(f64, i32)> {
        let half = BEAM_END / 2.0 / f64::from(6 - self.impact);
        (self.hits && self.impact > 0).then_some((half, self.age % FLASH_FRAMES))
    }
}

// Drawing.

static BOLT_GLOWS: [Glow; 2] = [
    Glow::new("thaumrust_3:wand_bolt_glow", "thaumrust_3:block/bolt_glow"),
    Glow::new("thaumrust_3:wand_bolt_core", "thaumrust_3:block/bolt_core"),
];
static BEAM: Glow = Glow::new("thaumrust_3:wand_beam", "thaumrust_3:block/beam2");
/// Where the beam hits.
static FLASH: Glow = Glow::new("thaumrust_3:wand_flash", "thaumrust_3:block/wisp_core");

/// The scorches' pipelines and the game's sprites they show. A pipeline reads only the block and item atlases, so our
/// `assets/minecraft/atlases/blocks.json` adds the two.
const SCORCH_LOOKS: [(&str, &str); 2] = [
    ("thaumrust_3:scorch_flame", "minecraft:particle/flame"),
    ("thaumrust_3:scorch_lava", "minecraft:particle/lava"),
];
static SCORCH_PIPELINES: Mutex<[Option<RenderPipelineRef>; 2]> = Mutex::new([None; 2]);

fn glows() -> impl Iterator<Item = &'static Glow> {
    BOLT_GLOWS.iter().chain([&BEAM, &FLASH])
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for glow in glows() {
        glow.pipelines(event);
    }
    for (id, sprite) in SCORCH_LOOKS {
        let parsed = [id, "thaumrust_3:runes", sprite].map(Identifier::parse);
        if let [Ok(id), Ok(shader), Ok(sprite)] = parsed {
            let blend = PipelineBlend::Translucent;
            let pipeline = RenderPipeline::new(id, shader, blend, WorldDepth::Tested);
            let pipeline = pipeline.textured(PipelineTexture::Sprite(sprite));
            event.pipelines.push(pipeline.optional());
        }
    }
}

/// `client_setup` and `client_resources_reloaded`.
pub fn resources_loaded(host: &dyn ClientHost) {
    for glow in glows() {
        glow.resources_loaded(host);
    }
    let found = SCORCH_LOOKS.map(|(id, _)| {
        let id = Identifier::parse(id).ok()?;
        host.render_assets().render_pipeline(&id).ok()
    });
    if found.iter().any(Option::is_none) {
        log::warn!(
            "the flame and lava sprites are not in the block atlas: the Wand of Fire's stream is not drawn in full"
        );
    }
    *SCORCH_PIPELINES
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = found;
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let scene = scene();
    if scene.scorches.is_empty() && scene.bolts.is_empty() && scene.beams.is_empty() {
        return;
    }
    let Some(camera) = host.camera() else {
        return;
    };
    let axes = glow::axes(&camera);
    draw_bolts(event, &scene.bolts, axes[2]);
    draw_beams(event, &scene.beams, axes);
    draw_scorches(event, &scene.scorches, axes);
}

/// A square that faces the player.
fn facing(at: Vec3, half: f64, [right, up, _]: [Vec3; 3]) -> [Vec3; 4] {
    [[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0]]
        .map(|[x, y]| [0, 1, 2].map(|i| at[i] + (right[i] * x + up[i] * y) * half))
}

fn draw_bolts(event: &mut SubmitCustomGeometryEvent<'_>, bolts: &[Bolt], look: Vec3) {
    let (eye, partial) = (event.view.camera, event.view.partial_tick);
    let mut passes = [Vec::new(), Vec::new()];
    for bolt in bolts {
        let alphas = bolt.alphas();
        for strip in bolt.strips(partial, eye, look) {
            let corners = widened(&strip, BOLT_WIDER);
            for (pass, quads) in passes.iter_mut().enumerate() {
                let color = glow::argb(alphas[pass] * strip.light, BOLT_COLORS[pass]);
                quads.push(PipelineQuad::new(corners, strip.uv, color));
            }
        }
    }
    for (glow, quads) in BOLT_GLOWS.iter().zip(&mut passes) {
        quads.truncate(MOST_BOLTS);
        glow.draw(event, quads);
    }
}

fn draw_beams(
    event: &mut SubmitCustomGeometryEvent<'_>,
    beams: &HashMap<u32, Beam>,
    axes: [Vec3; 3],
) {
    let partial = event.view.partial_tick;
    let time = event.view.game_time as f64 + f64::from(partial);
    let spin = time.rem_euclid(72.0) * 5.0;
    let slide = (time * -0.2).rem_euclid(1.0);
    let (mut quads, mut flashes) = (Vec::new(), Vec::new());
    for beam in beams.values() {
        let [from, to] = beam.ends(partial);
        let size = beam.size(partial);
        let half = BEAM_HALF * size;
        let end = if beam.hits { half * BEAM_END } else { 0.0 };
        let color = glow::argb(beam.alpha(), BEAM_RGB);
        for blade in blades(from, between(from, to, size), [half, end], spin, slide) {
            quads.push(PipelineQuad::new(blade.corners, blade.uv, color));
        }
        if let Some((half, frame)) = beam.flash() {
            let color = glow::argb(FLASH_ALPHA, BEAM_RGB);
            let uv = wisp_look::cell(frame, 8);
            flashes.push(PipelineQuad::new(facing(to, half, axes), uv, color));
        }
    }
    BEAM.draw(event, &quads);
    FLASH.draw(event, &flashes);
}

fn draw_scorches(event: &mut SubmitCustomGeometryEvent<'_>, scorches: &[Scorch], axes: [Vec3; 3]) {
    let partial = f64::from(event.view.partial_tick);
    let looks = *SCORCH_PIPELINES
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let mut sprites = [Vec::new(), Vec::new()];
    // The newest, if there are too many.
    for scorch in scorches.iter().rev().take(MOST_SCORCHES) {
        let at = between(scorch.before, scorch.at, partial);
        let corners = facing(at, scorch.half(), axes);
        let color = glow::argb(1.0, scorch.rgb());
        sprites[usize::from(scorch.lava)].push(PipelineQuad::spanning(corners, color));
    }
    for (pipeline, quads) in looks.into_iter().zip(&sprites) {
        if let Some(pipeline) = pipeline.filter(|_| !quads.is_empty())
            && let Err(error) = event.draw.pipeline_quads(pipeline, quads)
        {
            log::debug!("the scorches are not drawn: {error:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AHEAD: Vec3 = [0.0, 0.0, 1.0];

    fn far(a: Vec3, b: Vec3) -> f64 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }

    fn word(user: u32, kind: Option<Kind>) -> Word {
        Word {
            user,
            kind,
            target: None,
        }
    }

    fn aim(z: i32, needed: Option<f32>, speed: f32) -> Option<Aim> {
        Some(Aim {
            pos: [0, 0, z],
            needed,
            speed,
        })
    }

    #[test]
    fn a_word_survives_the_way_to_the_client() {
        for kind in [Kind::Fire, Kind::Lightning, Kind::Excavation] {
            let word = Word {
                user: 70_000,
                kind: Some(kind),
                target: Some(3),
            };
            assert_eq!(Word::unpack(&word.pack()), word);
        }
        assert_eq!(Word::unpack(&word(5, None).pack()), word(5, None));
        assert_eq!(Word::unpack(&[1, 2]).user, NOTHING);
    }

    #[test]
    fn two_players_stream_apart_until_each_lets_go() {
        let mut scene = Scene::default();
        scene.hear(word(1, Some(Kind::Fire)));
        scene.running();
        scene.hear(word(1, Some(Kind::Fire)));
        scene.hear(word(2, Some(Kind::Lightning)));
        let mut running = scene.running();
        running.sort_by_key(|(user, _)| *user);
        let seen = running.iter().map(|(id, of)| (*id, of.kind, of.ticks));
        let seen: Vec<_> = seen.collect();
        assert_eq!(seen, [(1, Kind::Fire, 2), (2, Kind::Lightning, 1)]);
        scene.hear(word(1, None));
        let left: Vec<_> = scene.running().iter().map(|(user, _)| *user).collect();
        assert_eq!(left, [2]);
    }

    #[test]
    fn a_stream_the_server_forgot_ends() {
        let mut scene = Scene::default();
        scene.hear(word(1, Some(Kind::Fire)));
        let ticks = (0..100).take_while(|_| !scene.running().is_empty());
        assert_eq!(ticks.count(), PATIENCE as usize);
    }

    #[test]
    fn cracks_grow_and_go_with_the_block() {
        let mut crack = Crack::default();
        // The first tick only marks the block, the second starts at 0.
        assert_eq!(crack.dig(aim(1, Some(3.0), 1.0)), None);
        assert_eq!(crack.dig(aim(1, Some(3.0), 1.0)), None);
        assert_eq!(crack.dig(aim(1, Some(3.0), 1.0)), Some(([0, 0, 1], 3)));
        assert_eq!(crack.dig(aim(1, Some(3.0), 1.0)), Some(([0, 0, 1], 6)));
        assert_eq!(crack.dig(aim(1, Some(3.0), 1.0)), Some(([0, 0, 1], OFF)));
    }

    #[test]
    fn cracks_go_when_the_player_looks_elsewhere() {
        let started = || {
            let mut crack = Crack::default();
            for _ in 0..3 {
                crack.dig(aim(1, Some(10.0), 1.0));
            }
            assert_eq!(crack.shown, Some(0));
            crack
        };
        let off = Some(([0, 0, 1], OFF));
        assert_eq!(started().dig(None), off);
        assert_eq!(started().dig(aim(2, Some(10.0), 1.0)), off);
        assert_eq!(started().clear(), off);
        // Bedrock does not take the last block's place, and never cracks.
        assert_eq!(started().dig(aim(2, None, 0.1)), None);
        assert_eq!(Crack::default().dig(aim(2, None, 0.1)), None);
    }

    #[test]
    fn scorches_fly_the_wands_range_and_grow() {
        let mut scorch = Scorch::new([0.0; 3], AHEAD, [0.5; 8]);
        assert_eq!((scorch.rgb(), scorch.lava), ([0.0, 0.0, 1.0], true));
        let small = scorch.half();
        let mut ticks = 1;
        while scorch.tick(&|_| false, [0.5; 3]) {
            ticks += 1;
        }
        assert_eq!(ticks, SCORCH_TICKS);
        let reach = scorch.at[2];
        assert!((FIRE_RANGE..FIRE_RANGE + 5.0).contains(&reach), "{reach}");
        assert!(scorch.half() > small * 4.0);
        assert_eq!(scorch.rgb(), [1.0; 3]);
    }

    #[test]
    fn scorches_stop_at_a_wall_and_are_soon_out() {
        let mut scorch = Scorch::new([0.0; 3], AHEAD, [0.5; 8]);
        let mut ticks = 1;
        while scorch.tick(&|at| at[2] >= 5.0, [0.5; 3]) {
            ticks += 1;
        }
        assert!((5.0..6.0).contains(&scorch.at[2]), "{:?}", scorch.at);
        assert!(ticks < 14, "{ticks}");
    }

    #[test]
    fn the_hand_is_right_of_the_eyes() {
        // Yaw 0 looks along +z, with -x to the right.
        assert!(far(beside([0.0; 3], 0.0), [-0.16, 0.0, 0.0]) < 1e-9);
        assert!(far(beside([0.0; 3], 90.0), [0.0, 0.0, -0.16]) < 1e-6);
    }

    #[test]
    fn a_wands_bolt_is_wider_and_only_its_caps_longer() {
        let mut strip = Strip {
            corners: [
                [-1.0, 0.0, 4.0],
                [-1.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.0, 4.0],
            ],
            uv: [[0.5, 0.0], [0.5, 0.0], [0.5, 1.0], [0.5, 1.0]],
            light: 1.0,
        };
        let wide = widened(&strip, 3.0);
        assert_eq!(wide.map(|[x, ..]| x), [-3.0, -3.0, 3.0, 3.0]);
        assert_eq!(wide.map(|[_, _, z]| z), [4.0, 0.0, 0.0, 4.0]);
        strip.uv[0][0] = 0.0;
        let cap = widened(&strip, 3.0);
        assert_eq!(cap.map(|[_, _, z]| z), [12.0, 0.0, 0.0, 12.0]);
    }

    #[test]
    fn a_beam_shoots_out_flashes_and_fades() {
        let mut beam = Beam::new([0.0; 3], AHEAD);
        let mut sizes = Vec::new();
        for _ in 0..6 {
            assert!(beam.tick());
            beam.aim([0.0; 3], AHEAD, true);
            sizes.push(beam.size(1.0));
        }
        assert_eq!(sizes, [0.25, 0.5, 0.75, 1.0, 1.0, 1.0]);
        assert_eq!(beam.flash(), Some((0.5, 6)));
        let held = beam.alpha();
        beam.aim([0.0; 3], AHEAD, false);
        assert_eq!(beam.flash(), None);
        let mut left = 0;
        while beam.tick() {
            assert!(beam.alpha() < held);
            left += 1;
        }
        assert_eq!(left, 3);
    }
}
