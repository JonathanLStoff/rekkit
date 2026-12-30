use crate::glue::entities::must_set;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

pub const ANGRY: &str = "thaumrust_3:angry_zombie";
pub const GIANT: &str = "thaumrust_3:giant_angry_zombie";

const ATTACK: &str = "minecraft:attack_damage";

const WEAPON: &str = "minecraft:base_attack_damage";

const SMITE: &str = "minecraft:smite";
const SMITE_A_LEVEL: f32 = 2.5;

const CRITICAL: f32 = 1.5;
const HAIR: f32 = 1.0e-3;

const CALM: f32 = 1.0;
const FURIOUS: f32 = 2.0;
const ANGER_A_HIT: f32 = 0.1;
const ANGER_LOST_A_TICK: f32 = 0.002;

const GIANT_SIZE: f32 = 1.2;
const LEAP: f32 = 0.4;

const VILLAGER_CHANCE: f32 = 0.05;

const FLUX_STRENGTH_TICKS: i32 = 32_000;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.entity_part(ANGRY, Angry);
    r.entity_part(GIANT, Angry);
}

fn ours(kind: &str) -> bool {
    kind == ANGRY || kind == GIANT
}

static ANGER: AttachmentType<f32> = AttachmentType {
    namespace: "thaumrust_3",
    name: "giant_zombie_anger",
    default: || CALM,
    codec: Some(AttachmentCodec {
        encode: |anger| Ok([("anger".into(), Tag::Float(anger.to_bits()))].into()),
        decode: |nbt| match nbt.get(&"anger".into()) {
            Some(Tag::Float(anger)) => Ok(f32::from_bits(*anger).clamp(CALM, FURIOUS)),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: true,
};

static VILLAGER: AttachmentType<bool> = AttachmentType {
    namespace: "thaumrust_3",
    name: "brainy_zombie_villager",
    default: || false,
    codec: Some(AttachmentCodec {
        encode: |villager| Ok([("villager".into(), Tag::Byte(i8::from(*villager)))].into()),
        decode: |nbt| match nbt.get(&"villager".into()) {
            Some(Tag::Byte(villager)) => Ok(*villager != 0),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: true,
};

static HITS: Mutex<BTreeMap<u32, u32>> = Mutex::new(BTreeMap::new());

fn hits() -> std::sync::MutexGuard<'static, BTreeMap<u32, u32>> {
    HITS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn gone(event: &EntityLeaveLevelEvent<'_>) {
    forget(event.kind, event.entity);
}

fn forget(kind: &str, entity: u32) {
    if kind == GIANT {
        hits().remove(&entity);
    }
}

pub fn stopped() {
    hits().clear();
}

fn next_anger(anger: f32, hits: u32) -> f32 {
    let anger = (anger + ANGER_A_HIT * hits as f32).min(FURIOUS);
    if anger > CALM {
        (anger - ANGER_LOST_A_TICK).max(CALM)
    } else {
        CALM
    }
}

fn giant_scale(anger: f32) -> f32 {
    GIANT_SIZE + anger
}

fn giant_damage(anger: f32, weapon: f32) -> f32 {
    let bare = (8.0 + (anger - CALM) * 5.0).trunc();
    (bare + weapon * anger).trunc()
}

fn giant_base(anger: f32, weapon: f32) -> f64 {
    f64::from(giant_damage(anger, weapon) - weapon)
}

fn giant_size(calm: [f32; 3], anger: f32) -> [f32; 3] {
    calm.map(|side| side * giant_scale(anger) / giant_scale(CALM))
}

fn anger_of(host: &dyn Host, entity: EntityRef) -> f32 {
    let known = host.query(&ANGER).ok();
    let anger = known.and_then(|all| all.get(AttachmentHolder::Entity(entity)).ok().flatten());
    anger.unwrap_or(CALM)
}

pub fn size(host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
    let kind = event.entity.kind(host);
    if kind.is_some_and(|kind| kind.id(host) == GIANT) {
        *event.size = giant_size(*event.size, anger_of(host, event.entity));
    }
}

const REINFORCEMENTS: &str = "minecraft:spawn_reinforcements";

const MODERN_BONUSES: [(&str, &str); 5] = [
    (REINFORCEMENTS, "minecraft:leader_zombie_bonus"),
    ("minecraft:max_health", "minecraft:leader_zombie_bonus"),
    ("minecraft:follow_range", "minecraft:random_spawn_bonus"),
    (
        "minecraft:follow_range",
        "minecraft:zombie_random_spawn_bonus",
    ),
    (
        "minecraft:knockback_resistance",
        "minecraft:random_spawn_bonus",
    ),
];

trait Vitals {
    fn remove_modifier(&mut self, attribute: &str, id: &str);
    fn set_base(&mut self, attribute: &str, base: f64);
    fn health(&self) -> Option<f32>;
    fn max_health(&self) -> Option<f32>;
    fn set_health(&mut self, health: f32);
}

struct Joined<'a>(&'a mut dyn ServerHost, LivingRef);

impl Vitals for Joined<'_> {
    fn remove_modifier(&mut self, attribute: &str, id: &str) {
        if let Ok(id) = Identifier::parse(id) {
            self.1.remove_attribute_modifier(self.0, attribute, &id);
        }
    }

    fn set_base(&mut self, attribute: &str, base: f64) {
        if must_set(self.1.attribute_base(self.0, attribute), base) {
            self.1.set_attribute_base(self.0, attribute, base);
        }
    }

    fn health(&self) -> Option<f32> {
        self.1.health(self.0)
    }

    fn max_health(&self) -> Option<f32> {
        self.1.max_health(self.0)
    }

    fn set_health(&mut self, health: f32) {
        self.1.set_health(self.0, health);
    }
}

fn make_plain(body: &mut impl Vitals) {
    let before = body.health();
    for (attribute, id) in MODERN_BONUSES {
        body.remove_modifier(attribute, id);
    }
    body.set_base(REINFORCEMENTS, 0.0);
    if let (Some(health), Some(max)) = (before, body.max_health())
        && health > max
    {
        body.set_health(max);
    }
}

struct Angry;

#[mod_api::horizon_part]
impl EntityPart for Angry {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        choose_skin(host, entity);
        if event.kind == GIANT {
            rage(host, entity);
        }
    }
}

fn choose_skin(host: &mut dyn ServerHost, entity: EntityRef) {
    let holder = Holder::Entity(entity.id());
    if !matches!(VILLAGER.get_existing(host, holder), Ok(None)) {
        return;
    }
    let draw = entity
        .level(host)
        .and_then(|level| level.with_random(host, |random| random.next_float()));
    let villager = draw.is_some_and(|draw| draw < VILLAGER_CHANCE);
    let _ = VILLAGER.set(host, holder, villager);
}

fn rage(host: &mut dyn ServerHost, entity: EntityRef) {
    let holder = Holder::Entity(entity.id());
    let hits = hits().remove(&entity.id()).unwrap_or(0);
    let before = ANGER.get_existing(host, holder);
    let before = before.ok().flatten().unwrap_or(CALM);
    let anger = next_anger(before, hits);
    if anger != before {
        let _ = ANGER.set(host, holder, anger);
        entity.refresh_dimensions(host);
    }
    let Some(living) = host.living(entity) else {
        return;
    };
    let modifiers = living.attribute_modifiers(host, ATTACK).unwrap_or_default();
    let weapon = modifiers.iter().find(|m| m.id.to_string() == WEAPON);
    let weapon = weapon.map_or(0.0, |modifier| modifier.amount as f32);
    let base = giant_base(anger, weapon);
    if must_set(living.attribute_base(host, ATTACK), base) {
        living.set_attribute_base(host, ATTACK, base);
    }
}

pub fn hurt(level: &dyn LevelRandomHost, event: &mut LivingIncomingDamageEvent<'_>) {
    if !ours(event.kind) {
        return;
    }
    if event.kind == GIANT {
        *hits().entry(event.entity as u32).or_default() += 1;
    }
    let blow = event.source.causing > 0
        && event.source.causing == event.source.direct
        && is_blow(event.source.damage_type);
    let Some(weapon) = event.weapon.filter(|_| blow) else {
        return;
    };
    let enchantments = weapon.enchantments();
    let Some((_, smite)) = enchantments.iter().find(|(id, _)| id == SMITE) else {
        return;
    };
    let attacker = level.hit().and_then(|hit| hit.causing());
    let full = attacker.and_then(|attacker| attacker.attribute_value(ATTACK));
    let amount = event.container.new_damage();
    let extra = smite_extra(amount, full.map(|full| full as f32), *smite);
    event.container.set_new_damage(amount + extra);
}

fn is_blow(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:player_attack" | "minecraft:mob_attack" | "minecraft:mob_attack_no_aggro"
    )
}

fn smite_extra(amount: f32, full: Option<f32>, level: u32) -> f32 {
    let extra = SMITE_A_LEVEL * level as f32;
    let full = full.filter(|full| *full > 0.0).unwrap_or(amount);
    let counted = amount > full * CRITICAL + HAIR || (amount - full - extra).abs() < HAIR;
    if amount <= 0.0 || counted {
        return 0.0;
    }

    let strength = ((amount / full - 0.2) / 0.8).clamp(0.0, 1.0).sqrt();
    extra * strength
}

pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if !ours(event.kind) {
        return;
    }
    hits().remove(&event.entity);
    let Some(entity) = host.entity(event.entity) else {
        return;
    };

    if let Some(living) = host.living(entity) {
        make_plain(&mut Joined(host, living));
    }
    let holder = Holder::Entity(entity.id());
    if event.kind == GIANT && !matches!(ANGER.get_existing(host, holder), Ok(None)) {
        let _ = ANGER.set(host, holder, CALM);
        entity.refresh_dimensions(host);
    }
    let Some(mob) = host.mob(entity) else {
        return;
    };
    for goal in ["hurt_by_target", "nearest_target"] {
        mob.remove_target_goal(host, goal);
    }
    let hunt = |prey, must_see| GoalSpec::NearestTarget {
        prey,
        must_see,
        must_reach: false,

        interval: 0,
    };
    let villagers = MobFilter::Species(vec!["minecraft:villager".into()]);
    mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: false });
    mob.add_target_goal(host, 2, &hunt(MobFilter::Player, true));
    mob.add_target_goal(host, 2, &hunt(villagers, false));
    if event.kind == GIANT {
        mob.add_goal(host, 1, &GoalSpec::LeapAtTarget { yd: LEAP });
    }
}

