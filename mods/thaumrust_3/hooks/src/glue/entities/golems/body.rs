use super::render;
use crate::glue::aura;
use crate::glue::entities::voice;
use mod_api::*;
use rekkit_core::grid::BlockPos;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, bridge};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use tc::golems::state::{
    Accessories, Accessory, COOKIE_HEALTH, Core, GolemKind, GolemState, REGEN_HEALTH, REGEN_VIS,
    TELEPORT_DISTANCE_SQ, TallowJob, TargetSwitch, Targets, cookie_speed_ticks,
};

const MOD: &str = "thaumrust_3:";
const COOKIE: &str = "minecraft:cookie";
const SPEED: &str = "minecraft:speed";

const CASTING_WANDS: [&str; 3] = [
    "thaumrust_3:wand_of_the_apprentice",
    "thaumrust_3:wand_of_the_adept",
    "thaumrust_3:wand_of_the_thaumaturge",
];

const LOOK_AT_KEYS: u32 = 4;

const STUCK: [f64; 2] = [0.16, 0.05];

static HEART: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    HEART.get_or_init(|| r.particle_key("minecraft:heart"));
    for kind in GolemKind::ALL {
        r.entity_part(&entity_id(kind), Body(kind));
    }
}

pub fn entity_id(kind: GolemKind) -> String {
    format!("{MOD}{}", kind.entity_name())
}

pub fn kind_of(entity_kind: &str) -> Option<GolemKind> {
    GolemKind::from_entity_name(entity_kind.strip_prefix(MOD)?)
}

static STATE: AttachmentType<Option<GolemState>> = AttachmentType {
    namespace: "thaumrust_3",
    name: "golem",
    default: || None,
    codec: Some(AttachmentCodec {
        encode: |state| encode(state.as_ref()),
        decode,
    }),
    copy_on_death: false,
    sync: true,
};

fn encode(state: Option<&GolemState>) -> Result<Compound, AttachmentError> {
    let Some(state) = state else {
        return Ok(Compound::default());
    };
    let text = state.encode().into_bytes();
    Ok([
        ("kind".into(), Tag::String(state.kind.entity_name().into())),
        ("state".into(), Tag::ByteArray(text)),
    ]
    .into())
}

fn decode(saved: &Compound) -> Result<Option<GolemState>, AttachmentError> {
    let kind = match saved.get(&"kind".into()) {
        None => return Ok(None),
        Some(kind) => text(kind).and_then(|name| GolemKind::from_entity_name(&name)),
    };
    let (Some(kind), Some(Tag::ByteArray(bytes))) = (kind, saved.get(&"state".into())) else {
        return Err(AttachmentError::Decode);
    };
    let state = std::str::from_utf8(bytes).map_err(|_| AttachmentError::Decode)?;
    let state = GolemState::decode(kind, state).map_err(|error| {
        log::error!("a golem's saved state cannot be read: {error:?}");
        AttachmentError::Decode
    })?;
    Ok(Some(state))
}

#[derive(Default)]
struct Moment {
    regen: u32,
    age: u32,
    hit: bool,

    keys: Option<Compound>,
}

static MOMENTS: Mutex<BTreeMap<u32, Moment>> = Mutex::new(BTreeMap::new());

fn moments() -> MutexGuard<'static, BTreeMap<u32, Moment>> {
    MOMENTS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn state(host: &mut dyn ServerHost, entity: EntityRef) -> Option<GolemState> {
    let held = STATE.get_existing(host, Holder::Entity(entity.id()));
    held.ok().flatten().flatten()
}

pub fn update<R>(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    change: impl FnOnce(&mut GolemState) -> R,
) -> Option<R> {
    let before = state(host, entity)?;
    let mut after = before.clone();
    let answer = change(&mut after);
    if after != before {
        save(host, entity, &after);
    }
    Some(answer)
}

fn save(host: &mut dyn ServerHost, entity: EntityRef, state: &GolemState) {
    if let Err(error) = STATE.set(host, Holder::Entity(entity.id()), Some(state.clone())) {
        log::error!("a golem's state was not saved: {error:?}");
        return;
    }

    if cfg!(test) {
        return;
    }
    show_keys(host, entity, state);
    set_attributes(host, entity, state);
}

