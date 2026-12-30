//! The aura nodes in the world, and the sparkle that flies from one to another when vis moves: only for a player
//! who wears the Goggles of Revealing (`RenderEventHandler#renderAuraNodes`,
//! `PacketHandler#handleAuraTransferFXPacket`).

use std::f64::consts::TAU;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use tc::aura::node::NodeType;
use tc::client::nodes::{KnownNode, KnownNodes};

use super::aura_sync::with_known;
use super::client::glow;
use super::client::goggles_hud::worn;
use super::client::particles;

/// The original measures from the eyes, this much above the feet.
const EYES: f64 = 1.62;
const MOST_NODES: usize = 10;
const SIGHT: f64 = 64.0;
const WHITE: u32 = 0xFFFF_FFFF;
/// The sprite in the colour of the quad, without its faint texels.
const SHADER: &str = "thaumrust_3:runes";

// The textures. A pipeline samples only the block atlas.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sheet {
    One,
    Two,
    Three,
    Pure,
    Vortex,
    Chaos,
    Lock,
    /// Four sprites side by side.
    Sparkle,
}

/// In the order of `Sheet`.
const SHEETS: [(&str, &str, PipelineBlend); 8] = [
    (
        "thaumrust_3:node_1",
        "thaumrust_3:block/aura_1",
        PipelineBlend::Additive,
    ),
    (
        "thaumrust_3:node_2",
        "thaumrust_3:block/aura_2",
        PipelineBlend::Additive,
    ),
    (
        "thaumrust_3:node_3",
        "thaumrust_3:block/aura_3",
        PipelineBlend::Additive,
    ),
    (
        "thaumrust_3:node_pure",
        "thaumrust_3:block/pure",
        PipelineBlend::Additive,
    ),
    // The dark node darkens what is behind it.
    (
        "thaumrust_3:node_vortex",
        "thaumrust_3:block/vortex",
        PipelineBlend::Translucent,
    ),
    (
        "thaumrust_3:node_chaos",
        "thaumrust_3:block/chaos",
        PipelineBlend::Additive,
    ),
    (
        "thaumrust_3:node_lock",
        "thaumrust_3:block/aura_lock",
        PipelineBlend::Additive,
    ),
    (
        "thaumrust_3:node_sparkle",
        "thaumrust_3:block/sparkle",
        PipelineBlend::Additive,
    ),
];

type Pipelines = [Option<RenderPipelineRef>; SHEETS.len()];

static PIPELINES: Mutex<Pipelines> = Mutex::new([None; SHEETS.len()]);
/// The local player's eyes at the last two ticks, the older first.
static EYES_AT: Mutex<Option<[[f64; 3]; 2]>> = Mutex::new(None);
static TRANSFERS: Mutex<Transfers> = Mutex::new(Transfers::new());

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    for (id, sheet, blend) in SHEETS {
        let [Ok(id), Ok(shader), Ok(sheet)] = [id, SHADER, sheet].map(Identifier::parse) else {
            continue;
        };
        let pipeline = RenderPipeline::new(id, shader, blend, WorldDepth::Tested);
        let pipeline = pipeline.textured(PipelineTexture::Sprite(sheet));
        event.pipelines.push(pipeline.optional());
    }
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipelines anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    let found = SHEETS.map(|(id, ..)| {
        let parsed = Identifier::parse(id).ok()?;
        let pipeline = host.render_assets().render_pipeline(&parsed).ok();
        if pipeline.is_none() {
            log::error!("no pipeline {id}: it is not drawn");
        }
        pipeline
    });
    *lock(&PIPELINES) = found;
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    if !worn(host) {
        return;
    }
    let (Some(eye), Some(camera)) = (eye(host), host.camera()) else {
        return;
    };
    let [right, up, _] = glow::axes(&camera);
    let time = event.view.game_time;
    let partial = event.view.partial_tick;
    // The nodes turn about the line from the player's eyes, not from a camera behind them.
    let ticks = lock(&EYES_AT).filter(|_| !host.camera_type().is_first_person());
    let view = View {
        eye: ticks.map_or(event.view.camera, |ticks| between(ticks, partial)),
        right,
        up,
    };
    let nodes = with_known(host, |known, dimension| {
        visible(known, dimension, eye, partial)
    });
    let pipelines = *lock(&PIPELINES);

    // One after another: the vortex covers what is drawn before it, the lock is on top of it.
    for (node, at) in nodes.unwrap_or_default() {
        for layer in layers(&node, at, time) {
            let quad = PipelineQuad::new(view.turned(at, &layer), TURNED_UV, WHITE);
            submit(event, &pipelines, layer.sheet, &[quad]);
        }
    }
    let sparkles: Vec<_> = lock(&TRANSFERS)
        .sparkles()
        .map(|sparkle| {
            let corners = view.facing(sparkle.at(partial.into()), sparkle.half().into());
            let color = glow::argb(1.0, sparkle.rgb);
            PipelineQuad::new(corners, sparkle_cell(sparkle.frame()), color)
        })
        .collect();
    submit(event, &pipelines, Sheet::Sparkle, &sparkles);
}