pub fn stays(event: &LivingConversionPreEvent<'_>) -> bool {
    ours(event.kind)
}

pub fn finalize(event: &mut FinalizeSpawnEvent<'_>) -> bool {
    if !ours(event.kind) {
        return false;
    }
    *event.group = Some(SpawnGroup::Zombie {
        baby: false,
        jockey: false,
        tried_camel: None,
    });
    event.reason == SpawnReason::Event
}

pub fn may_spawn(host: &dyn Host, event: &mut MobSpawnPlacementCheckEvent<'_>) {
    if ours(event.kind) && !welcome(host, event.level, [event.pos.x, event.pos.y, event.pos.z]) {
        *event.result = SpawnCheck::Fail;
    }
}

fn welcome(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level.biome_at(host, pos).is_some_and(|biome| {
        biome != "minecraft:mushroom_fields"
            && level.biome_in_tag(host, &biome, "minecraft:is_nether") != Some(true)
    })
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

fn dark_enough(sky: i32, light: i32, sky_draw: i32, draw: i32) -> bool {
    sky <= sky_draw && light <= draw
}

pub fn spawn_giant(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    spawn(host, level, GIANT, at, giant_scale(CALM)).is_some()
}

pub fn spawn_angry(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    let mut at = at;
    while at[1] > 10.0 && is_air(host, level, cell([at[0], at[1] - 2.0, at[2]])) {
        at[1] -= 1.0;
    }
    let Some(entity) = spawn(host, level, ANGRY, at, 1.0) else {
        return false;
    };
    if let (Some(living), Some(strength)) =
        (host.living(entity), host.effect_key("minecraft:strength"))
    {
        let effect = ActiveEffect::new(strength, FLUX_STRENGTH_TICKS, 0, false, true, true);
        living.add_effect(host, &effect);
    }
    true
}

fn is_air(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let block = level.block(host, pos).map(|block| block.id(host));
    let airs = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
    block.is_some_and(|id| airs.contains(&id.as_str()))
}

fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: &str,
    at: [f64; 3],
    size: f32,
) -> Option<EntityRef> {
    let pos = cell(at);
    if !level.is_loaded(host, pos)
        || level.difficulty(host) == Some("peaceful")
        || !welcome(host, level, pos)
    {
        return None;
    }
    let sky = level.brightness(host, LightLayer::Sky, pos)?;
    let lamp = level.brightness(host, LightLayer::Block, pos)?;
    let light = lamp.max(sky - level.get_sky_darken(host).unwrap_or(0));
    let (sky_draw, draw) = level.with_random(host, |random| {
        Some((
            random.next_int_bound(32).ok()?,
            random.next_int_bound(8).ok()?,
        ))
    })??;
    let (half, tall) = (0.3 * f64::from(size), 1.8 * f64::from(size));
    let [x, y, z] = at;
    let room = [x - half, y, z - half, x + half, y + tall, z + half];
    if !dark_enough(sky, light, sky_draw, draw)
        || level.has_collisions(host, room) != Some(false)
        || !super::is_dry(host, level, room)
    {
        return None;
    }
    let entity = level.spawn_mob(host, kind, at, SpawnReason::Event)?;

    let _ = VILLAGER.set(host, Holder::Entity(entity.id()), false);
    Some(entity)
}

