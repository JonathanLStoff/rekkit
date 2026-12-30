//! How the eight golems look: `RenderGolemBase` with `ModelGolem`, `ModelGolemAdvanced` and
//! `ModelGolemAccessories`.
//!
//! The server keeps what a client must know in [`LOOK`]: core, accessories, colour, load, and when its last
//! motions began. For the other golem files: [`start`] when a golem strikes, harvests ([`Motion::Act`]), shoots
//! ([`Motion::LeftArm`]) or heals itself from the aura ([`Motion::Heal`]).

use super::super::shard_fade;
use super::body;
use super::render_extras::{self, Hold};
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use tc::golem_screens::color_rgb;
use tc::golems::state::{Accessories, Accessory, Core, GolemKind};

const DECORATION: &str = "thaumrust_3:entity/golem_decoration";
/// The cracks once more among the block sprites: only those can be read back as pixels.
const DAMAGE: &str = "thaumrust_3:block/golem_damage";
const DAMAGE_PNG: &[u8] = include_bytes!("golem_damage.png");
const WHITE: u32 = 0xFF_FFFF;

/// The original's own shade of a golem just hit.
const HIT: [f32; 3] = [0.9, 0.5, 0.5];
/// The game's red over whatever is hurt or dying, as a tint.
const RED: [f32; 3] = [1.0, 0.7, 0.7];

pub fn register(r: &mut dyn Registrar) {
    for kind in GolemKind::ALL {
        r.entity_part(&body::entity_id(kind), Shown);
    }
}

/// `register_entity_renderers`.
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    for kind in GolemKind::ALL {
        let renderer = Arc::new(Golem(kind));
        event.renderers.register(body::entity_id(kind), renderer);
    }
}

/// `register_entity_render_state_modifiers`.
pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    for kind in GolemKind::ALL {
        let modifier = Arc::new(Told);
        event.modifiers.register(body::entity_id(kind), modifier);
    }
}

/// `register_runtime_sprites`: the golems' and the frost shard's.
pub fn sprites(event: &mut RegisterRuntimeSpritesEvent<'_>) {
    shard_fade::sprites(event);
    match Identifier::parse(DAMAGE) {
        Ok(id) => event.sprites.push(RuntimeSprite {
            atlas: TextureAtlas::Blocks,
            id,
            png: DAMAGE_PNG.to_vec(),
        }),
        Err(error) => log::error!("{DAMAGE} is no name for a sprite: {error:?}"),
    }
}

/// `entity_leave_level`.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if body::kind_of(event.kind).is_some() {
        lock(&SEEN).remove(&event.entity);
    }
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

// What the server tells.

/// What moves or flashes for some ticks after it began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Both arms go up and down.
    Act,
    /// The left arm alone.
    LeftArm,
    /// The flash of a golem that healed itself from the aura; no other healing shows it.
    Heal,
}

impl Motion {
    const ALL: [Self; 3] = [Self::Act, Self::LeftArm, Self::Heal];

