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

const DAMAGE: &str = "thaumrust_3:block/golem_damage";
const DAMAGE_PNG: &[u8] = include_bytes!("golem_damage.png");
const WHITE: u32 = 0xFF_FFFF;

const HIT: [f32; 3] = [0.9, 0.5, 0.5];

const RED: [f32; 3] = [1.0, 0.7, 0.7];

pub fn register(r: &mut dyn Registrar) {
    for kind in GolemKind::ALL {
        r.entity_part(&body::entity_id(kind), Shown);
    }
}

pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    for kind in GolemKind::ALL {
        let renderer = Arc::new(Golem(kind));
        event.renderers.register(body::entity_id(kind), renderer);
    }
}

pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    for kind in GolemKind::ALL {
        let modifier = Arc::new(Told);
        event.modifiers.register(body::entity_id(kind), modifier);
    }
}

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

pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if body::kind_of(event.kind).is_some() {
        lock(&SEEN).remove(&event.entity);
    }
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Act,

    LeftArm,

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
    cracks: Option<u8>,

    began: [Option<i64>; 3],
}

impl Default for Look {
    fn default() -> Self {
        Self {
            core: Core::Basic,
            accessories: Accessories::from_letters(""),
            color: -1,
            carried: None,
            cracks: None,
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
        if let Some(step) = self.cracks {
            nbt.insert("cracks".into(), Tag::Short(step.into()));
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
        if let Some(Tag::Short(step)) = nbt.get(&"cracks".into()) {
            let step = u8::try_from(*step).ok();
            look.cracks = step.filter(|step| usize::from(*step) < CRACK_STEPS);
        }
        look.began = Motion::ALL.map(|motion| match nbt.get(&motion.key().into()) {
            Some(Tag::Long(began)) => Some(*began),
            _ => None,
        });
        look
    }

    fn left(&self, motion: Motion, now: i64) -> i64 {
        let Some(began) = self.began[motion as usize] else {
            return 0;
        };
        let gone = now.saturating_sub(began).max(0);
        (motion.ticks() - gone).max(0)
    }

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

pub fn start(host: &mut dyn ServerHost, entity: EntityRef, motion: Motion) {
    let now = entity.level(host).and_then(|level| level.game_time(&*host));
    if let Some(now) = now {
        change(host, entity, |look| look.begin(motion, now));
    }
}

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

    let other_load = before
        .as_ref()
        .is_none_or(|before| before.carried != golem.carried);
    let carried = golem.carried.as_ref().filter(|_| other_load);
    let carried = carried
        .and_then(|stack| body::engine_stack(host, entity, stack))
        .and_then(|stack| stack.to_saved_nbt(host));
    let cracks = host.living(entity).and_then(|living| {
        let (health, most) = (living.health(&*host)?, living.max_health(&*host)?);
        crack_step(if most > 0.0 { health / most } else { 1.0 })
    });
    change(host, entity, |look| {
        look.cracks = cracks;
        look.core = golem.core;
        look.accessories = golem.accessories;
        look.color = golem.color;
        if other_load {
            look.carried = carried;
        }
    });
}

const TOLD: &str = "thaumrust_3:look";

const KEPT: usize = 256;

struct Load {
    nbt: Compound,
    stack: ItemStack,
    hold: Hold,
}

static LOADS: Mutex<BTreeMap<u32, Load>> = Mutex::new(BTreeMap::new());

struct Told;

impl EntityRenderStateModifier for Told {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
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

const CRACK_STEPS: usize = 10;

#[derive(Clone, Copy, PartialEq)]
enum Cracks {
    No,

    Refused,
    Made([RenderTypeRef; CRACK_STEPS]),
}

static CRACKS: Mutex<Cracks> = Mutex::new(Cracks::No);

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
            Ok(()) | Err(DynamicTextureError::NameTaken) => {}
            Err(error) => return Err(format!("{error:?}")),
        }
        kinds.push(host.render_assets().entity_translucent(&id));
    }
    <[RenderTypeRef; CRACK_STEPS]>::try_from(kinds).map_err(|_| "too few pictures".into())
}

fn faded(rgba: &[u8], step: usize) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for alpha in out.iter_mut().skip(3).step_by(4) {
        *alpha = (usize::from(*alpha) * step / CRACK_STEPS) as u8;
    }
    out
}