const SKIN: &str = "thaumrust_3:entity/bzombie";
const VILLAGER_SKIN: &str = "thaumrust_3:entity/bzombievil";

const WAS_VILLAGER: &str = "thaumrust_3:villager";

const HOW_ANGRY: &str = "thaumrust_3:anger";

const HURT: u32 = 0xFF_B3B3;

const LIMBS: [HumanoidPart; 6] = [
    HumanoidPart::Head,
    HumanoidPart::Body,
    HumanoidPart::RightArm,
    HumanoidPart::LeftArm,
    HumanoidPart::RightLeg,
    HumanoidPart::LeftLeg,
];

pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    for kind in [ANGRY, GIANT] {
        event.modifiers.register(kind.into(), Arc::new(Origin));
    }
}

struct Origin;

impl EntityRenderStateModifier for Origin {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let villagers = host.query(&VILLAGER);
        let villagers = villagers.map_err(|error| format!("{error:?}"))?;
        if let Ok(Some(true)) = villagers.get(AttachmentHolder::Entity(entity)) {
            values.set(WAS_VILLAGER, Tag::Byte(1));
        }
        values.set(HOW_ANGRY, Tag::Float(anger_of(host, entity).to_bits()));
        Ok(())
    }
}

pub fn hide_body(event: &mut RenderLivingPreEvent<'_>) {
    if ours(event.entity.kind) {
        for limb in LIMBS {
            event.hidden.hide(limb);
        }
    }
}