fn set_attributes(host: &mut dyn ServerHost, entity: EntityRef, state: &GolemState) {
    let Some(living) = host.living(entity) else {
        return;
    };
    let mut values = vec![
        ("minecraft:max_health", f64::from(state.max_health())),
        ("minecraft:movement_speed", f64::from(state.speed())),
        ("minecraft:armor", f64::from(state.armor())),
    ];
    if state.kind.is_guardian() {
        values.push(("minecraft:attack_damage", f64::from(state.melee_damage())));
    }
    for (attribute, value) in values {
        let now = living.attribute_base(host, attribute);
        if crate::glue::entities::must_set(now, value) {
            living.set_attribute_base(host, attribute, value);
        }
    }
}

const KEYS: [&str; 11] = [
    "HomeX",
    "HomeY",
    "HomeZ",
    "HomeFacing",
    "Color",
    "GolemType",
    "Decoration",
    "ItemCarried",
    "Owner",
    "toggle",
    "Targets",
];

fn text(tag: &Tag) -> Option<String> {
    match tag {
        Tag::String(text) => Some(String::from_utf16_lossy(&text.0)),
        _ => None,
    }
}

fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Byte(n) => Some((*n).into()),
        Tag::Short(n) => Some((*n).into()),
        Tag::Int(n) => Some(*n),
        Tag::Long(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

fn plain_keys(state: &GolemState) -> Compound {
    let mut keys: Compound = [
        ("HomeX".into(), Tag::Int(state.home.0)),
        ("HomeY".into(), Tag::Int(state.home.1)),
        ("HomeZ".into(), Tag::Int(state.home.2)),
        ("HomeFacing".into(), Tag::Int(state.home_facing as i32)),
        ("Color".into(), Tag::Short(state.color.into())),
        ("GolemType".into(), Tag::Short(state.core as i16)),
        (
            "Decoration".into(),
            Tag::String(state.accessories.letters().as_str().into()),
        ),
        ("Owner".into(), Tag::String(state.owner.as_str().into())),
    ]
    .into();
    if state.kind.has_toggle() {
        keys.insert("toggle".into(), Tag::Byte(state.toggle.into()));
    }
    if state.kind.has_slot_colors() {
        let colors = (0..6).map(|slot| state.slot_color(slot).cast_unsigned());
        keys.insert("colors".into(), Tag::ByteArray(colors.collect()));
    }
    if state.kind.is_guardian() {
        let targets = i32::from(kept_targets(state).bits());
        keys.insert("Targets".into(), Tag::Int(targets));
    }
    if state.kind == GolemKind::Tallow {
        let job = Tag::Short(state.tallow_job as i16);
        keys.insert("TallowType".into(), job);
    }
    keys
}

fn kept_targets(state: &GolemState) -> Targets {
    let mut smart = state.clone();
    smart.core = Core::Intelligence;
    smart.targets()
}

fn show_keys(host: &mut dyn ServerHost, entity: EntityRef, state: &GolemState) {
    let mut keys = plain_keys(state);
    let carried = state.carried.as_ref();
    let carried = carried.and_then(|stack| stack_nbt(host, entity, stack));

    let carried = Tag::Compound(carried.unwrap_or_default());
    keys.insert("ItemCarried".into(), carried);
    let mut watched = Vec::new();
    for (slot, stack) in state.filter().iter().enumerate() {
        let nbt = stack.as_ref().and_then(|s| stack_nbt(host, entity, s));
        if let Some(mut nbt) = nbt {
            nbt.insert("Slot".into(), Tag::Byte(slot as i8));
            watched.push(Tag::Compound(nbt));
        }
    }
    keys.insert("Watched".into(), Tag::List(watched));
    entity.merge_nbt(host, keys);
    let seen = shown_keys(host, entity);
    moments().entry(entity.id()).or_default().keys = seen;
}

fn shown_keys(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Compound> {
    let all = entity.nbt(host)?;
    let mut keys = Compound::default();
    for key in KEYS {
        if let Some(value) = all.get(&key.into()) {
            keys.insert(key.into(), value.clone());
        }
    }
    Some(keys)
}

fn take_over(state: &mut GolemState, before: &Compound, now: &Compound) {
    for key in KEYS {
        let value = now.get(&key.into());
        let Some(value) = value.filter(|&value| before.get(&key.into()) != Some(value)) else {
            continue;
        };
        if let Some(text) = text(value) {
            match key {
                "Decoration" => state.accessories = Accessories::from_letters(&text),
                "Owner" => state.owner = text,
                _ => {}
            }
        }
        let Some(n) = number(value) else { continue };
        match key {
            "HomeX" => state.home.0 = n,
            "HomeY" => state.home.1 = n,
            "HomeZ" => state.home.2 = n,
            "HomeFacing" => {
                let side = usize::try_from(n).ok().and_then(|n| Side::ALL.get(n));
                state.home_facing = side.copied().unwrap_or(state.home_facing);
            }
            "Color" => state.color = n.clamp(-1, 15) as i8,
            "GolemType" => state.core = Core::from_number(i16::try_from(n).unwrap_or(0)),
            "toggle" => state.toggle = n != 0 && state.kind.has_toggle(),
            "Targets" => set_targets(state, Targets::from_bits(n as u8)),
            _ => {}
        }
    }
}

fn new_owner_uuid(before: &Compound, now: &Compound) -> Option<u128> {
    let key = "Owner".into();
    let value = now
        .get(&key)
        .filter(|&value| before.get(&key) != Some(value));
    let Some(Tag::IntArray(ints)) = value else {
        return None;
    };
    let ints = <[i32; 4]>::try_from(ints.as_slice()).ok()?;
    let join = |uuid: u128, int: i32| (uuid << 32) | u128::from(int.cast_unsigned());
    Some(ints.into_iter().fold(0, join))
}

fn uuid_text(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    let parts = [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ];
    parts.join("-")
}

fn set_targets(state: &mut GolemState, wanted: Targets) {
    let core = std::mem::replace(&mut state.core, Core::Intelligence);
    for switch in TargetSwitch::ALL {
        if state.targets().has(switch) != wanted.has(switch) {
            state.flip_target(switch, true);
        }
    }
    state.core = core;
}

pub fn current(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    kind: GolemKind,
) -> Option<GolemState> {
    look(host, entity, kind)
}

fn look(host: &mut dyn ServerHost, entity: EntityRef, kind: GolemKind) -> Option<GolemState> {
    let known = state(host, entity);
    let Some(now) = shown_keys(host, entity) else {
        return known;
    };
    let seen = moments().get(&entity.id()).and_then(|m| m.keys.clone());
    let (before, mut state) = match (known, seen) {
        (Some(state), Some(seen)) if seen == now => return Some(state),
        (Some(state), Some(seen)) => (seen, state),

        (Some(state), None) => {
            show_keys(host, entity, &state);
            set_attributes(host, entity, &state);
            return Some(state);
        }
        (None, _) => {
            let [x, y, z] = cell(entity.position(host)?);
            let home = BlockPos::new(x, y, z);
            let state = GolemState::new(kind, Core::Basic, home, Side::Up);
            (Compound::default(), state)
        }
    };
    take_over(&mut state, &before, &now);
    if let Some(uuid) = new_owner_uuid(&before, &now) {
        let player = host.player(uuid);
        let name = player.and_then(|player| player.entity().name(host));
        state.owner = name.unwrap_or_else(|| uuid_text(uuid));
    }
    let key = "ItemCarried".into();
    if let Some(Tag::Compound(carried)) = now.get(&key)
        && before.get(&key) != now.get(&key)
    {
        let stack = ItemStack::from_nbt(host, carried);
        state.carried = stack.and_then(|stack| core_stack(host, entity, &stack));
    }
    save(host, entity, &state);
    Some(state)
}

#[cfg(test)]
pub fn set_state(host: &mut dyn ServerHost, entity: EntityRef, state: &GolemState) {
    save(host, entity, state);
}

pub fn core_stack(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    stack: &ItemStack,
) -> Option<CoreStack> {
    let level = entity.level(host)?;
    let most = host.max_stack_size(stack.item()).unwrap_or(64);
    let stack = Game::at(host, level).stack(stack);
    Some(bridge::stack(&stack).with_max_stack(most))
}

pub fn engine_stack(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    stack: &CoreStack,
) -> Option<ItemStack> {
    let level = entity.level(host)?;
    Game::at(host, level).engine(&bridge::engine_stack(stack))
}

fn stack_nbt(host: &mut dyn ServerHost, entity: EntityRef, stack: &CoreStack) -> Option<Compound> {
    engine_stack(host, entity, stack)?.to_nbt(host)
}

struct Body(GolemKind);

#[mod_api::horizon_part]
impl EntityPart for Body {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity, self.0);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef, kind: GolemKind) {
    let (look_now, hit) = {
        let mut moments = moments();
        let moment = moments.entry(entity.id()).or_default();
        let look_now = moment.age.is_multiple_of(LOOK_AT_KEYS);
        moment.age = moment.age.wrapping_add(1);
        (look_now, std::mem::take(&mut moment.hit))
    };
    if hit {
        resume(host, entity);
    }
    let golem = if look_now {
        look(host, entity, kind)
    } else {
        state(host, entity)
    };
    let (Some(golem), Some(living)) = (golem, host.living(entity)) else {
        return;
    };
    if entity.is_alive(host) != Some(true) {
        return;
    }
    heal(host, entity, living, &golem);
    go_home(host, entity, &golem);
}

fn heals_now(wait: &mut u32, interval: u32) -> bool {
    if *wait > 0 {
        *wait -= 1;
        return false;
    }
    *wait = interval;
    true
}

fn heal(host: &mut dyn ServerHost, entity: EntityRef, living: LivingRef, golem: &GolemState) {
    let due = {
        let mut moments = moments();
        let moment = moments.entry(entity.id()).or_default();
        heals_now(&mut moment.regen, golem.regen_interval())
    };
    if !due {
        return;
    }
    let (Some(health), Some(most)) = (living.health(host), living.max_health(host)) else {
        return;
    };
    let Some(at) = entity.position(host).filter(|_| health < most) else {
        return;
    };
    if aura::draw_vis(host, at, REGEN_VIS as i32, true) {
        render::start(host, entity, render::Motion::Heal);
        living.heal(host, REGEN_HEALTH as f32);
    }
}

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

fn too_far(at: [f64; 3], home: BlockPos) -> bool {
    let away = [
        at[0] - f64::from(home.0),
        at[1] - f64::from(home.1),
        at[2] - f64::from(home.2),
    ];
    away.iter().map(|d| d * d).sum::<f64>() >= TELEPORT_DISTANCE_SQ
}

fn free_spot(
    home: BlockPos,
    has_floor: impl Fn([i32; 3]) -> bool,
    is_full: impl Fn([i32; 3]) -> bool,
) -> Option<[f64; 3]> {
    for y in [1, 0, -1] {
        for x in -1..=1 {
            for z in -1..=1 {
                let [x, y, z] = [home.0 + x, home.1 + y, home.2 + z];
                if has_floor([x, y - 1, z]) && !is_full([x, y, z]) {
                    return Some([f64::from(x) + 0.5, y.into(), f64::from(z) + 0.5]);
                }
            }
        }
    }
    None
}

fn is_stuck(host: &dyn Host, level: LevelRef, eyes: [f64; 3]) -> bool {
    let [wide, tall] = STUCK;
    (0..8).any(|corner: u8| {
        let side = |bit: u8, by: f64| if corner & bit == 0 { -by } else { by };
        let at = cell([
            eyes[0] + side(1, wide),
            eyes[1] + side(2, tall),
            eyes[2] + side(4, wide),
        ]);
        let state = level.block_state(host, at);
        state.is_some_and(|state| level.state_is_suffocating(host, state, at) == Some(true))
    })
}

fn go_home(host: &mut dyn ServerHost, entity: EntityRef, golem: &GolemState) {
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let eyes = entity.eye_position(host).unwrap_or(at);
    if !too_far(at, golem.home) && !is_stuck(host, level, eyes) {
        return;
    }
    let spot = {
        let host: &dyn Host = host;
        let floor = |pos| {
            level.block_face_sturdy(host, pos, BlockFace::Up, SupportType::Full) == Some(true)
        };
        let full = |pos| level.is_redstone_conductor(host, pos) == Some(true);
        free_spot(golem.home, floor, full)
    };
    if let Some(spot) = spot
        && entity.teleport_to(host, spot, None)
        && let Some(mob) = host.mob(entity)
    {
        mob.stop(host);
    }
}

pub fn pause(host: &mut dyn ServerHost, entity: EntityRef) {
    set_paused(host, entity, true);
}

pub fn resume(host: &mut dyn ServerHost, entity: EntityRef) {
    set_paused(host, entity, false);
}

fn set_paused(host: &mut dyn ServerHost, entity: EntityRef, paused: bool) {
    let Some(mob) = host.mob(entity) else { return };
    if mob.ai_paused(host) != Some(paused)
        && let Err(error) = mob.set_ai_paused(host, paused)
    {
        log::warn!("a golem's work was not paused or resumed: {error:?}");
    }
}

pub type OpenScreen = fn(&mut dyn ServerHost, PlayerRef, EntityRef) -> bool;

static SCREENS: [OnceLock<OpenScreen>; 7] = [const { OnceLock::new() }; 7];

pub fn set_screen(number: u8, open: OpenScreen) {
    if let Some(screen) = SCREENS.get(usize::from(number)) {
        let _ = screen.set(open);
    }
}

#[derive(Debug, PartialEq)]
enum Click {
    Fit(Accessory),
    Cookie,
    Screen(u8),
}

fn click(kind: GolemKind, held: Option<&str>) -> Option<Click> {
    if held.is_some_and(|id| CASTING_WANDS.contains(&id)) {
        return None;
    }
    if held == Some(COOKIE) {
        return Some(Click::Cookie);
    }
    let name = held.and_then(|id| id.strip_prefix(MOD));
    let accessory = name.and_then(Accessory::from_item_name);
    accessory
        .filter(|accessory| kind.is_guardian() || !accessory.guardian_only())
        .map(Click::Fit)
        .or_else(|| kind.screen().map(Click::Screen))
}

pub fn interact(host: HostSide<'_>, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let kind = kind_of(event.kind)?;
    if event.hand != Hand::Main {
        return None;
    }
    let item = event.stack.map(|stack| stack.item());
    let host = match host {
        HostSide::Client(host) => {
            let held = item.map(|item| item.id(host));
            return click(kind, held.as_deref()).map(|_| InteractionResult::Success);
        }
        HostSide::Server(host) => host,
    };
    let held = item.map(|item| item.id(host));
    let click = click(kind, held.as_deref())?;
    let player = host.acting_player()?;
    let entity = host.entity(event.entity.cast_unsigned())?;

    look(host, entity, kind)?;
    match click {
        Click::Fit(accessory) => {
            if update(host, entity, |golem| golem.fit(accessory)) == Some(true) {
                use_up(host, player);
            }
        }
        Click::Cookie => {
            use_up(host, player);
            eat(host, entity);
        }
        Click::Screen(number) => {
            let open = SCREENS.get(usize::from(number)).and_then(OnceLock::get);
            if let Some(open) = open {
                open(host, player, entity);
            }
        }
    }
    Some(InteractionResult::Success)
}

fn use_up(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let hand = EquipmentSlot::MainHand;
    let left = living.equipment(host, hand).and_then(|s| s.shrink(1));
    if let Err(error) = living.set_equipment(host, hand, left) {
        log::error!("an item given to a golem was not used up: {error:?}");
    }
}

fn eat(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(living) = host.living(entity) else {
        return;
    };
    if let Some(speed) = host.effect_key(SPEED) {
        let left = living.effect(host, speed);
        let left = left.map_or(0, |effect| effect.duration.max(0));
        let ticks = cookie_speed_ticks(left.unsigned_abs()) as i32;
        let effect = ActiveEffect::new(speed, ticks, 0, false, true, true);
        living.add_effect(host, &effect);
    }
    living.heal(host, COOKIE_HEALTH as f32);
    let (Some(level), Some([x, y, z])) = (entity.level(host), entity.position(host)) else {
        return;
    };
    if let Some(&heart) = HEART.get() {
        let heart = ParticleOptions::simple(heart);
        let (at, spread) = ([x, y + 1.0, z], [0.2, 0.25, 0.2]);
        level.send_particles(host, &heart, None, at, spread, 0.02, 3);
    }
    let pitch = level.with_random(host, |r| (r.next_float() - r.next_float()) * 0.2 + 1.0);
    entity.play_sound(
        host,
        "minecraft:entity.generic.eat",
        0.3,
        pitch.unwrap_or(1.0),
    );
}

pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if kind_of(event.kind).is_none() {
        return;
    }
    moments().remove(&event.entity);
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(mob) = host.mob(entity) else { return };
    for goal in mob.goals(host).unwrap_or_default() {
        if is_the_zombies(goal.id) {
            mob.remove_goal(host, goal.id);
        }
    }
    for goal in mob.target_goals(host).unwrap_or_default() {
        if is_the_zombies(goal.id) {
            mob.remove_target_goal(host, goal.id);
        }
    }
    mob.set_persistence_required(host);

    resume(host, entity);
}