fn crack_step(health: f32) -> Option<u8> {
    if health >= 1.0 {
        return None;
    }
    let steps = CRACK_STEPS as f32;
    let step = ((1.0 - health.max(0.0)) * steps).round();
    Some(step.clamp(1.0, steps) as u8 - 1)
}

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

const SCALE: f32 = 0.85;
const SOLE: f32 = 28.4;
const HIP: f32 = SOLE - 6.0;
const NECK: f32 = SOLE - 13.0;
const SHOULDER: f32 = 4.0;
const SHEET_SIZE: u32 = 64;

const LOAD_SCALE: f32 = 0.4 / SCALE;
const LOAD_DOWN: f32 = 0.2;

type Cube = ([i32; 2], [f32; 3], [f32; 3], f32);

fn piece(limb: Limb, cubes: &[Cube]) -> Piece {
    piece_turned(limb, false, cubes)
}

fn piece_turned(limb: Limb, mirrored: bool, cubes: &[Cube]) -> Piece {
    let pivot = match limb {
        Limb::Head | Limb::Body => PartPose::offset(0.0, NECK, 0.0),
        Limb::RightArm => PartPose::offset(-SHOULDER, NECK, 0.0),
        Limb::LeftArm => PartPose::offset(SHOULDER, NECK, 0.0),
        Limb::RightLeg | Limb::LeftLeg => PartPose::offset(0.0, HIP, 0.0),
    };
    let mut list = CubeListBuilder::create().set_mirror(mirrored);
    for ([u, v], corner, size, grown) in cubes {
        let more = CubeDeformation::new(*grown);
        list = list.tex_offs(*u, *v).add_box_with(*corner, *size, more);
    }
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    mesh.add_or_replace_child(root, "piece", list, pivot);
    let root = LayerDefinition::create(mesh, SHEET_SIZE, SHEET_SIZE).bake_root();
    let part = root.get_child("piece").cloned().unwrap_or(root);
    Piece { limb, part }
}

struct Models {
    head: Piece,
    body: Piece,
    arms: [Piece; 2],
    legs: [Piece; 2],

    tuft: Piece,
    twig: Piece,
    pads: [Piece; 2],
    brow: Piece,

    marker: Piece,
    crystals: [Piece; 5],
    cage: Piece,
    fez: Piece,
    hat: Piece,
    glasses: Piece,
    visor: Piece,
    bowtie: Piece,
    plates: [Piece; 3],
    dart_gun: Piece,
}