pub fn hide_gear(event: &mut RenderWornEquipmentEvent<'_>) {
    use EquipmentRenderSlot as Slot;
    if event.entity.kind == GIANT {
        for slot in [
            Slot::Head,
            Slot::Chest,
            Slot::Legs,
            Slot::Feet,
            Slot::MainHand,
            Slot::OffHand,
        ] {
            event.equipment.hide(slot, EquipmentRenderPart::Base);
        }
    }
}

pub fn layers(event: &mut RegisterEntityLayersEvent<'_>) {
    for (kind, giant) in [(ANGRY, false), (GIANT, true)] {
        let target = LayerTarget::Entity(kind.into());

        let _ = event.layers.add(target, Arc::new(Body { giant }));
    }
}

struct Body {
    giant: bool,
}

fn drawn_size(anger: Option<&Tag>) -> f32 {
    match anger {
        Some(Tag::Float(anger)) => f32::from_bits(*anger),
        _ => CALM,
    }
}

impl EntityRenderLayer for Body {
    fn submit(
        &self,
        entity: &EntityRenderState,
        parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let (Some(parts), Some(living)) = (parts, &entity.living) else {
            return Ok(());
        };
        let villager = entity.values.get(WAS_VILLAGER).is_some();

        let mut body = tree(villager && !self.giant).clone();
        for limb in LIMBS {
            let turned = parts.get(limb).map(|part| part.pose);
            if let (Some(turned), Some(part)) = (turned, body.get_child_mut(limb.model_name())) {
                part.load_pose(pose(limb, turned, living.is_baby));
            }
        }
        let skin = if villager { VILLAGER_SKIN } else { SKIN };
        let tint = if living.has_red_overlay {
            HURT
        } else {
            0xFF_FFFF
        };
        draw.push();
        if self.giant {
            draw.scale([drawn_size(entity.values.get(HOW_ANGRY)); 3]);
        }
        draw.model_frame();
        let drawn = draw.model_part(&body, skin, tint);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err(format!("no skin {skin}"))
        }
    }
}