    const fn ticks(self) -> i64 {
        match self {
            Self::Act => 8,
            Self::LeftArm => 3,
            Self::Heal => 5,
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Act => "act",
            Self::LeftArm => "left_arm",
            Self::Heal => "heal",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Look {
    core: Core,
    accessories: Accessories,
    color: i8,
    carried: Option<Compound>,
    /// The game time each of [`Motion::ALL`] last began.
    began: [Option<i64>; 3],
}

impl Default for Look {
    fn default() -> Self {
        Self {
            core: Core::Basic,
            accessories: Accessories::from_letters(""),
            color: -1,
            carried: None,
            began: [None; 3],
        }
    }
}

impl Look {
    fn save(&self) -> Compound {
        let worn = self.accessories.letters();
        let mut nbt: Compound = [
            ("core".into(), Tag::Short(self.core as i16)),
            ("worn".into(), Tag::String(worn.as_str().into())),
            ("color".into(), Tag::Short(self.color.into())),
        ]
        .into();
        if let Some(carried) = &self.carried {
            nbt.insert("carried".into(), Tag::Compound(carried.clone()));
        }
        for (motion, began) in Motion::ALL.into_iter().zip(self.began) {
            if let Some(began) = began {
                nbt.insert(motion.key().into(), Tag::Long(began));
            }
        }
        nbt
    }

    fn load(nbt: &Compound) -> Self {
        let mut look = Self::default();
        if let Some(Tag::Short(core)) = nbt.get(&"core".into()) {
            look.core = Core::from_number(*core);
        }
        if let Some(Tag::String(worn)) = nbt.get(&"worn".into()) {
            look.accessories = Accessories::from_letters(&worn.to_string().unwrap_or_default());
        }
        if let Some(Tag::Short(color)) = nbt.get(&"color".into()) {
            look.color = i8::try_from(*color).unwrap_or(-1);
        }
        if let Some(Tag::Compound(carried)) = nbt.get(&"carried".into()) {
            look.carried = Some(carried.clone());
        }
        look.began = Motion::ALL.map(|motion| match nbt.get(&motion.key().into()) {
            Some(Tag::Long(began)) => Some(*began),
            _ => None,
        });
        look
    }

    /// The ticks a motion still has, 0 when it is over.
    fn left(&self, motion: Motion, now: i64) -> i64 {
        let Some(began) = self.began[motion as usize] else {
            return 0;
        };
        let gone = now.saturating_sub(began).max(0);
        (motion.ticks() - gone).max(0)
    }

    /// Begins a motion, unless it still runs.
    fn begin(&mut self, motion: Motion, now: i64) {
        if self.left(motion, now) == 0 {
            self.began[motion as usize] = Some(now);
        }
    }
}

static LOOK: AttachmentType<Look> = AttachmentType {
    namespace: "thaumrust_3",
    name: "golem_look",
    default: Look::default,
    codec: Some(AttachmentCodec {
        encode: |look| Ok(look.save()),
        decode: |nbt| Ok(Look::load(nbt)),
    }),
    copy_on_death: false,
    sync: true,
};

/// Changes a golem's look; it is sent only when that made a difference.
fn change(host: &mut dyn ServerHost, entity: EntityRef, with: impl FnOnce(&mut Look)) {
    let holder = Holder::Entity(entity.id());
    let before = LOOK.get_existing(host, holder).ok().flatten();
    let mut look = before.clone().unwrap_or_default();
    with(&mut look);
    if before.as_ref() != Some(&look)
        && let Err(error) = LOOK.set(host, holder, look)
    {
        log::error!("a golem's look was not saved: {error:?}");
    }
}

/// Shows a motion of the golem to all who see it.
pub fn start(host: &mut dyn ServerHost, entity: EntityRef, motion: Motion) {
    let now = entity.level(host).and_then(|level| level.game_time(&*host));
    if let Some(now) = now {
        change(host, entity, |look| look.begin(motion, now));
    }
}

/// A golem as the last tick left it.
struct Seen {
    carried: Option<CoreStack>,
}

static SEEN: Mutex<BTreeMap<u32, Seen>> = Mutex::new(BTreeMap::new());

struct Shown;

#[mod_api::horizon_part]
impl EntityPart for Shown {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tell(host, event.entity);
    }
}

fn tell(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(golem) = body::state(host, entity) else {
        return;
    };
    let seen = Seen {
        carried: golem.carried.clone(),
    };
    let before = lock(&SEEN).insert(entity.id(), seen);
    // The carried stack is written out only when it is another one.
    let other_load = before
        .as_ref()
        .is_none_or(|before| before.carried != golem.carried);
    let carried = golem.carried.as_ref().filter(|_| other_load);
    let carried = carried
        .and_then(|stack| body::engine_stack(host, entity, stack))
        .and_then(|stack| stack.to_saved_nbt(host));
    change(host, entity, |look| {
        look.core = golem.core;
        look.accessories = golem.accessories;
        look.color = golem.color;
        if other_load {
            look.carried = carried;
        }
    });
}

// What the client makes of it.

const TOLD: &str = "thaumrust_3:look";
const HEALTH: &str = "thaumrust_3:health";
/// More golems than this in view forget their stacks and look them up again.
const KEPT: usize = 256;

struct Load {
    nbt: Compound,
    stack: ItemStack,
    hold: Hold,
}

/// The stacks the golems in view carry, by entity id: a renderer has no host to read one with.
static LOADS: Mutex<BTreeMap<u32, Load>> = Mutex::new(BTreeMap::new());

struct Told;

impl EntityRenderStateModifier for Told {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        if let Some(living) = host.living(entity)
            && let (Some(health), Some(most)) = (living.health(host), living.max_health(host))
            && most > 0.0
        {
            let share = f64::from(health / most);
            values.set(HEALTH, Tag::Double(share.to_bits()));
        }
        let looks = host.query(&LOOK).map_err(|error| format!("{error:?}"))?;
        let Ok(Some(look)) = looks.get(AttachmentHolder::Entity(entity)) else {
            return Ok(());
        };
        keep_load(host, entity.id(), look.carried.as_ref());
        values.set(TOLD, Tag::Compound(look.save()));
        Ok(())
    }
}

fn keep_load(host: &dyn ClientHost, entity: u32, carried: Option<&Compound>) {
    let mut loads = lock(&LOADS);
    if loads.get(&entity).map(|load| &load.nbt) == carried {
        return;
    }
    loads.remove(&entity);
    if loads.len() >= KEPT {
        loads.clear();
    }
    if let Some(nbt) = carried
        && let Some(stack) = ItemStack::from_saved_nbt(host, nbt)
    {
        let load = Load {
            nbt: nbt.clone(),
            hold: render_extras::hold(host, &stack),
            stack,
        };
        loads.insert(entity, load);
    }
}

// The cracks. The engine tints a model but cannot fade it, so there is a picture for each strength.

const CRACK_STEPS: usize = 10;

#[derive(Clone, Copy, PartialEq)]
enum Cracks {
    /// Not tried in this world.
    No,
    /// Not asked again until the next world.
    Refused,
    Made([RenderTypeRef; CRACK_STEPS]),
}

static CRACKS: Mutex<Cracks> = Mutex::new(Cracks::No);

/// `client_tick_post`: makes the pictures once a world is open.
pub fn client_tick(host: &mut dyn ClientHost) {
    if host.local_player().is_none() {
        *lock(&CRACKS) = Cracks::No;
        return;
    }
    if *lock(&CRACKS) != Cracks::No {
        return;
    }
    let made = match make_cracks(host) {
        Ok(kinds) => Cracks::Made(kinds),
        Err(error) => {
            log::warn!("hurt golems show no cracks: {error}");
            Cracks::Refused
        }
    };
    *lock(&CRACKS) = made;
}

fn make_cracks(host: &mut dyn ClientHost) -> Result<[RenderTypeRef; CRACK_STEPS], String> {
    let sprite = host.texture_sprites(&[DAMAGE]).into_iter().next().flatten();
    let sprite = sprite.ok_or_else(|| format!("no texture {DAMAGE}"))?;
    let pixels = host.sprite_pixels(&[sprite])?.into_iter().next().flatten();
    let pixels = pixels.ok_or_else(|| format!("no pixels of {DAMAGE}"))?;
    let edge = (pixels.len() / 4).isqrt() as u32;
    let mut kinds = Vec::with_capacity(CRACK_STEPS);
    for step in 1..=CRACK_STEPS {
        let id = Identifier::parse(&format!("thaumrust_3:golem_cracks_{step}"))
            .map_err(|error| format!("{error:?}"))?;
        match host.create_dynamic_texture(&id, edge, edge, &faded(&pixels, step)) {
            // The name is taken when it is still there from the world before.
            Ok(()) | Err(DynamicTextureError::NameTaken) => {}
            Err(error) => return Err(format!("{error:?}")),
        }
        kinds.push(host.render_assets().entity_translucent(&id));
    }
    <[RenderTypeRef; CRACK_STEPS]>::try_from(kinds).map_err(|_| "too few pictures".into())
}

/// The picture at `step` tenths of its strength.
fn faded(rgba: &[u8], step: usize) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for alpha in out.iter_mut().skip(3).step_by(4) {
        *alpha = (usize::from(*alpha) * step / CRACK_STEPS) as u8;
    }
    out
}