static MODELS: LazyLock<Models> = LazyLock::new(|| {
    let crystal = |u| {
        piece(
            Limb::Body,
            &[([u, 52], [-1.0, 1.7, -3.3], [2.0, 3.0, 1.0], 0.0)],
        )
    };
    let arm = [2.0, 11.0, 3.0];
    let leg = [3.0, 6.0, 3.0];
    let pad = [3.0, 3.0, 4.0];
    Models {
        head: piece(
            Limb::Head,
            &[([0, 0], [-3.5, -6.0, -3.7], [7.0, 6.0, 6.0], 0.0)],
        ),
        body: piece(
            Limb::Body,
            &[
                ([26, 0], [-4.0, 0.0, -2.5], [8.0, 5.0, 5.0], 0.0),
                ([0, 12], [-3.0, 5.0, -2.0], [6.0, 2.0, 4.0], 0.0),
            ],
        ),
        arms: [
            piece(Limb::RightArm, &[([20, 12], [-2.0, -0.5, -1.5], arm, 0.0)]),
            piece(Limb::LeftArm, &[([30, 12], [0.0, -0.5, -1.5], arm, 0.0)]),
        ],
        legs: [
            piece(Limb::RightLeg, &[([40, 12], [-3.15, 0.0, -1.5], leg, 0.0)]),
            piece(Limb::LeftLeg, &[([52, 12], [0.15, 0.0, -1.5], leg, 0.0)]),
        ],
        tuft: piece(
            Limb::Head,
            &[([28, 26], [-2.5, -7.0, -2.7], [5.0, 1.0, 4.0], 0.0)],
        ),
        twig: piece(
            Limb::Head,
            &[
                ([46, 26], [3.1, -5.0, -1.0], [2.0, 2.0, 2.0], 0.0),
                ([0, 33], [3.9, -5.8, -1.5], [3.0, 1.0, 3.0], 0.0),
            ],
        ),
        pads: [
            piece(Limb::RightArm, &[([0, 26], [-2.5, -1.1, -2.0], pad, 0.0)]),
            piece(Limb::LeftArm, &[([14, 26], [-0.5, -1.1, -2.0], pad, 0.0)]),
        ],
        brow: piece(
            Limb::Head,
            &[([12, 33], [-3.5, -5.0, -4.3], [7.0, 1.0, 1.0], 0.0)],
        ),
        marker: piece(
            Limb::Body,
            &[([32, 52], [-2.0, 4.8, -2.7], [4.0, 3.0, 1.0], 0.0)],
        ),
        crystals: [0, 6, 12, 18, 24].map(crystal),
        cage: piece(
            Limb::Head,
            &[
                ([0, 0], [-3.5, -6.2, -3.7], [7.0, 1.0, 6.0], 0.2),
                ([44, 0], [-1.5, -8.4, -1.7], [3.0, 2.0, 2.0], 0.2),
                ([26, 0], [-2.5, -8.4, -2.7], [5.0, 2.0, 4.0], 0.0),
                ([0, 7], [-2.5, -9.3, -2.7], [5.0, 1.0, 4.0], -0.1),
            ],
        ),
        fez: piece(
            Limb::Head,
            &[
                ([0, 12], [-3.0, -10.0, -3.2], [6.0, 4.0, 5.0], 0.15),
                ([22, 12], [2.6, -10.1, -1.2], [1.0, 3.0, 1.0], 0.1),
            ],
        ),
        hat: piece(
            Limb::Head,
            &[
                ([0, 22], [-4.5, -6.9, -4.7], [9.0, 1.0, 8.0], 0.0),
                ([26, 12], [-3.0, -11.8, -3.2], [6.0, 5.0, 5.0], 0.1),
            ],
        ),
        glasses: piece(
            Limb::Head,
            &[([34, 22], [-3.5, -5.0, -3.7], [7.0, 4.0, 5.0], 0.35)],
        ),
        visor: piece(
            Limb::Head,
            &[([0, 31], [-3.5, -5.0, -3.7], [7.0, 4.0, 4.0], 0.55)],
        ),
        bowtie: piece(
            Limb::Body,
            &[([22, 31], [-2.5, -1.2, -4.2], [5.0, 3.0, 1.0], 0.0)],
        ),
        plates: [
            piece(
                Limb::Body,
                &[([34, 31], [-4.0, 0.0, -2.5], [8.0, 5.0, 5.0], 0.4)],
            ),
            piece(Limb::RightArm, &[([0, 41], [-2.2, -1.0, -2.0], pad, 0.5)]),
            piece_turned(
                Limb::LeftArm,
                true,
                &[([0, 41], [-0.8, -1.0, -2.0], pad, 0.5)],
            ),
        ],
        dart_gun: piece(
            Limb::LeftArm,
            &[
                ([14, 41], [1.6, 2.5, -1.0], [2.0, 8.0, 2.0], 0.0),
                ([22, 41], [2.1, 8.6, -4.5], [1.0, 1.0, 9.0], 0.0),
                ([42, 41], [1.6, 10.3, -1.0], [2.0, 2.0, 2.0], 0.1),
            ],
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

fn bare_pieces(models: &Models) -> Vec<&Piece> {
    let mut pieces = vec![&models.head, &models.body];
    pieces.extend(models.legs.iter().chain(&models.arms));
    pieces
}

fn skin_pieces<'a>(models: &'a Models, kind: GolemKind, worn: &Accessories) -> Vec<&'a Piece> {
    let mut pieces = bare_pieces(models);
    let hatted = worn.has(Accessory::Fez) || worn.has(Accessory::TopHat);
    match kind {
        GolemKind::Straw if !hatted => pieces.push(&models.tuft),
        GolemKind::Wood if !hatted => pieces.push(&models.twig),
        GolemKind::IronGuardian => {
            if !worn.has(Accessory::IronPlating) {
                pieces.extend(&models.pads);
            }
            if !worn.has(Accessory::Visor) {
                pieces.push(&models.brow);
            }
        }
        _ => {}
    }
    pieces
}

const fn crystal(models: &Models, core: Core) -> &Piece {
    let [basic, speed, intelligence, perception, strength] = &models.crystals;
    match core {
        Core::Basic => basic,
        Core::Speed => speed,
        Core::Intelligence => intelligence,
        Core::Perception => perception,
        Core::Strength => strength,
    }
}

fn trim_pieces<'a>(
    models: &'a Models,
    kind: GolemKind,
    core: Core,
    worn: &Accessories,
) -> Vec<&'a Piece> {
    let mut pieces = vec![crystal(models, core)];
    if is_advanced(kind) {
        pieces.push(&models.cage);
    }
    pieces.extend(worn_pieces(models, worn));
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
        pieces.push(&models.hat);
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

fn wave(at: f32, period: f32) -> f32 {
    ((at % period - period * 0.5).abs() - period * 0.25) / (period * 0.25)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    head: [f32; 2],
    legs: [f32; 2],
    arms: [f32; 2],
}

fn pose(look: &Look, now: i64, partial: f32, walk: [f32; 2], head: [f32; 2]) -> Pose {
    let [far, fast] = walk;
    let step = wave(far, 13.0);
    let mut arms = if look.carried.is_some() {
        [-1.0; 2]
    } else {
        [(-0.2 + 1.5 * step) * fast, (-0.2 - 1.5 * step) * fast]
    };
    let raised = |timer: i64| -2.0 + 1.5 * wave(timer as f32 - partial, 10.0);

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

fn sway(walk: [f32; 2]) -> f32 {
    let [far, fast] = walk;
    if fast < 0.01 {
        return 0.0;
    }
    6.5 * wave(far + 6.0, 13.0)
}

fn tipped(death_time: f32) -> f32 {
    let part = (death_time - 1.0).max(0.0) / 20.0 * 1.6;
    part.sqrt().min(1.0) * 90.0
}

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

const SCREEN_BOX: [f32; 4] = [-1.4, 8.0, 38.6, 88.0];

const SCREEN_SIZE: f32 = 50.0;

const SCREEN_DOWN: f32 = -0.094;

const SCREEN_TURN: f32 = -30.0;

thread_local! {

    static SCREEN_HEAD: Cell<Option<[f32; 2]>> = const { Cell::new(None) };
}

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

    let _ = draw.entity(&GuiEntity::existing(golem), view);
    SCREEN_HEAD.set(None);
}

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

        self.stand(draw, living, -tipped(living.death_time) - sway(walk));
        let drawn = self.draw_model(draw, &look, &pose, tint);
        let cracks = *lock(&CRACKS);
        if let Some(step) = look.cracks
            && let Cracks::Made(kinds) = cracks
        {
            for piece in bare_pieces(&MODELS) {
                draw_cracks(draw, &pose.put(piece), kinds[usize::from(step)]);
            }
        }
        if !dying && let Some(load) = lock(&LOADS).get(&entity.id) {
            draw.push();
            draw.scale([LOAD_SCALE; 3]);
            draw.translate([0.0, LOAD_DOWN, 0.0]);
            render_extras::draw(draw, &load.stack, load.hold, entity.id as i32);
            draw.pop();
        }
        draw.pop();
        self.result(drawn)
    }
}