fn joint(limb: HumanoidPart) -> [f32; 3] {
    match limb {
        HumanoidPart::RightArm => [-5.0, 2.0, 0.0],
        HumanoidPart::LeftArm => [5.0, 2.0, 0.0],
        HumanoidPart::RightLeg => [-2.0, 12.0, 0.0],
        HumanoidPart::LeftLeg => [2.0, 12.0, 0.0],
        _ => [0.0; 3],
    }
}

fn pose(limb: HumanoidPart, turned: PartPose, baby: bool) -> PartPose {
    let (size, down) = match (baby, limb) {
        (false, _) => (1.0, 0.0),
        (true, HumanoidPart::Head) => (0.75, 16.0),
        (true, _) => (0.5, 24.0),
    };
    let [x, y, z] = joint(limb);
    PartPose::offset_and_rotation(
        x * size,
        (y + down) * size,
        z * size,
        turned.x_rot,
        turned.y_rot,
        turned.z_rot,
    )
    .with_scale(size)
}

fn tree(villager: bool) -> &'static ModelPart {
    static TREES: [OnceLock<ModelPart>; 2] = [OnceLock::new(), OnceLock::new()];
    TREES[usize::from(villager)].get_or_init(|| build(villager))
}

fn build(villager: bool) -> ModelPart {
    let cubes = CubeListBuilder::create;
    let limb = [4.0, 12.0, 4.0];
    let head = if villager {
        cubes()
            .tex_offs(0, 32)
            .add_box([-4.0, -10.0, -4.0], [8.0, 10.0, 8.0])
            .tex_offs(24, 32)
            .add_box([-1.0, -3.0, -6.0], [2.0, 4.0, 2.0])
    } else {
        cubes()
            .tex_offs(0, 0)
            .add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0])
    };
    let hat = CubeDeformation::NONE.extend(0.5);
    let head = head
        .tex_offs(32, 0)
        .add_box_with([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], hat);
    let shapes = [
        head,
        cubes()
            .tex_offs(16, 16)
            .add_box([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]),
        cubes().tex_offs(40, 16).add_box([-3.0, -2.0, -2.0], limb),
        cubes()
            .tex_offs(40, 16)
            .mirror()
            .add_box([-1.0, -2.0, -2.0], limb),
        cubes().tex_offs(0, 16).add_box([-2.0, 0.0, -2.0], limb),
        cubes()
            .tex_offs(0, 16)
            .mirror()
            .add_box([-2.0, 0.0, -2.0], limb),
    ];
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for (limb, shape) in LIMBS.into_iter().zip(shapes) {
        let at = pose(limb, PartPose::ZERO, false);
        mesh.add_or_replace_child(root, limb.model_name(), shape, at);
    }
    LayerDefinition::create(mesh, 64, 64).bake_root()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Finished {
        modifiers: Vec<(String, String)>,
        bases: BTreeMap<String, f64>,
        health: f32,
    }

    impl Finished {
        fn leader(health: f32) -> Self {
            let bonuses = MODERN_BONUSES.into_iter();
            let all = bonuses.chain([(ATTACK, WEAPON)]);
            Self {
                modifiers: all.map(|(a, id)| (a.into(), id.into())).collect(),
                bases: [(REINFORCEMENTS.into(), 0.09)].into(),
                health,
            }
        }
    }

    impl Vitals for Finished {
        fn remove_modifier(&mut self, attribute: &str, id: &str) {
            self.modifiers.retain(|(a, i)| a != attribute || i != id);
        }

        fn set_base(&mut self, attribute: &str, base: f64) {
            self.bases.insert(attribute.into(), base);
        }

        fn health(&self) -> Option<f32> {
            Some(self.health)
        }

        fn max_health(&self) -> Option<f32> {
            let mut all = self.modifiers.iter();
            let leads = all.any(|(a, _)| a == "minecraft:max_health");
            Some(if leads { 100.0 } else { 25.0 })
        }

        fn set_health(&mut self, health: f32) {
            self.health = health;
        }
    }

    #[test]
    fn a_leader_becomes_a_plain_zombie_and_keeps_its_weapon() {
        let mut zombie = Finished::leader(100.0);
        make_plain(&mut zombie);
        assert_eq!(zombie.health, 25.0);
        assert_eq!(zombie.bases[REINFORCEMENTS], 0.0);
        assert_eq!(zombie.modifiers, [(ATTACK.into(), WEAPON.into())]);
    }

    #[test]
    fn a_hurt_zombie_is_not_healed_when_it_loads() {
        let mut zombie = Finished::leader(7.0);
        make_plain(&mut zombie);
        assert_eq!(zombie.health, 7.0);
    }

    #[test]
    fn the_hits_of_a_giant_that_is_gone_are_forgotten() {
        let (gone, stays) = (4_000_000_001, 4_000_000_002);
        hits().extend([(gone, 1), (stays, 2)]);
        forget(GIANT, gone);
        assert!(!hits().contains_key(&gone));
        assert!(hits().contains_key(&stays));
        stopped();
        assert!(hits().is_empty());
    }

    #[test]
    fn anger_rises_a_tenth_a_hit_up_to_two() {
        assert!((next_anger(CALM, 1) - 1.098).abs() < 1e-5);
        assert!((next_anger(1.95, 3) - 1.998).abs() < 1e-5);
        assert_eq!(next_anger(CALM, 0), CALM);
    }

    #[test]
    fn smite_adds_two_and_a_half_a_level_and_less_with_a_tired_arm() {
        assert_eq!(smite_extra(6.0, Some(6.0), 5), 12.5);
        assert_eq!(smite_extra(9.0, Some(6.0), 5), 12.5);
        assert_eq!(smite_extra(6.0, None, 1), 2.5);

        assert!((smite_extra(2.4, Some(6.0), 5) - 6.25).abs() < 1e-4);
        assert_eq!(smite_extra(0.0, Some(6.0), 5), 0.0);
    }

    #[test]
    fn smite_the_engine_counted_is_not_added_again() {
        assert_eq!(smite_extra(18.5, Some(6.0), 5), 0.0);
        assert_eq!(smite_extra(21.5, Some(6.0), 5), 0.0);
        assert_eq!(smite_extra(8.5, Some(6.0), 1), 0.0);
    }

    #[test]
    fn smite_needs_a_blow_with_the_weapon() {
        assert!(is_blow("minecraft:player_attack") && is_blow("minecraft:mob_attack"));
        for kind in ["arrow", "thorns", "magic", "mace_smash"] {
            assert!(!is_blow(&format!("minecraft:{kind}")));
        }
    }

    #[test]
    fn full_anger_is_gone_in_500_ticks_and_never_falls_below_calm() {
        let after = |ticks| (0..ticks).fold(FURIOUS, |anger, _| next_anger(anger, 0));
        assert!(after(490) > CALM);
        assert_eq!(after(502), CALM);
        assert_eq!(after(2000), CALM);
    }

    #[test]
    fn the_contracts_fourteen_hits_make_it_taller_than_4_6_blocks() {
        let mut anger = CALM;
        for _ in 0..14 {
            anger = next_anger(anger, 1);
            anger = (0..10).fold(anger, |anger, _| next_anger(anger, 0));
        }
        let tall = 1.8 * giant_scale(anger);
        assert!(tall > 4.6 && tall < 6.0, "{tall}");
        assert!((1.8 * giant_scale(CALM) - 3.96).abs() < 1e-5);
        assert_eq!(giant_damage(anger, 0.0), 12.0);
    }

    #[test]
    fn a_giant_whose_attributes_cannot_be_read_still_gets_them() {
        assert_eq!(giant_base(FURIOUS, 0.0), 13.0);
        assert!(must_set(None, giant_base(FURIOUS, 0.0)));

        assert_eq!(giant_base(CALM, 4.0), 8.0);
        assert_eq!(giant_base(FURIOUS, 4.0), 17.0);
    }

    #[test]
    fn the_giant_hits_for_whole_points_and_its_weapon_grows_with_it() {
        assert_eq!(giant_damage(CALM, 0.0), 8.0);
        assert_eq!(giant_damage(1.19, 0.0), 8.0);
        assert_eq!(giant_damage(1.5, 0.0), 10.0);
        assert_eq!(giant_damage(FURIOUS, 0.0), 13.0);
        assert_eq!(giant_damage(CALM, 5.0), 13.0);
        assert_eq!(giant_damage(1.5, 5.0), 17.0);
    }

    #[test]
    fn the_giant_is_drawn_by_its_anger_alone() {
        assert_eq!(drawn_size(Some(&Tag::Float(1.5_f32.to_bits()))), 1.5);
        assert_eq!(drawn_size(None), CALM);
    }

    fn entity_type() -> ::serde_json::Value {
        let file = include_str!(
            "../../../../../content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json"
        );
        ::serde_json::from_str(file).unwrap()
    }

    #[test]
    fn the_giant_is_3_96_blocks_tall_and_5_76_when_furious() {
        let file = entity_type();
        let side = |name: &str| file[name].as_f64().unwrap() as f32;
        let calm = [side("width"), side("height"), side("height") * 0.85];
        for (anger, tall) in [(CALM, 3.96), (1.5, 4.86), (FURIOUS, 5.76)] {
            let java = [tall / 3.0, tall, tall * 0.85];
            for (ours, java) in giant_size(calm, anger).into_iter().zip(java) {
                assert!((ours - java).abs() < 1e-4, "{ours} is not {java}");
            }
        }

        assert!(file["attributes"].get("minecraft:scale").is_none());
    }

    #[test]
    fn the_giants_shadow_is_half_a_block_wide_from_its_middle() {
        assert_eq!(entity_type()["shadow_radius"].as_f64(), Some(0.5));
    }

    #[test]
    fn a_monster_needs_the_dark() {
        assert!(dark_enough(0, 0, 0, 0));
        assert!(dark_enough(15, 4, 15, 4));
        assert!(!dark_enough(15, 4, 14, 7));
        assert!(!dark_enough(0, 8, 31, 7));
    }

    #[test]
    fn the_anger_reaches_the_client() {
        assert!(ANGER.sync);
        assert_eq!((ANGER.default)(), CALM);
        let codec = ANGER.codec.as_ref().unwrap();
        for anger in [CALM, 1.098, FURIOUS] {
            let sent = (codec.encode)(&anger).unwrap();
            assert_eq!((codec.decode)(&sent).ok(), Some(anger));
        }
        assert!((codec.decode)(&Compound::new()).is_err());
    }

    #[test]
    fn the_saved_skin_reads_back() {
        let codec = VILLAGER.codec.as_ref().unwrap();
        for villager in [false, true] {
            let saved = (codec.encode)(&villager).unwrap();
            assert_eq!((codec.decode)(&saved).ok(), Some(villager));
        }
    }

    #[test]
    fn a_baby_stands_on_the_ground_with_its_head_on_its_body() {
        let foot = |baby| {
            let leg = pose(HumanoidPart::LeftLeg, PartPose::ZERO, baby);
            leg.y + 12.0 * leg.y_scale
        };
        assert_eq!((foot(false), foot(true)), (24.0, 24.0));
        let head = pose(HumanoidPart::Head, PartPose::ZERO, true);
        let body = pose(HumanoidPart::Body, PartPose::ZERO, true);
        assert_eq!((head.y, body.y), (12.0, 12.0));
    }

    #[test]
    fn both_models_have_every_limb() {
        for villager in [false, true] {
            let body = tree(villager);
            assert!(
                LIMBS
                    .iter()
                    .all(|l| body.get_child(l.model_name()).is_some())
            );
        }
    }
}