/// Which picture shows a golem with this share of its health; none when it is whole.
fn crack_step(health: f32) -> Option<usize> {
    if health >= 1.0 {
        return None;
    }
    let steps = CRACK_STEPS as f32;
    let step = ((1.0 - health.max(0.0)) * steps).round() as usize;
    Some(step.clamp(1, CRACK_STEPS) - 1)
}

// The models.

/// What a piece turns with.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Limb {
    Head,
    Body,
    RightLeg,
    LeftLeg,
    RightArm,
    LeftArm,
}

struct Piece {
    limb: Limb,
    part: ModelPart,
}

/// How far down the original puts the neck, in its texels before the scale of 0.4.
const NECK: f32 = 30.0;
const SCALE: f32 = 0.4;

/// Texture offset, corner, size.
type Cube = ([i32; 2], [f32; 3], [f32; 3]);

fn piece(limb: Limb, mirrored: bool, cubes: &[Cube]) -> Piece {
    piece_grown(limb, mirrored, cubes, &[])
}

/// The cubes of `grown` are half a texel larger on every side.
fn piece_grown(limb: Limb, mirrored: bool, cubes: &[Cube], grown: &[Cube]) -> Piece {
    let pivot = match limb {
        Limb::Head => PartPose::offset(0.0, NECK, -2.0),
        Limb::RightLeg => PartPose::offset(-4.0, NECK + 18.0, 0.0),
        Limb::LeftLeg => PartPose::offset(5.0, NECK + 18.0, 0.0),
        Limb::Body | Limb::RightArm | Limb::LeftArm => PartPose::offset(0.0, NECK, 0.0),
    };
    let mut list = CubeListBuilder::create().set_mirror(mirrored);
    for ([u, v], corner, size) in cubes {
        list = list.tex_offs(*u, *v).add_box(*corner, *size);
    }
    for ([u, v], corner, size) in grown {
        let more = CubeDeformation::new(0.5);
        list = list.tex_offs(*u, *v).add_box_with(*corner, *size, more);
    }
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "piece", list, pivot);
    let root = LayerDefinition::create(mesh, 128, 128).bake_root();
    let part = root.get_child("piece").cloned().unwrap_or(root);
    Piece { limb, part }
}