fn submit(
    event: &mut SubmitCustomGeometryEvent<'_>,
    pipelines: &Pipelines,
    sheet: Sheet,
    quads: &[PipelineQuad],
) {
    let Some(pipeline) = pipelines[sheet as usize].filter(|_| !quads.is_empty()) else {
        return;
    };
    // Refused only when other mods have used up the view's quads: it misses a frame.
    if let Err(error) = event.draw.pipeline_quads(pipeline, quads) {
        log::debug!("{sheet:?} of a node is not drawn: {error:?}");
    }
}

fn eye(host: &dyn ClientHost) -> Option<[f64; 3]> {
    let [x, y, z] = host.local_player()?.entity().position(host)?;
    Some([x, y + EYES, z])
}

fn between([from, to]: [[f64; 3]; 2], partial: f32) -> [f64; 3] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * f64::from(partial))
}

/// Vis moved between two nodes: a message told so.
pub fn transfer(host: &dyn ClientHost, from: [f32; 3], to: [f32; 3]) {
    if worn(host) {
        lock(&TRANSFERS).start(from.map(f64::from), to.map(f64::from), particles::draws());
    }
}

/// `client_tick_post`.
pub fn client_tick(host: &dyn ClientHost) {
    if !host.is_paused() {
        let now = eye(host);
        let mut ticks = lock(&EYES_AT);
        *ticks = now.map(|now| [ticks.map_or(now, |[_, last]| last), now]);
    }
    let mut transfers = lock(&TRANSFERS);
    let dimension = host.local_player().map(|_| host.dimension());
    transfers.track_world(dimension);
    if !host.is_paused() {
        transfers.tick(&mut Chance);
    }
}

// The nodes.

/// The nodes to draw, and where: each trails its real place. The limits count from the real one.
fn visible(
    known: &mut KnownNodes,
    dimension: i32,
    eye: [f64; 3],
    partial: f32,
) -> Vec<(KnownNode, [f32; 3])> {
    let near = |node: &&KnownNode| {
        let squares = (0..3).map(|i| (f64::from(node.pos[i]) - eye[i]).powi(2));
        squares.sum::<f64>() < SIGHT * SIGHT
    };
    let nodes = known.in_dimension(dimension).filter(near);
    let nodes: Vec<KnownNode> = nodes.take(MOST_NODES).copied().collect();
    let eased = nodes.into_iter();
    eased
        .filter_map(|node| Some((node, known.ease(node.key, partial)?)))
        .collect()
}

/// One picture of a node.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layer {
    sheet: Sheet,
    /// Radians, clockwise as the player sees it.
    angle: f64,
    /// Half its edge, in blocks.
    half: f64,
}