fn is_the_zombies(goal: &str) -> bool {
    !goal.starts_with("golem_")
}

pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if kind_of(event.kind).is_some() {
        moments().remove(&event.entity);
    }
}

pub fn finalize(event: &mut FinalizeSpawnEvent<'_>) -> bool {
    let ours = kind_of(event.kind).is_some();
    if ours {
        *event.group = Some(SpawnGroup::Zombie {
            baby: false,
            jockey: false,
            tried_camel: None,
        });
    }
    ours
}

pub fn hurt(event: &LivingIncomingDamageEvent<'_>) -> bool {
    if kind_of(event.kind).is_none() {
        return false;
    }
    let id = event.entity.cast_unsigned();
    moments().entry(id).or_default().hit = true;
    event.source.damage_type == "minecraft:cactus"
}

pub fn never(kind: &str) -> bool {
    kind_of(kind).is_some()
}

const CARRIED_HEIGHT: f64 = 0.375;

fn let_go(golem: &mut GolemState) -> Vec<(f64, CoreStack)> {
    let carried = golem.carried.take();
    let held = golem.take_drops().into_iter().map(|stack| (0.0, stack));
    held.chain(carried.map(|stack| (CARRIED_HEIGHT, stack)))
        .collect()
}

pub fn unload(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    kind: GolemKind,
) -> Vec<(f64, ItemStack)> {
    let Some(mut golem) = current(host, entity, kind) else {
        return Vec::new();
    };
    let stacks = let_go(&mut golem);
    save(host, entity, &golem);
    let mut load = Vec::new();
    for (height, stack) in stacks {
        match engine_stack(host, entity, &stack) {
            Some(dropped) => load.push((height, dropped)),
            None => log::error!("a golem's {} was not dropped", stack.item_id),
        }
    }
    load
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(kind) = kind_of(event.kind) else {
        return;
    };
    event.drops.clear();
    let Some(entity) = host.entity(event.entity) else {
        log::error!("a dying golem was not found: its load is lost");
        return;
    };
    let (Some([x, y, z]), Some(level)) = (entity.position(host), entity.level(host)) else {
        return;
    };
    for (height, dropped) in unload(host, entity, kind) {
        let toss = level.with_random(host, |r| {
            let mut side = || f64::from(r.next_float()) * 0.2 - 0.1;
            [side(), 0.2, side()]
        });
        let toss = toss.unwrap_or([0.0, 0.2, 0.0]);
        event
            .drops
            .push(ItemDrop::new(dropped, [x, y + height, z], toss, 10));
    }
}