struct Models {
    head: Piece,
    smart_head: Piece,
    observer_head: Piece,
    body: Piece,
    marker: Piece,
    legs: [Piece; 2],
    fast_legs: [Piece; 2],
    arms: [Piece; 2],
    strong_arms: [Piece; 2],
    /// The advanced golems' own head, the brain in it and the jar over that.
    advanced_head: Piece,
    brain: Piece,
    jar: Piece,
    fez: Piece,
    hat: [Piece; 2],
    glasses: Piece,
    visor: Piece,
    bowtie: Piece,
    plates: [Piece; 3],
    dart_gun: Piece,
}

fn legs(uv: [i32; 2]) -> [Piece; 2] {
    let leg: Cube = (uv, [-3.5, -3.0, -3.0], [6.0, 16.0, 5.0]);
    [
        piece(Limb::RightLeg, false, &[leg]),
        piece(Limb::LeftLeg, true, &[leg]),
    ]
}

fn arms(uv: [i32; 2]) -> [Piece; 2] {
    let size = [4.0, 25.0, 6.0];
    [
        piece(Limb::RightArm, false, &[(uv, [-12.0, -2.5, -3.0], size)]),
        piece(Limb::LeftArm, true, &[(uv, [8.0, -2.5, -3.0], size)]),
    ]
}

static MODELS: LazyLock<Models> = LazyLock::new(|| {
    let head = |uv, corner, size| piece(Limb::Head, false, &[(uv, corner, size)]);
    let body = |uv, corner, size| piece(Limb::Body, false, &[(uv, corner, size)]);
    Models {
        head: head([0, 0], [-4.0, -11.0, -5.5], [8.0, 9.0, 8.0]),
        smart_head: head([0, 96], [-4.0, -13.0, -5.5], [8.0, 11.0, 8.0]),
        observer_head: head([0, 17], [-4.0, -11.0, -5.5], [8.0, 9.0, 8.0]),
        body: piece_grown(
            Limb::Body,
            false,
            &[([0, 40], [-8.0, -2.0, -6.0], [16.0, 12.0, 11.0])],
            &[([0, 70], [-4.5, 10.0, -3.0], [9.0, 5.0, 6.0])],
        ),
        marker: body([0, 88], [-2.0, 3.0, -7.0], [4.0, 6.0, 1.0]),
        legs: legs([37, 0]),
        fast_legs: legs([60, 0]),
        arms: arms([60, 21]),
        strong_arms: arms([60, 58]),
        advanced_head: head([64, 113], [-4.0, -9.0, -5.5], [8.0, 7.0, 8.0]),
        brain: head([96, 118], [-3.5, -12.0, -5.0], [7.0, 3.0, 7.0]),
        jar: head([96, 104], [-4.0, -13.0, -5.5], [8.0, 4.0, 8.0]),
        fez: head([0, 94], [-4.5, -15.0, -6.0], [9.0, 7.0, 9.0]),
        hat: [
            head([0, 110], [-4.5, -17.0, -6.0], [9.0, 9.0, 9.0]),
            head([36, 114], [-6.5, -9.0, -8.0], [13.0, 1.0, 13.0]),
        ],
        glasses: head([0, 80], [-4.5, -8.0, -6.0], [9.0, 4.0, 9.0]),
        visor: head([0, 70], [-5.0, -8.0, -6.0], [10.0, 5.0, 5.0]),
        bowtie: body([0, 0], [-8.5, -2.0, -6.5], [17.0, 4.0, 12.0]),
        plates: [
            body([32, 40], [-6.5, -1.0, -7.0], [13.0, 12.0, 13.0]),
            body([0, 44], [-8.5, -4.0, -6.5], [3.0, 6.0, 12.0]),
            piece(
                Limb::Body,
                true,
                &[([0, 44], [5.5, -4.0, -6.5], [3.0, 6.0, 12.0])],
            ),
        ],
        dart_gun: piece(
            Limb::LeftArm,
            false,
            &[([80, 80], [7.9, 7.5, -3.5], [6.0, 16.0, 7.0])],
        ),
    }
});

const fn sheet(kind: GolemKind) -> &'static str {
    match kind {
        GolemKind::Wood => "thaumrust_3:entity/golem_wood",
        GolemKind::Straw => "thaumrust_3:entity/golem_straw",
        GolemKind::Tallow => "thaumrust_3:entity/golem_tallow",
        GolemKind::Clay | GolemKind::AdvancedClay => "thaumrust_3:entity/golem_clay",
        GolemKind::Stone | GolemKind::AdvancedStone => "thaumrust_3:entity/golem_stone",
        GolemKind::IronGuardian => "thaumrust_3:entity/golem_iron",
    }
}

const fn is_advanced(kind: GolemKind) -> bool {
    matches!(kind, GolemKind::AdvancedClay | GolemKind::AdvancedStone)
}