/// A node's pictures at a game time, the first drawn first.
fn layers(node: &KnownNode, at: [f32; 3], time: i64) -> Vec<Layer> {
    let size = f64::from(node.level) / 1000.0;
    // A turn takes `period` ticks, the other way round if that is negative.
    let turn = |period: i64| time.rem_euclid(period.abs()) as f64 / period as f64 * TAU;
    let pulse = |along: f32, slowness: f64| ((time as f64 + f64::from(along)) / slowness).sin();
    let [x, y, z] = at;
    let layer = |sheet, period, half| Layer {
        sheet,
        angle: turn(period),
        half: half * size,
    };

    let mut all = vec![
        layer(Sheet::One, 500, pulse(x, 14.0) + 2.0),
        layer(Sheet::Two, -400, pulse(y, 11.0) + 2.0),
        layer(Sheet::Three, 300, pulse(z, 9.0) + 2.0),
    ];
    let own = |sheet| layer(sheet, -90, pulse(x, 10.0) / 4.0 + 1.75);
    all.push(match node.kind {
        kind if kind == NodeType::Pure.id() => own(Sheet::Pure),
        kind if kind == NodeType::Dark.id() => own(Sheet::Vortex),
        kind if kind == NodeType::Unstable.id() => own(Sheet::Chaos),
        _ => layer(Sheet::One, -200, pulse(x, 7.0) / 2.0 + 2.0),
    });
    if node.locked {
        all.push(Layer {
            sheet: Sheet::Lock,
            angle: 0.0,
            half: 3.5 * size,
        });
    }
    all
}

// Quads that face the player. Corners go top left, bottom left, bottom right, top right.

/// The original lays its node textures a quarter turn round.
const TURNED_UV: [[f32; 2]; 4] = [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];

fn sparkle_cell(frame: i32) -> [[f32; 2]; 4] {
    let left = frame.clamp(0, 3) as f32 / 4.0;
    let right = left + 0.25;
    [[left, 0.0], [left, 1.0], [right, 1.0], [right, 0.0]]
}

struct View {
    eye: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
}

impl View {
    /// The four corners seen from the middle.
    fn offsets(&self, half: f64) -> [[f64; 3]; 4] {
        [[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0]].map(|[across, along]| {
            std::array::from_fn(|i| (self.right[i] * across + self.up[i] * along) * half)
        })
    }

    fn facing(&self, at: [f64; 3], half: f64) -> [[f64; 3]; 4] {
        self.offsets(half)
            .map(|offset| std::array::from_fn(|i| at[i] + offset[i]))
    }

    /// Turned about the line from the eye to its middle, as the original does.
    fn turned(&self, at: [f32; 3], layer: &Layer) -> [[f64; 3]; 4] {
        let at = at.map(f64::from);
        let line: [f64; 3] = std::array::from_fn(|i| at[i] - self.eye[i]);
        let length = dot(line, line).sqrt();
        if layer.angle == 0.0 || length == 0.0 {
            return self.facing(at, layer.half);
        }
        let axis = line.map(|part| part / length);
        self.offsets(layer.half).map(|offset| {
            let offset = rotate(offset, axis, layer.angle);
            std::array::from_fn(|i| at[i] + offset[i])
        })
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// By the right hand about `axis`, which has length 1.
fn rotate(v: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    let along = dot(v, axis) * (1.0 - cos);
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let cross = axis[j] * v[k] - axis[k] * v[j];
        v[i] * cos + cross * sin + axis[i] * along
    })
}

// The transfers: `FXSparkle` with its `leyLineEffect`.

/// Ticks for each of its first three sprites; it lives three times that, and shows the fourth at the very end.
const FRAMES: i32 = 3;

/// The random numbers a trail needs.
trait Draws {
    /// Of 0 to 1.
    fn draws<const N: usize>(&mut self) -> [f32; N];
    fn below(&mut self, bound: i32) -> i32;
}

struct Chance;

impl Draws for Chance {
    fn draws<const N: usize>(&mut self) -> [f32; N] {
        particles::draws()
    }

    fn below(&mut self, bound: i32) -> i32 {
        particles::below(bound)
    }
}

#[derive(Clone, Copy, Debug)]
struct Sparkle {
    position: [f64; 3],
    previous: [f64; 3],
    velocity: [f64; 3],
    rgb: [f32; 3],
    full_half: f32,
    age: i32,
    frame_ticks: i32,
    /// The one that flies does not shrink, and leaves the others behind.
    flies: bool,
}