pub struct NewGolem {
    pub kind: GolemKind,
    pub core: Core,
    pub accessories: Accessories,

    pub color: i8,

    pub position: [f64; 3],

    pub side: Side,
    pub owner: String,
}

pub fn spawn_golem(
    host: &mut dyn ServerHost,
    level: LevelRef,
    golem: NewGolem,
) -> Option<EntityRef> {
    let [x, y, z] = cell(golem.position);
    let home = BlockPos::new(x, y, z);
    let mut state = GolemState::new(golem.kind, golem.core, home, golem.side);
    state.accessories = golem.accessories;
    state.color = golem.color;
    state.owner = golem.owner;
    let container = state.home_container();
    let container = level.block(host, [container.0, container.1, container.2]);
    let container = container.map(|block| block.id(host));
    state.tallow_job = job_at(container.as_deref());
    let id = entity_id(golem.kind);
    let entity = level.spawn_mob(host, &id, golem.position, SpawnReason::SpawnItemUse)?;
    let yaw = level.with_random(host, |r| r.next_float() * 360.0);
    entity.set_rotation(host, yaw.unwrap_or(0.0), 0.0);
    save(host, entity, &state);
    voice::call(host, level, entity, &id);
    Some(entity)
}

fn job_at(block: Option<&str>) -> TallowJob {
    match block {
        Some("thaumrust_3:arcane_alembic") => TallowJob::Alembic,
        _ => TallowJob::Crucible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_golem_falls_or_drowns_but_others_do() {
        assert_eq!(GolemKind::ALL.len(), 8);
        assert!(GolemKind::ALL.iter().all(|kind| never(&entity_id(*kind))));
        for other in [
            "minecraft:zombie",
            "thaumrust_3:angry_zombie",
            "thaumrust_3:wisp",
        ] {
            assert!(!never(other));
        }
    }

    fn golem(kind: GolemKind) -> GolemState {
        GolemState::new(kind, Core::Basic, BlockPos::new(3, 64, -7), Side::North)
    }

    #[test]
    fn a_bare_golem_has_its_files_armour() {
        for kind in GolemKind::ALL {
            let file = format!(
                "{}/../content/data/thaumrust_3/horizon/entity_type/{}.json",
                env!("CARGO_MANIFEST_DIR"),
                kind.entity_name()
            );
            let text = std::fs::read_to_string(&file).unwrap();
            let line = format!("\"minecraft:armor\": {:?}", golem(kind).armor() as f32);
            assert!(text.contains(&line), "{file}");
        }
    }

    #[test]
    fn every_golem_is_known_by_its_entity_and_nothing_else_is() {
        for kind in GolemKind::ALL {
            assert_eq!(kind_of(&entity_id(kind)), Some(kind));
        }
        for other in ["minecraft:zombie", "thaumrust_3:wisp", "other:wood_golem"] {
            assert_eq!(kind_of(other), None);
        }
    }

    #[test]
    fn the_state_survives_a_save_and_a_broken_one_is_refused() {
        for kind in GolemKind::ALL {
            let mut state = golem(kind);
            state.owner = "Zoë".into();
            state.carried = Some(CoreStack::new("minecraft:diamond", 3));
            state.fit(Accessory::TopHat);
            let saved = encode(Some(&state)).unwrap();
            assert_eq!(decode(&saved).ok(), Some(Some(state)));
        }
        assert_eq!(decode(&encode(None).unwrap()).ok(), Some(None));
        let broken: Compound = [("kind".into(), Tag::String("wood_golem".into()))].into();
        assert!(decode(&broken).is_err());
    }

    #[test]
    fn it_lets_go_of_its_slots_and_what_it_carries_once() {
        let mut state = golem(GolemKind::AdvancedClay);
        state.fit(Accessory::TopHat);
        let cobble = CoreStack::new("minecraft:cobblestone", 40);
        let coal = CoreStack::new("minecraft:coal", 2);
        let load = CoreStack::new("minecraft:diamond", 3);
        assert!(state.set_filter(0, Some(cobble.clone())));
        assert!(state.set_filter(5, Some(coal.clone())));
        state.carried = Some(load.clone());
        let expected = vec![(0.0, cobble), (0.0, coal), (CARRIED_HEIGHT, load)];
        assert_eq!(let_go(&mut state), expected);
        assert_eq!(let_go(&mut state), vec![]);
        assert!(state.accessories.letters().contains('H'));
    }

    #[test]
    fn a_heal_comes_at_once_and_then_after_each_wait() {
        let count = |interval, ticks| {
            let mut wait = 0;
            let healed = (0..ticks).filter(|_| heals_now(&mut wait, interval));
            healed.count()
        };
        assert_eq!(count(200, 1), 1);
        assert_eq!(count(200, 201), 1);
        assert_eq!(count(200, 202), 2);

        assert_eq!(count(200, 620), 4);
    }

    #[test]
    fn the_fez_halves_the_wait_for_every_golem() {
        for (kind, bare, fez) in [
            (GolemKind::Wood, 200, 100),
            (GolemKind::IronGuardian, 100, 50),
        ] {
            let mut state = golem(kind);
            assert_eq!(state.regen_interval(), bare);
            assert!(state.fit(Accessory::Fez));
            assert_eq!(state.regen_interval(), fez);
        }
    }

    #[test]
    fn it_is_brought_home_from_48_blocks() {
        let home = BlockPos::new(0, 64, 0);
        assert!(!too_far([47.9, 64.0, 0.0], home));
        assert!(too_far([48.0, 64.0, 0.0], home));
        assert!(too_far([0.0, 16.0, 0.0], home));
    }

    #[test]
    fn the_spot_beside_home_has_a_floor_and_room() {
        let home = BlockPos::new(10, 64, 10);
        let flat = |pos: [i32; 3]| pos[1] < 64;
        assert_eq!(free_spot(home, flat, flat), Some([9.5, 64.0, 9.5]));

        let step = |pos: [i32; 3]| flat(pos) || pos == [11, 64, 10];
        assert_eq!(free_spot(home, step, step), Some([11.5, 65.0, 10.5]));
        assert_eq!(free_spot(home, |_| false, |_| false), None);
        assert_eq!(free_spot(home, |_| true, |_| true), None);
    }

    #[test]
    fn a_click_fits_feeds_or_opens() {
        let hat = Some("thaumrust_3:golem_top_hat");
        let visor = Some("thaumrust_3:golem_visor");
        let fit = |accessory| Some(Click::Fit(accessory));
        assert_eq!(click(GolemKind::Wood, hat), fit(Accessory::TopHat));
        assert_eq!(click(GolemKind::IronGuardian, visor), fit(Accessory::Visor));

        assert_eq!(click(GolemKind::Wood, visor), Some(Click::Screen(1)));
        assert_eq!(click(GolemKind::Straw, visor), None);
        assert_eq!(click(GolemKind::Straw, Some(COOKIE)), Some(Click::Cookie));
        assert_eq!(click(GolemKind::Straw, None), None);
        for kind in GolemKind::ALL {
            assert_eq!(click(kind, None), kind.screen().map(Click::Screen));
            for wand in CASTING_WANDS {
                assert_eq!(click(kind, Some(wand)), None);
            }
        }
    }

    #[test]
    fn merged_keys_are_taken_over_and_the_others_left() {
        let mut state = golem(GolemKind::IronGuardian);
        state.owner = "Steve".into();
        let before = plain_keys(&state);
        let mut now = before.clone();

        now.insert("GolemType".into(), Tag::Int(2));
        now.insert("Owner".into(), Tag::String("nobody".into()));
        now.insert("Decoration".into(), Tag::String("HV".into()));
        now.insert("Targets".into(), Tag::Int(6));
        let home = state.home;
        take_over(&mut state, &before, &now);
        assert_eq!((state.core, state.home), (Core::Intelligence, home));
        assert_eq!(state.targets().bits(), 6);

        let shown = plain_keys(&state);
        for key in ["Owner", "Decoration", "Targets"] {
            assert_eq!(shown.get(&key.into()), now.get(&key.into()));
        }
    }

    #[test]
    fn an_owner_given_as_four_ints_is_a_uuid() {
        let owner = |tag: Tag| -> Compound { [("Owner".into(), tag)].into() };
        let named = owner(Tag::String("Steve".into()));
        let ints = owner(Tag::IntArray(vec![0x0123_4567, -1, 0, 1]));
        let uuid = 0x0123_4567_ffff_ffff_0000_0000_0000_0001;
        assert_eq!(new_owner_uuid(&named, &ints), Some(uuid));
        assert_eq!(uuid_text(uuid), "01234567-ffff-ffff-0000-000000000001");
        assert_eq!(uuid_text(1), "00000000-0000-0000-0000-000000000001");

        assert_eq!(new_owner_uuid(&ints, &ints), None);
        assert_eq!(new_owner_uuid(&ints, &named), None);
        let short = owner(Tag::IntArray(vec![1, 2, 3]));
        assert_eq!(new_owner_uuid(&named, &short), None);
    }

    #[test]
    fn a_golem_summoned_with_a_hat_gets_its_health() {
        for (kind, bare, hat) in [(GolemKind::Straw, 8, 13), (GolemKind::IronGuardian, 40, 50)] {
            let mut state = golem(kind);
            assert_eq!(state.max_health(), bare);
            let keys: Compound = [
                ("GolemType".into(), Tag::Short(1)),
                ("Decoration".into(), Tag::String("H".into())),
            ]
            .into();
            take_over(&mut state, &Compound::default(), &keys);
            assert_eq!((state.core, state.max_health()), (Core::Speed, hat));
        }
    }

    #[test]
    fn a_base_the_engine_cannot_read_is_written() {
        use crate::glue::entities::must_set;
        assert!(must_set(None, 13.0));
        assert!(must_set(Some(8.0), 13.0));
        assert!(!must_set(Some(13.0), 13.0));
    }

    #[test]
    fn targets_can_be_set_without_the_intelligence_core() {
        let mut state = golem(GolemKind::IronGuardian);
        set_targets(&mut state, Targets::from_bits(15));
        assert_eq!(state.core, Core::Basic);
        assert_eq!(state.targets(), Targets::default());
        assert_eq!(kept_targets(&state).bits(), 15);
    }

    #[test]
    fn each_golem_shows_only_the_keys_it_has() {
        let has = |kind, key: &str| plain_keys(&golem(kind)).contains_key(&key.into());
        for (key, with, without) in [
            ("toggle", GolemKind::Clay, GolemKind::Stone),
            ("colors", GolemKind::AdvancedStone, GolemKind::Stone),
            ("TallowType", GolemKind::Tallow, GolemKind::Wood),
            ("Targets", GolemKind::IronGuardian, GolemKind::Wood),
        ] {
            assert!(has(with, key) && !has(without, key), "{key}");
        }
    }

    #[test]
    fn the_tallow_golems_job_is_its_block() {
        let alembic = Some("thaumrust_3:arcane_alembic");
        assert_eq!(job_at(alembic), TallowJob::Alembic);
        assert_eq!(job_at(Some("thaumrust_3:crucible")), TallowJob::Crucible);
        assert_eq!(job_at(None), TallowJob::Crucible);
    }

    #[test]
    fn the_templates_goals_go_and_ours_stay() {
        assert!(is_the_zombies("nearest_target") && is_the_zombies("ZombieAttack"));
        assert!(!is_the_zombies("golem_go_home"));
    }
}