/// The golem's own pieces in the order drawn, without the marker: the jar is seen through, so it is last.
fn own_pieces(models: &Models, kind: GolemKind, core: Core) -> Vec<&Piece> {
    if is_advanced(kind) {
        let mut pieces = vec![&models.advanced_head, &models.brain, &models.body];
        pieces.extend(models.legs.iter().chain(&models.arms));
        pieces.push(&models.jar);
        return pieces;
    }
    let head = match core {
        Core::Intelligence => &models.smart_head,
        Core::Perception => &models.observer_head,
        Core::Basic | Core::Speed | Core::Strength => &models.head,
    };
    let legs = match core {
        Core::Speed => &models.fast_legs,
        _ => &models.legs,
    };
    let arms = match core {
        Core::Strength => &models.strong_arms,
        _ => &models.arms,
    };
    let mut pieces = vec![head, &models.body];
    pieces.extend(legs.iter().chain(arms));
    pieces
}

fn worn_pieces<'a>(models: &'a Models, worn: &Accessories) -> Vec<&'a Piece> {
    let mut pieces = Vec::new();
    if worn.has(Accessory::DartLauncher) {
        pieces.push(&models.dart_gun);
    }
    if worn.has(Accessory::Fez) {
        pieces.push(&models.fez);
    } else if worn.has(Accessory::TopHat) {
        pieces.extend(&models.hat);
    }
    if worn.has(Accessory::Bowtie) {
        pieces.push(&models.bowtie);
    } else if worn.has(Accessory::IronPlating) {
        pieces.extend(&models.plates);
    }
    if worn.has(Accessory::Spectacles) {
        pieces.push(&models.glasses);
    } else if worn.has(Accessory::Visor) {
        pieces.push(&models.visor);
    }
    pieces
}

// Its pose.

/// The original's `func_78172_a`: from 1 down to -1 and back in `period`.
fn wave(at: f32, period: f32) -> f32 {
    ((at % period - period * 0.5).abs() - period * 0.25) / (period * 0.25)
}

/// Angles in radians. Of a pair, the right one is first; of the head, the yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    head: [f32; 2],
    legs: [f32; 2],
    arms: [f32; 2],
}

/// `walk` is how far it has walked and how fast it does; `head` is in degrees.
fn pose(look: &Look, now: i64, partial: f32, walk: [f32; 2], head: [f32; 2]) -> Pose {
    let [far, fast] = walk;
    let step = wave(far, 13.0);
    let mut arms = if look.carried.is_some() {
        [-1.0; 2]
    } else {
        [(-0.2 + 1.5 * step) * fast, (-0.2 - 1.5 * step) * fast]
    };
    let raised = |timer: i64| -2.0 + 1.5 * wave(timer as f32 - partial, 10.0);
    // Up for four ticks and down for four; at the very first the original does not move yet.
    let act = 4 - (look.left(Motion::Act, now) - 4).abs();
    let left_arm = look.left(Motion::LeftArm, now);
    if act > 0 {
        arms = [raised(act); 2];
    } else if left_arm > 0 {
        arms[1] = raised(left_arm);
    }
    Pose {
        head: head.map(f32::to_radians),
        legs: [-1.5 * step * fast, 1.5 * step * fast],
        arms,
    }
}

impl Pose {
    /// In a screen it stands still, its head as given in degrees.
    fn in_screen(head: [f32; 2]) -> Self {
        Self {
            head: head.map(f32::to_radians),
            legs: [0.0; 2],
            arms: [0.0; 2],
        }
    }

    fn put(&self, piece: &Piece) -> ModelPart {
        let mut part = piece.part.clone();
        match piece.limb {
            Limb::Head => [part.y_rot, part.x_rot] = self.head,
            Limb::Body => {}
            Limb::RightLeg => part.x_rot = self.legs[0],
            Limb::LeftLeg => part.x_rot = self.legs[1],
            Limb::RightArm => part.x_rot = self.arms[0],
            Limb::LeftArm => part.x_rot = self.arms[1],
        }
        part
    }
}

/// The roll of its walk, in degrees.
fn sway(walk: [f32; 2]) -> f32 {
    let [far, fast] = walk;
    if fast < 0.01 {
        return 0.0;
    }
    6.5 * wave(far + 6.0, 13.0)
}

/// How far a dying one has fallen on its side, in degrees.
fn tipped(death_time: f32) -> f32 {
    let part = (death_time - 1.0).max(0.0) / 20.0 * 1.6;
    part.sqrt().min(1.0) * 90.0
}

/// The shade of the whole golem: hurt, dying or healing, which hides the original's shade of a hit.
fn tint(red: bool, dying: bool, healing: i64) -> u32 {
    let mut color = [1.0; 3];
    if red && !dying {
        color = HIT;
    }
    if healing > 0 {
        let left = healing as f32;
        let side = 0.5 + left / 10.0;
        color = [side, 0.9 + left / 5.0, side];
    }
    if red {
        color = std::array::from_fn(|i| color[i] * RED[i]);
    }
    color.into_iter().fold(0, |rgb, part| {
        rgb << 8 | (part.clamp(0.0, 1.0) * 255.0).round() as u32
    })
}