impl Sparkle {
    fn new(at: [f64; 3], size: f32, frame_ticks: i32, [scale, r, g, b]: [f32; 4]) -> Self {
        Self {
            position: at,
            previous: at,
            velocity: [0.0; 3],
            rgb: [0.75 + r * 0.25, 0.25 + g * 0.25, 0.75 + b * 0.25],
            full_half: 0.1 * particles::base_scale(scale) * size,
            age: 0,
            frame_ticks,
            flies: false,
        }
    }

    fn lifetime(&self) -> i32 {
        FRAMES * self.frame_ticks
    }

    fn frame(&self) -> i32 {
        self.age / self.frame_ticks
    }

    fn half(&self) -> f32 {
        if self.flies {
            return self.full_half;
        }
        let life = self.lifetime();
        self.full_half * (life - self.age + 1) as f32 / life as f32
    }

    fn at(&self, partial: f64) -> [f64; 3] {
        std::array::from_fn(|i| self.previous[i] + (self.position[i] - self.previous[i]) * partial)
    }

    /// False once it is gone.
    fn tick(&mut self) -> bool {
        self.previous = self.position;
        let lives = self.age < self.lifetime();
        self.age += 1;
        for (at, v) in self.position.iter_mut().zip(self.velocity) {
            *at += v;
        }
        lives
    }
}

struct Transfers {
    dimension: Option<String>,
    sparkles: Vec<Sparkle>,
}

impl Transfers {
    const fn new() -> Self {
        Self {
            dimension: None,
            sparkles: Vec::new(),
        }
    }

    fn sparkles(&self) -> impl Iterator<Item = &Sparkle> {
        self.sparkles.iter()
    }

    /// Those of a world the player has left are gone.
    fn track_world(&mut self, dimension: Option<&str>) {
        if self.dimension.as_deref() != dimension {
            self.sparkles.clear();
            self.dimension = dimension.map(Into::into);
        }
    }

    /// Nothing flies less than 2 blocks: the original divides by zero there.
    fn start(&mut self, from: [f64; 3], to: [f64; 3], draws: [f32; 4]) {
        let way: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
        let frame_ticks = dot(way, way).sqrt() as i32 / 2;
        if frame_ticks < 1 {
            return;
        }
        let mut sparkle = Sparkle::new(from, 2.5, frame_ticks, draws);
        sparkle.velocity = way.map(|part| part / f64::from(sparkle.lifetime()));
        sparkle.flies = true;
        self.sparkles.push(sparkle);
    }