impl Golem {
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
            drawn &= draw.model_part(&pose.put(&models.marker), DECORATION, color);
        }
        for piece in skin_pieces(models, self.0, &look.accessories) {
            drawn &= draw.model_part(&pose.put(piece), skin, tint);
        }
        for piece in trim_pieces(models, self.0, look.core, &look.accessories) {
            drawn &= draw.model_part(&pose.put(piece), DECORATION, tint);
        }
        drawn
    }
}

const LIFT: f32 = 0.1;

fn draw_cracks(draw: &mut dyn BlockEntityDrawContext, part: &ModelPart, kind: RenderTypeRef) {
    draw.push();
    draw.translate([part.x / 16.0, part.y / 16.0, part.z / 16.0]);
    draw.rotate_about([0.0, 0.0, 1.0], part.z_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], part.y_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], part.x_rot.to_degrees(), [0.0; 3]);
    for face in &part.polygons {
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
        assert_eq!([side(16), side(20)], [SHEET_SIZE; 2]);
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
            cracks: crack_step(0.5),
            ..Look::default()
        };
        look.begin(Motion::Heal, 77);
        assert_eq!(Look::load(&look.save()), look);
        assert_eq!(Look::load(&Compound::default()), Look::default());
    }

    fn has(pieces: &[&Piece], piece: &Piece) -> bool {
        pieces.iter().any(|drawn| std::ptr::eq(*drawn, piece))
    }

    #[test]
    fn each_core_has_its_own_crystal() {
        let models = &*MODELS;
        let bare = Accessories::from_letters("");
        for (at, core) in Core::ALL.into_iter().enumerate() {
            let pieces = trim_pieces(models, GolemKind::Wood, core, &bare);
            assert_eq!(pieces.len(), 1);
            assert!(has(&pieces, &models.crystals[at]), "{core:?}");
        }
    }

    #[test]
    fn an_advanced_golem_has_a_caged_crystal_and_no_marker() {
        let models = &*MODELS;
        let bare = Accessories::from_letters("");
        for kind in GolemKind::ALL {
            let pieces = trim_pieces(models, kind, Core::Intelligence, &bare);
            assert_eq!(has(&pieces, &models.cage), is_advanced(kind), "{kind:?}");
        }
        let red = Look {
            color: 14,
            ..Look::default()
        };
        assert_eq!(Golem(GolemKind::AdvancedClay).marker(&red), None);
        assert_eq!(Golem(GolemKind::Clay).marker(&red), Some(0xB3_312C));
        assert_eq!(Golem(GolemKind::Clay).marker(&Look::default()), None);
    }

    #[test]
    fn what_a_golem_wears_takes_the_place_of_what_it_would_cut_through() {
        let models = &*MODELS;
        let skin = |kind, letters| skin_pieces(models, kind, &Accessories::from_letters(letters));
        assert!(has(&skin(GolemKind::Straw, "G"), &models.tuft));
        assert!(!has(&skin(GolemKind::Straw, "F"), &models.tuft));
        assert!(has(&skin(GolemKind::Wood, ""), &models.twig));
        assert!(!has(&skin(GolemKind::Wood, "H"), &models.twig));
        assert!(has(&skin(GolemKind::IronGuardian, "V"), &models.pads[0]));
        assert!(!has(&skin(GolemKind::IronGuardian, "V"), &models.brow));
        assert!(!has(&skin(GolemKind::IronGuardian, "P"), &models.pads[1]));
        assert_eq!(skin(GolemKind::Clay, "").len(), bare_pieces(models).len());
    }

    #[test]
    fn every_piece_is_on_its_sheet_and_the_feet_stand_on_the_ground() {
        let models = &*MODELS;
        for kind in GolemKind::ALL {
            for core in Core::ALL {
                let worn = Accessories::from_letters("RHPV");
                let mut pieces = skin_pieces(models, kind, &Accessories::from_letters(""));
                pieces.extend(trim_pieces(models, kind, core, &worn));
                for face in pieces.iter().flat_map(|piece| &piece.part.polygons) {
                    for corner in face.vertices {
                        assert!((0.0..=1.0).contains(&corner.u), "{}", corner.u);
                        assert!((0.0..=1.0).contains(&corner.v), "{}", corner.v);
                    }
                }
            }
        }
        for leg in &models.legs {
            let corners = leg.part.polygons.iter().flat_map(|face| face.vertices);
            let lowest = corners.map(|corner| corner.pos[1]).fold(0.0, f32::max);
            let sole = (leg.part.y + lowest) * SCALE;
            assert!((sole - 24.125).abs() < 0.1, "the sole is at {sole}");
        }
    }

    #[test]
    fn accessories_are_drawn_one_of_each_pair() {
        let count = |letters| worn_pieces(&MODELS, &Accessories::from_letters(letters)).len();
        assert_eq!(count(""), 0);
        assert_eq!(count("F"), 1);
        assert_eq!(count("H"), 1);
        assert_eq!(count("P"), 3);
        assert_eq!(count("HGB"), 3);
        assert_eq!(count("RHPV"), 6);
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