// In its screen.

/// Around where the original's golem stands in the panel, `[x0, y0, x1, y1]`.
const SCREEN_BOX: [f32; 4] = [-1.4, 8.0, 38.6, 88.0];
/// Pixels a block.
const SCREEN_SIZE: f32 = 50.0;
/// Blocks down from the middle of the box, which puts its feet 68 pixels below the panel's top.
const SCREEN_DOWN: f32 = -0.094;
/// The body's turn from facing the viewer, to the right.
const SCREEN_TURN: f32 = -30.0;

thread_local! {
    /// The head's yaw and pitch while a screen draws a golem: the engine calls the renderer from within
    /// `DrawContext::entity`, and its look has one turn for body and head.
    static SCREEN_HEAD: Cell<Option<[f32; 2]>> = const { Cell::new(None) };
}

/// Draws the golem in the panel at `origin` as the original's screens do: in a fixed pose and bare, without its
/// accessories, its load and its cracks.
pub fn in_screen(draw: &mut dyn DrawContext, golem: EntityRef, origin: [f32; 2], head: [f32; 2]) {
    let [x, y] = origin;
    let [x0, y0, x1, y1] = SCREEN_BOX;
    let place = [x + x0, y + y0, x + x1, y + y1];
    let look = GuiEntityLook::Turned {
        yaw: SCREEN_TURN,
        pitch: head[1],
    };
    let view = GuiEntityView::new(place, SCREEN_SIZE, SCREEN_DOWN, look);
    SCREEN_HEAD.set(Some(head));
    // It can only fail for a golem that has just gone, and then the screen closes.
    let _ = draw.entity(&GuiEntity::existing(golem), view);
    SCREEN_HEAD.set(None);
}

// Drawing.

struct Golem(GolemKind);

impl EntityRenderer for Golem {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(living) = &entity.living else {
            return Ok(());
        };
        let mut look = match entity.values.get(TOLD) {
            Some(Tag::Compound(look)) => Look::load(look),
            _ => Look::default(),
        };
        if let Some(head) = SCREEN_HEAD.get() {
            look.accessories = Accessories::from_letters("");
            draw.push();
            self.stand(draw, living, 0.0);
            let drawn = self.draw_model(draw, &look, &Pose::in_screen(head), WHITE);
            draw.pop();
            return self.result(drawn);
        }
        let health = match entity.values.get(HEALTH) {
            Some(Tag::Double(share)) => f64::from_bits(*share) as f32,
            _ => 1.0,
        };
        let now = draw.game_time();
        let walk = [
            living.walk_animation_pos,
            living.walk_animation_speed.min(1.0),
        ];
        let dying = living.death_time > 0.0;
        let tint = tint(living.has_red_overlay, dying, look.left(Motion::Heal, now));
        let head = [living.y_rot, living.x_rot];
        let pose = pose(&look, now, entity.partial, walk, head);

        draw.push();
        // The original turns half round first, so what it turns one way about z goes the other way here.
        self.stand(draw, living, -tipped(living.death_time) - sway(walk));
        let drawn = self.draw_model(draw, &look, &pose, tint);
        let cracks = *lock(&CRACKS);
        if let Some(step) = crack_step(health)
            && let Cracks::Made(kinds) = cracks
        {
            for part in self.posed(&look, &pose) {
                draw_cracks(draw, &part, kinds[step]);
            }
        }
        if !dying && let Some(load) = lock(&LOADS).get(&entity.id) {
            render_extras::draw(draw, &load.stack, load.hold, entity.id as i32);
        }
        draw.pop();
        self.result(drawn)
    }
}

impl Golem {
    /// From the entity's place to the model's texels: turned as its body and rolled by `roll` degrees.
    fn stand(&self, draw: &mut dyn BlockEntityDrawContext, living: &LivingRenderState, roll: f32) {
        let size = living.scale;
        draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        draw.rotate_about([0.0, 0.0, 1.0], roll, [0.0; 3]);
        draw.scale([size, -size, -size]);
        draw.translate([0.0, -1.507_812_5, 0.0]);
        draw.scale([SCALE; 3]);
    }

    fn result(&self, drawn: bool) -> Result<(), String> {
        if drawn {
            Ok(())
        } else {
            Err(format!("a texture of {:?} is missing", self.0))
        }
    }

    fn marker(&self, look: &Look) -> Option<u32> {
        color_rgb(look.color).filter(|_| !is_advanced(self.0))
    }