    fn tick(&mut self, random: &mut impl Draws) {
        let mut left_behind = Vec::new();
        self.sparkles.retain_mut(|sparkle| {
            let lives = sparkle.tick();
            if sparkle.flies {
                let off: [f32; 6] = random.draws();
                let at = std::array::from_fn(|i| {
                    sparkle.previous[i] + f64::from((off[i] - off[i + 3]) * 0.1)
                });
                let frame_ticks = 3 + random.below(3);
                left_behind.push(Sparkle::new(at, 1.0, frame_ticks, random.draws()));
            }
            lives
        });
        self.sparkles.append(&mut left_behind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: [f64; 3] = [0.0, 64.0, 0.0];
    /// The view to the north: right is east.
    const NORTH: View = View {
        eye: EYE,
        right: [1.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
    };

    fn node(key: i32, x: f32, kind: NodeType, locked: bool) -> KnownNode {
        KnownNode {
            key,
            pos: [x, 64.0, 0.0],
            dimension: 0,
            level: 100,
            base_level: 100,
            flux: 0,
            locked,
            kind: kind.id(),
        }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-5
    }

    fn sheets(kind: NodeType, locked: bool) -> Vec<Sheet> {
        let all = layers(&node(1, 0.0, kind, locked), [0.0; 3], 0);
        all.iter().map(|layer| layer.sheet).collect()
    }

    #[test]
    fn each_kind_has_its_own_fourth_layer_and_a_locked_node_the_lock_on_top() {
        let fourth = |kind| sheets(kind, false)[3];
        assert_eq!(
            sheets(NodeType::Normal, false),
            [Sheet::One, Sheet::Two, Sheet::Three, Sheet::One]
        );
        assert_eq!(fourth(NodeType::Pure), Sheet::Pure);
        assert_eq!(fourth(NodeType::Dark), Sheet::Vortex);
        assert_eq!(fourth(NodeType::Unstable), Sheet::Chaos);
        let locked = sheets(NodeType::Dark, true);
        assert_eq!((locked.len(), locked[4]), (5, Sheet::Lock));
    }

    #[test]
    fn only_the_vortex_is_blended_normally() {
        for (index, (_, sheet, blend)) in SHEETS.iter().enumerate() {
            let normal = matches!(blend, PipelineBlend::Translucent);
            assert_eq!(normal, index == Sheet::Vortex as usize, "{sheet}");
        }
        assert_eq!(
            SHEETS[Sheet::Lock as usize].1,
            "thaumrust_3:block/aura_lock"
        );
        assert_eq!(Sheet::Sparkle as usize, SHEETS.len() - 1);
    }

    #[test]
    fn the_eye_is_between_its_last_two_ticks() {
        let ticks = [[0.0, 64.0, 0.0], [1.0, 66.0, -2.0]];
        assert_eq!(between(ticks, 0.0), ticks[0]);
        assert_eq!(between(ticks, 0.5), [0.5, 65.0, -1.0]);
        assert_eq!(between(ticks, 1.0), ticks[1]);
    }

    #[test]
    fn the_layers_turn_at_their_own_speeds() {
        let angles = |kind, time| {
            let all = layers(&node(1, 0.0, kind, false), [0.0; 3], time);
            all.iter().map(|l| l.angle / TAU).collect::<Vec<_>>()
        };
        let at_100 = angles(NodeType::Normal, 100);
        for (angle, turns) in at_100.iter().zip([0.2, -0.25, 1.0 / 3.0, -0.5]) {
            assert!(near(*angle, turns), "{at_100:?}");
        }
        assert!(near(angles(NodeType::Dark, 45)[3], -0.5));
        assert_eq!(angles(NodeType::Normal, 6000), [0.0; 4]);
    }

    #[test]
    fn sizes_go_with_the_level_and_pulse() {
        let mut big = node(1, 0.0, NodeType::Normal, true);
        let halves = |node: &KnownNode, time| {
            let all = layers(node, [0.0; 3], time);
            all.iter().map(|layer| layer.half).collect::<Vec<_>>()
        };
        for (half, expected) in halves(&big, 0).iter().zip([0.2, 0.2, 0.2, 0.2, 0.35]) {
            assert!(near(*half, expected));
        }
        big.level = 1000;
        for time in 0..200 {
            let all = halves(&big, time);
            assert!(all[..3].iter().all(|half| (1.0..=3.0).contains(half)));
            assert!((1.5..=2.5).contains(&all[3]) && near(all[4], 3.5));
        }
        big.kind = NodeType::Pure.id();
        assert!((0..200).all(|time| (1.5..=2.0).contains(&halves(&big, time)[3])));
        // A quarter of the first layer's wave.
        assert!(near(halves(&big, 22)[0], 2.0 + (22.0_f64 / 14.0).sin()));
        big.level = 0;
        assert_eq!(halves(&big, 7), [0.0; 5]);
    }

    #[test]
    fn at_most_10_nodes_nearer_than_64_blocks_are_drawn() {
        let mut known = KnownNodes::new();
        known.update(node(1, 64.0, NodeType::Normal, false));
        known.update(node(2, 63.9, NodeType::Normal, false));
        let mut elsewhere = node(3, 1.0, NodeType::Normal, false);
        elsewhere.dimension = -1;
        known.update(elsewhere);
        let keys = |known: &mut KnownNodes| {
            let shown = visible(known, 0, EYE, 1.0);
            shown.iter().map(|(node, _)| node.key).collect::<Vec<_>>()
        };
        assert_eq!(keys(&mut known), [2]);
        for key in 10..30 {
            known.update(node(key, 5.0, NodeType::Normal, false));
        }
        assert_eq!(keys(&mut known).len(), 10);
    }

    #[test]
    fn a_node_that_moved_is_drawn_a_fiftieth_nearer_each_frame() {
        let mut known = KnownNodes::new();
        known.update(node(1, 0.0, NodeType::Normal, false));
        let shown = |known: &mut KnownNodes, partial| visible(known, 0, EYE, partial)[0].1[0];
        assert_eq!(shown(&mut known, 1.0), 0.0);
        known.update(node(1, 10.0, NodeType::Normal, false));
        assert!(near(shown(&mut known, 1.0).into(), 0.2));
        assert!(near(shown(&mut known, 0.5).into(), 0.298));
    }

    #[test]
    fn a_quad_faces_the_player_and_turns_clockwise() {
        let at = [0.0, 64.0, -5.0];
        let layer = |angle| Layer {
            sheet: Sheet::One,
            angle,
            half: 2.0,
        };
        let [top_left, _, bottom_right, _] = NORTH.turned(at, &layer(0.0));
        assert_eq!(top_left, [-2.0, 66.0, -5.0]);
        assert_eq!(bottom_right, [2.0, 62.0, -5.0]);
        let [turned, ..] = NORTH.turned(at, &layer(TAU / 4.0));
        for (part, expected) in turned.iter().zip([2.0, 66.0, -5.0]) {
            assert!(near(*part, expected), "{turned:?}");
        }
    }

    #[test]
    fn a_node_at_the_eye_has_corners_too() {
        let layer = Layer {
            sheet: Sheet::One,
            angle: 1.0,
            half: 1.0,
        };
        let corners = NORTH.turned([0.0, 64.0, 0.0], &layer);
        assert!(corners.iter().flatten().all(|part| part.is_finite()));
    }

    /// Always the middle: no spread.
    struct Middle;

    impl Draws for Middle {
        fn draws<const N: usize>(&mut self) -> [f32; N] {
            [0.5; N]
        }

        fn below(&mut self, _: i32) -> i32 {
            0
        }
    }

    #[test]
    fn a_transfer_flies_from_node_to_node_and_leaves_a_trail() {
        let mut transfers = Transfers::new();
        transfers.start([0.0; 3], [9.0, 0.0, 0.0], [0.5; 4]);
        // 9 blocks: 4 ticks a sprite, 12 in all.
        for tick in 1..=12 {
            transfers.tick(&mut Middle);
            let flying = transfers.sparkles().find(|s| s.flies).unwrap();
            assert!(near(flying.position[0], 0.75 * f64::from(tick)));
            assert!(near(flying.half().into(), 0.375));
        }
        let trail: Vec<_> = transfers.sparkles().filter(|s| !s.flies).collect();
        assert!(trail.len() > 5);
        let small_and_still = |s: &&Sparkle| s.half() <= 0.17 && s.velocity == [0.0; 3];
        assert!(trail.iter().all(small_and_still));
        for _ in 0..12 {
            transfers.tick(&mut Middle);
        }
        assert_eq!(transfers.sparkles().count(), 0);
    }

    #[test]
    fn nothing_flies_between_nodes_less_than_2_blocks_apart() {
        let mut transfers = Transfers::new();
        transfers.start([0.0; 3], [1.9, 0.0, 0.0], [0.5; 4]);
        assert_eq!(transfers.sparkles().count(), 0);
    }

    #[test]
    fn a_transfer_ends_with_its_world() {
        let mut transfers = Transfers::new();
        transfers.track_world(Some("minecraft:overworld"));
        transfers.start([0.0; 3], [9.0, 0.0, 0.0], [0.5; 4]);
        transfers.track_world(Some("minecraft:overworld"));
        assert_eq!(transfers.sparkles().count(), 1);
        transfers.track_world(None);
        assert_eq!(transfers.sparkles().count(), 0);
    }
}