    /// Its own pieces, the marker with them.
    fn posed(&self, look: &Look, pose: &Pose) -> Vec<ModelPart> {
        let models = &*MODELS;
        let marker = self.marker(look).map(|_| &models.marker);
        let pieces = own_pieces(models, self.0, look.core);
        let pieces = marker.into_iter().chain(pieces);
        pieces.map(|piece| pose.put(piece)).collect()
    }

    fn draw_model(
        &self,
        draw: &mut dyn BlockEntityDrawContext,
        look: &Look,
        pose: &Pose,
        tint: u32,
    ) -> bool {
        let models = &*MODELS;
        let skin = sheet(self.0);
        let mut drawn = true;
        if let Some(color) = self.marker(look) {
            drawn &= draw.model_part(&pose.put(&models.marker), skin, color);
        }
        for piece in own_pieces(models, self.0, look.core) {
            drawn &= draw.model_part(&pose.put(piece), skin, tint);
        }
        for piece in worn_pieces(models, &look.accessories) {
            drawn &= draw.model_part(&pose.put(piece), DECORATION, tint);
        }
        drawn
    }
}

/// How far the cracks lie above the golem's faces, in texels, so that the two do not flicker.
const LIFT: f32 = 0.1;

/// A piece's faces once more, with the cracks on them.
fn draw_cracks(draw: &mut dyn BlockEntityDrawContext, part: &ModelPart, kind: RenderTypeRef) {
    draw.push();
    draw.translate([part.x / 16.0, part.y / 16.0, part.z / 16.0]);
    draw.rotate_about([0.0, 0.0, 1.0], part.z_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], part.y_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], part.x_rot.to_degrees(), [0.0; 3]);
    for face in &part.polygons {
        // A model's face starts at its top right corner, a quad at its top left one.
        let [a, b, c, d] = face.vertices;
        let corners = [b, c, d, a];
        draw.textured_quad(
            kind,
            corners.map(|corner| {
                std::array::from_fn(|i| (corner.pos[i] + face.normal[i] * LIFT) / 16.0)
            }),
            corners.map(|corner| [corner.u, corner.v]),
            WHITE,
        );
    }
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_picture_is_the_content_file() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/assets/thaumrust_3/textures/entity/golem_damage.png"
        );
        assert!(
            std::fs::read(file).unwrap() == DAMAGE_PNG,
            "copy {file} here again"
        );
    }

    fn still(look: &Look, now: i64) -> Pose {
        pose(look, now, 0.0, [0.0; 2], [0.0; 2])
    }

    #[test]
    fn each_golem_has_the_sheet_of_its_material() {
        for kind in GolemKind::ALL {
            let id = body::entity_id(kind);
            let material = sheet(kind).rsplit('_').next().unwrap_or("none");
            assert!(id.contains(material), "{id} is drawn as {material}");
        }
    }

    #[test]
    fn the_cracks_are_a_picture_the_engine_takes_as_a_runtime_sprite() {
        assert!(DAMAGE_PNG.starts_with(b"\x89PNG") && DAMAGE_PNG.len() <= 256 * 1024);
        let side = |at: usize| {
            DAMAGE_PNG[at..at + 4]
                .iter()
                .fold(0, |n, b| n << 8 | u32::from(*b))
        };
        assert_eq!([side(16), side(20)], [256; 2]);
    }

    #[test]
    fn in_a_screen_only_its_head_is_turned() {
        let pose = Pose::in_screen([20.0, 3.0]);
        assert_eq!(pose.head, [20.0_f32.to_radians(), 3.0_f32.to_radians()]);
        assert_eq!((pose.legs, pose.arms), ([0.0; 2], [0.0; 2]));
    }

    #[test]
    fn a_look_is_sent_whole() {
        let mut look = Look {
            core: Core::Strength,
            accessories: Accessories::from_letters("HG"),
            color: 14,
            carried: Some([("id".into(), Tag::String("minecraft:dirt".into()))].into()),
            ..Look::default()
        };
        look.begin(Motion::Heal, 77);
        assert_eq!(Look::load(&look.save()), look);
        assert_eq!(Look::load(&Compound::default()), Look::default());
    }

    #[test]
    fn the_core_changes_one_piece_of_the_plain_model() {
        let models = &*MODELS;
        let drawn = |core, piece: &Piece| {
            own_pieces(models, GolemKind::Wood, core)
                .iter()
                .any(|drawn| std::ptr::eq(*drawn, piece))
        };
        assert!(drawn(Core::Basic, &models.head));
        assert!(drawn(Core::Speed, &models.fast_legs[0]) && !drawn(Core::Speed, &models.legs[0]));
        assert!(drawn(Core::Intelligence, &models.smart_head));
        assert!(drawn(Core::Perception, &models.observer_head));
        assert!(drawn(Core::Strength, &models.strong_arms[1]));
        assert!(!drawn(Core::Basic, &models.strong_arms[1]));
    }

    #[test]
    fn an_advanced_golem_has_a_brain_in_a_jar_and_no_marker() {
        let models = &*MODELS;
        let pieces = own_pieces(models, GolemKind::AdvancedClay, Core::Intelligence);
        assert!(std::ptr::eq(pieces[1], &models.brain));
        let last = pieces.last().copied();
        assert!(last.is_some_and(|last| std::ptr::eq(last, &models.jar)));
        let red = Look {
            color: 14,
            ..Look::default()
        };
        assert_eq!(Golem(GolemKind::AdvancedClay).marker(&red), None);
        assert_eq!(Golem(GolemKind::Clay).marker(&red), Some(0xB3_312C));
        assert_eq!(Golem(GolemKind::Clay).marker(&Look::default()), None);
    }

    #[test]
    fn every_piece_has_its_faces_and_its_feet_stand_on_the_ground() {
        let models = &*MODELS;
        for core in Core::ALL {
            for piece in own_pieces(models, GolemKind::Stone, core) {
                let boxes = if std::ptr::eq(piece, &models.body) {
                    2
                } else {
                    1
                };
                assert_eq!(piece.part.polygons.len(), boxes * 6);
            }
        }
        let leg = &models.legs[0].part;
        let corners = leg.polygons.iter().flat_map(|face| face.vertices);
        let lowest = corners.map(|corner| corner.pos[1]).fold(0.0, f32::max);
        let sole = (leg.y + lowest) * SCALE;
        assert!((sole - 24.125).abs() < 0.5, "the sole is at {sole}");
    }

    #[test]
    fn accessories_are_drawn_one_of_each_pair() {
        let count = |letters| worn_pieces(&MODELS, &Accessories::from_letters(letters)).len();
        assert_eq!(count(""), 0);
        assert_eq!(count("F"), 1);
        assert_eq!(count("H"), 2);
        assert_eq!(count("P"), 3);
        assert_eq!(count("HGB"), 4);
        assert_eq!(count("RHPV"), 7);
    }

    #[test]
    fn legs_and_arms_swing_against_each_other() {
        let walking = pose(&Look::default(), 0, 0.0, [0.0, 1.0], [90.0, 0.0]);
        assert_eq!(walking.legs, [-1.5, 1.5]);
        assert_eq!(walking.arms, [1.3, -1.7]);
        assert!((walking.head[0] - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(still(&Look::default(), 0).legs, [0.0; 2]);
    }

    #[test]
    fn a_load_is_held_out_in_both_arms() {
        let look = Look {
            carried: Some(Compound::default()),
            ..Look::default()
        };
        assert_eq!(still(&look, 0).arms, [-1.0; 2]);
    }

    #[test]
    fn a_motion_raises_the_arms_and_ends() {
        let mut look = Look::default();
        look.begin(Motion::Act, 100);
        assert_eq!(still(&look, 100).arms, [0.0; 2]);
        let top = still(&look, 104).arms;
        assert!(top[0] < -2.8 && top[0] == top[1]);
        look.begin(Motion::Act, 104);
        let after = still(&look, 108).arms;
        assert_eq!(after, [0.0; 2], "one that runs is not begun again");

        look.begin(Motion::LeftArm, 200);
        let shot = still(&look, 201).arms;
        assert!(shot[0] == 0.0 && shot[1] < -1.0);
        assert_eq!(still(&look, 203).arms, [0.0; 2]);
    }

    #[test]
    fn it_flashes_green_for_five_ticks_once_told() {
        let mut look = Look::default();
        look.begin(Motion::Heal, 10);
        assert_eq!(look.left(Motion::Heal, 10), 5);
        assert_eq!(look.left(Motion::Heal, 15), 0);
        assert_eq!(tint(false, false, 1), 0x99_FF99);
        assert_eq!(tint(false, false, 0), WHITE);
    }

    #[test]
    fn a_hit_shows_red_and_a_dying_golem_less_so() {
        assert_eq!(tint(true, false, 0), 0xE6_5959);
        assert_eq!(tint(true, true, 0), 0xFF_B3B3);
    }

    #[test]
    fn cracks_grow_with_the_damage() {
        assert_eq!(crack_step(1.0), None);
        assert_eq!(crack_step(0.99), Some(0));
        assert_eq!(crack_step(0.5), Some(4));
        assert_eq!(crack_step(0.0), Some(9));
        assert_eq!(faded(&[9, 8, 7, 200], 5), [9, 8, 7, 100]);
        assert_eq!(faded(&[9, 8, 7, 200], 10), [9, 8, 7, 200]);
    }

    #[test]
    fn it_rolls_as_it_walks_and_falls_over_when_it_dies() {
        assert_eq!(sway([5.0, 0.0]), 0.0);
        assert_eq!(sway([7.0, 1.0]), 6.5);
        assert_eq!(tipped(0.0), 0.0);
        assert_eq!(tipped(20.0), 90.0);
    }
}
