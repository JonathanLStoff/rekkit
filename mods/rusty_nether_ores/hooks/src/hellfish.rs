//! The hellfish: a silverfish of the Nether that fire does not hurt, that sets what it bites on
//! fire, calls others out of hellfish netherrack when hurt and hides in netherrack when idle.
//! It keeps the goals of its silverfish template, so it does the same with infested stone.

use mod_api::*;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

const KIND: &str = "rusty_nether_ores:hellfish";
const NETHERRACK: &str = "minecraft:netherrack";
const HELLFISH_NETHERRACK: &str = "rusty_nether_ores:hellfish_netherrack";
const TEXTURE: &str = "rusty_nether_ores:entity/hellfish";
/// The creative tab that has hellfish netherrack; the mod's own does not.
const TAB: &str = "minecraft:building_blocks";

/// Ticks from a hit to the call.
const CALL_DELAY: u8 = 20;
/// How far the call reaches, up and down, then to each side.
const CALL_HEIGHT: i32 = 5;
const CALL_WIDTH: i32 = 10;
/// Ticks what it bites burns.
const BURN_TICKS: i32 = 60;
/// It hides in one netherrack of this many it looks at.
const HIDE_CHANCE: i32 = 3;
/// Ticks without a path to a target out of its reach before it forgets the target. The
/// original forgets at once, but its paths did not end between two searches as these do.
const FORGET_DELAY: u8 = 20;
/// The square of the distance from which it bites without needing a path.
const REACH_SQUARED: f64 = 4.0;
/// How many hellfish are remembered before the ones that are gone are cleared out.
const NOTES_KEPT: usize = 256;

/// The neighbours of a block.
const NEIGHBOURS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

// ---- its state -------------------------------------------------------------

/// What each hellfish keeps. Only `rolled` is saved, as the original saves no count.
#[derive(Clone, Debug, Default, PartialEq, Eq, Wire)]
struct Hellfish {
    /// Its attributes have been rolled; the game saves the attributes themselves.
    rolled: bool,
    /// Ticks until it calls; 0 when it isn't going to.
    call: u8,
    /// Ticks it has had a target it can neither reach nor find a path to.
    lost: u8,
}

impl Hellfish {
    /// One tick of the count, `hit` since the last. True on the tick it calls.
    fn count(&mut self, hit: bool) -> bool {
        if hit && self.call == 0 {
            self.call = CALL_DELAY;
        }
        if self.call == 0 {
            return false;
        }
        self.call -= 1;
        self.call == 0
    }

    /// One tick, `lost` when its target is out of reach with no path to it. True when it
    /// forgets the target.
    fn forgets(&mut self, lost: bool) -> bool {
        self.lost = if lost { self.lost + 1 } else { 0 };
        if self.lost < FORGET_DELAY {
            return false;
        }
        self.lost = 0;
        true
    }
}

static HELLFISH: AttachmentType<Hellfish> = AttachmentType {
    namespace: "rusty_nether_ores",
    name: "hellfish",
    default: Hellfish::default,
    codec: Some(AttachmentCodec {
        encode: |hellfish| {
            let mut saved = Compound::new();
            saved.insert("Rolled".into(), Tag::Byte(i8::from(hellfish.rolled)));
            Ok(saved)
        },
        decode: |saved| match saved.get(&"Rolled".into()) {
            Some(Tag::Byte(rolled)) => Ok(Hellfish {
                rolled: *rolled != 0,
                ..Hellfish::default()
            }),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---- what its hits tell its next tick --------------------------------------

/// What happened to a hellfish since its last tick. The damage check can only read the world,
/// so it notes this for the tick, which can write.
#[derive(Debug, Default, PartialEq, Eq)]
struct Notes {
    hit: bool,
    bitten: Vec<i32>,
}

/// The hellfish that joined, by entity id.
#[derive(Default)]
struct Known(HashMap<i32, Notes>);

impl Known {
    /// Notes a hit on `victim` by `causing` (0 for none).
    fn note(&mut self, victim: i32, causing: i32, damage_type: &str) {
        if starts_call(causing, damage_type)
            && let Some(notes) = self.0.get_mut(&victim)
        {
            notes.hit = true;
        }
        if causing != victim
            && let Some(notes) = self.0.get_mut(&causing)
            && !notes.bitten.contains(&victim)
        {
            notes.bitten.push(victim);
        }
    }
}

fn known() -> MutexGuard<'static, Known> {
    static KNOWN: OnceLock<Mutex<Known>> = OnceLock::new();
    KNOWN
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Whether a hit makes a hellfish call: one by an entity, or by magic.
fn starts_call(causing: i32, damage_type: &str) -> bool {
    causing != 0 || damage_type == "minecraft:magic"
}

/// The damage types in `#minecraft:is_fire`. The damage check has no way to read the tag.
fn is_fire(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:in_fire"
            | "minecraft:campfire"
            | "minecraft:on_fire"
            | "minecraft:lava"
            | "minecraft:hot_floor"
            | "minecraft:unattributed_fireball"
            | "minecraft:fireball"
    )
}

// ---- calling and hiding ----------------------------------------------------

/// 0, 1, -1, 2, -2 and so on up to `limit`.
fn offsets(limit: i32) -> impl Iterator<Item = i32> {
    std::iter::once(0).chain((1..=limit).flat_map(|i| [i, -i]))
}

/// The blocks a call frees, as offsets from the caller, in the order it finds them: through y,
/// then x, then z. `stops` is asked after each one found.
fn called(
    mut holds_one: impl FnMut([i32; 3]) -> bool,
    mut stops: impl FnMut() -> bool,
) -> Vec<[i32; 3]> {
    let mut found = Vec::new();
    for y in offsets(CALL_HEIGHT) {
        for x in offsets(CALL_WIDTH) {
            for z in offsets(CALL_WIDTH) {
                if holds_one([x, y, z]) {
                    found.push([x, y, z]);
                    if stops() {
                        return found;
                    }
                }
            }
        }
    }
    found
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Where an idle hellfish at `at` looks for netherrack to hide in.
fn hiding_place(at: [f64; 3], neighbour: usize) -> [i32; 3] {
    let from = [at[0], at[1] + 0.5, at[2]].map(|c| c.floor() as i32);
    add(from, NEIGHBOURS[neighbour])
}

/// The movement speed for a roll from 0 to 1. The original's mobs moved at 0.1 times their
/// speed; here the speed is also the forward input, so the ground speed goes with its square.
fn speed(roll: f64) -> f64 {
    let original = 0.925 + roll * 0.1;
    (0.1 * original).sqrt()
}

/// The speed, attack damage and knockback resistance for three rolls from 0 to 1.
fn attributes(rolls: [f64; 3]) -> [(&'static str, f64); 3] {
    [
        ("minecraft:movement_speed", speed(rolls[0])),
        ("minecraft:attack_damage", 1.5 + rolls[1]),
        ("minecraft:knockback_resistance", rolls[2]),
    ]
}

struct Keys {
    netherrack: BlockKey,
    hellfish_netherrack: BlockKey,
    poof: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

fn puff(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) {
    if let Some(keys) = KEYS.get() {
        let poof = ParticleOptions::simple(keys.poof);
        let middle = [at[0], at[1] + 0.15, at[2]];
        level.send_particles(host, &poof, None, middle, [0.2, 0.15, 0.2], 0.02, 20);
    }
}

/// Frees one hellfish, with its puff, at the bottom of the block at `pos`. False when it could
/// not be made (an unloaded chunk, or a mod that keeps it out).
///
/// Needs a [`ServerHost`]. `block_changed` and the block parts' removal hooks are answered from
/// inside the level's write with a host that only reads: from those, keep the position and call
/// this from the next hook that has a `ServerHost`.
pub fn release(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let [x, y, z] = pos.map(f64::from);
    let at = [x + 0.5, y, z + 0.5];
    let mut spawn = EntitySpawn::new(SpawnBody::Living {
        reason: SpawnReason::Triggered,
    });
    spawn.rotation = Some([0.0; 2]);
    let freed = level.spawn_entity(host, KIND, at, &spawn).is_some();
    if freed {
        puff(host, level, at);
    }
    freed
}

/// Frees the hellfish around `from`. Removing a block frees one, which is the block's own
/// doing (hazards.rs); the call adds the second.
fn call(host: &mut dyn ServerHost, level: LevelRef, from: [i32; 3]) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    let Some(mut random) = level.random(&*host) else {
        return;
    };
    let found = called(
        |offset| level.block(&*host, add(from, offset)) == Some(keys.hellfish_netherrack),
        || random.next_boolean(),
    );
    level.set_random(host, random);
    let griefing = !matches!(
        level.game_rule(&*host, "minecraft:mob_griefing"),
        Ok(Some(GameRuleValue::Bool(false)))
    );
    for pos in found.into_iter().map(|offset| add(from, offset)) {
        let removed = if griefing {
            matches!(
                level.destroy_block(host, pos, false, None, false),
                Ok(Some(_))
            )
        } else {
            host.block_state_default(keys.netherrack)
                .is_some_and(|netherrack| {
                    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                    matches!(level.set_block(host, pos, netherrack, flags), Ok(true))
                })
        };
        if removed {
            release(host, level, pos);
        }
    }
}

/// An idle hellfish looks at one block beside it, and may hide there.
fn hide(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, at: [f64; 3]) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    let Some(Ok(neighbour)) = level.with_random(host, |random| random.next_int_bound(6)) else {
        return;
    };
    let pos = hiding_place(at, neighbour as usize);
    if level.block(&*host, pos) != Some(keys.netherrack) {
        return;
    }
    let chance = level.with_random(host, |random| random.next_int_bound(HIDE_CHANCE));
    if !matches!(chance, Some(Ok(0))) {
        return;
    }
    let Some(state) = host.block_state_default(keys.hellfish_netherrack) else {
        return;
    };
    // The players see the block, its neighbours are not told.
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
    if matches!(level.set_block(host, pos, state, flags), Ok(true)) {
        puff(host, level, at);
        entity.discard(host);
    }
}

struct HellfishPart;

impl EntityPartState for HellfishPart {
    type Data = Hellfish;
    const DATA: &'static AttachmentType<Hellfish> = &HELLFISH;
}

#[mod_api::horizon_part]
impl EntityPart for HellfishPart {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        let id = entity.id() as i32;
        let (Some(level), Some(at)) = (entity.level(&*host), entity.position(&*host)) else {
            return;
        };
        let (Some(living), Some(mob)) = (host.living(entity), host.mob(entity)) else {
            return;
        };

        let notes = known().0.get_mut(&id).map(std::mem::take);
        let notes = notes.unwrap_or_else(|| {
            // A change of dimension gives it a new id, and no join.
            known().0.insert(id, Notes::default());
            Notes::default()
        });
        for victim in notes.bitten {
            let Some(victim) = host.entity(victim as u32) else {
                continue;
            };
            if victim.fire_ticks(&*host).is_some_and(|t| t < BURN_TICKS) {
                victim.set_remaining_fire_ticks(host, BURN_TICKS);
            }
        }
        if entity.fire_ticks(&*host).is_some_and(|t| t > 0) {
            entity.clear_fire(host);
        }

        // Dead or without AI it does nothing of its own.
        let acts = living.alive(&*host) != Some(false) && mob.no_ai(&*host) != Some(true);
        let target = mob.target(&*host);
        let no_path = mob.is_done(&*host) == Some(true);
        let near = target
            .and_then(|target| target.entity().position(&*host))
            .is_some_and(|t| (0..3).map(|i| (t[i] - at[i]).powi(2)).sum::<f64>() <= REACH_SQUARED);
        let lost = acts && target.is_some() && no_path && !near;
        let step = Self::edit_state(host, entity, |_, state| {
            let first = !std::mem::replace(&mut state.rolled, true);
            let calls = acts && state.count(notes.hit);
            (first, calls, state.forgets(lost))
        });
        let (first, calls, forgets) = match step {
            Ok(step) => step,
            Err(error) => {
                log::debug!("{KIND} at {at:?} has no state this tick: {error}");
                return;
            }
        };

        if first {
            let rolls = level.with_random(host, |random| [(); 3].map(|()| random.next_double()));
            for (attribute, base) in attributes(rolls.unwrap_or([0.5; 3])) {
                if !living.set_attribute_base(host, attribute, base) {
                    log::warn!("{KIND} has no {attribute}");
                }
            }
        }
        if calls {
            call(host, level, at.map(|c| c.floor() as i32));
        }
        if forgets {
            mob.set_target(host, None);
        }
        if acts && target.is_none() && no_path {
            hide(host, level, entity, at);
        }
    }
}

// ---- hooks -----------------------------------------------------------------

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = KEYS.set(Keys {
        netherrack: r.block_key(NETHERRACK),
        hellfish_netherrack: r.block_key(HELLFISH_NETHERRACK),
        poof: r.particle_key("minecraft:poof"),
    });
    if let Err(error) = r.entity_part_with_state(KIND, HellfishPart) {
        log::error!("{error}");
    }
}

/// Fire does not hurt a hellfish. This is also asked for every hit, a blocked one included,
/// before it lands, which is when the original starts the call and burns the victim.
pub fn entity_invulnerability_check(
    level: LevelSide<'_>,
    event: &mut EntityInvulnerabilityCheckEvent<'_>,
) {
    if event.kind == KIND && is_fire(event.source.damage_type) {
        event.invulnerable = true;
    }
    if matches!(level, LevelSide::Server(_)) {
        known().note(event.entity, event.source.causing, event.source.damage_type);
    }
}

pub fn entity_join_level(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
    if event.kind != KIND {
        return Flow::Continue;
    }
    let mut known = known();
    if known.0.len() >= NOTES_KEPT {
        // One in another level goes too, and is back on its next tick.
        known.0.retain(|&id, _| host.entity(id as u32).is_some());
    }
    known.0.insert(event.entity as i32, Notes::default());
    Flow::Continue
}

/// Puts hellfish netherrack in vanilla's Building Blocks tab.
pub fn edit_creative_mode_tab_contents(
    host: &dyn Host,
    event: &mut EditCreativeModeTabContentsEvent<'_>,
) {
    let key = |id: &str| host.item_key(&Identifier::parse(id).ok()?);
    let stack = creative_item(&event.tab.to_string())
        .and_then(key)
        .map(ItemStack::of);
    event
        .edits
        .extend(stack.map(|stack| CreativeTabEdit::Append { stack }));
}

/// The item to append to the creative tab `tab`.
fn creative_item(tab: &str) -> Option<&'static str> {
    (tab == TAB).then_some(HELLFISH_NETHERRACK)
}

pub fn register_entity_renderers(
    _ctx: &RegistrationContext,
    event: &mut RegisterEntityRenderersEvent<'_>,
) {
    let look = Look { model: model() };
    event.renderers.register(KIND.into(), Arc::new(look));
}

// ---- its look --------------------------------------------------------------

/// The body from head to tail: the size of each segment and its place on the texture.
const BODY: [([f32; 3], [i32; 2]); 7] = [
    ([3.0, 2.0, 2.0], [0, 0]),
    ([4.0, 3.0, 2.0], [0, 4]),
    ([6.0, 4.0, 3.0], [0, 9]),
    ([3.0, 3.0, 3.0], [0, 16]),
    ([2.0, 2.0, 3.0], [0, 22]),
    ([2.0, 1.0, 2.0], [11, 0]),
    ([1.0, 1.0, 2.0], [13, 4]),
];

/// The scales over the body: size, place on the texture, the segment each one stands on, and
/// whether it follows that segment sideways too.
const SCALES: [([f32; 3], [i32; 2], usize, bool); 3] = [
    ([10.0, 8.0, 3.0], [20, 0], 2, false),
    ([6.0, 4.0, 3.0], [20, 11], 4, true),
    ([6.0, 5.0, 2.0], [20, 18], 1, true),
];

/// The ground, in the model's own frame.
const FEET: f32 = 24.0;

fn segment(i: usize) -> String {
    format!("segment{i}")
}

fn scales(i: usize) -> String {
    format!("layer{i}")
}

/// The middle of each segment along the body.
fn places() -> [f32; 7] {
    let mut places = [-3.5; 7];
    for i in 1..7 {
        places[i] = places[i - 1] + (BODY[i - 1].0[2] + BODY[i].0[2]) * 0.5;
    }
    places
}

fn model() -> ModelPart {
    let places = places();
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let mut put = |name: String, size: [f32; 3], depth: f32, tex: [i32; 2], z: f32| {
        let cube = CubeListBuilder::create()
            .tex_offs(tex[0], tex[1])
            .add_box([size[0] * -0.5, 0.0, depth * -0.5], size);
        mesh.add_or_replace_child(root, &name, cube, PartPose::offset(0.0, FEET - size[1], z));
    };
    for (i, (size, tex)) in BODY.into_iter().enumerate() {
        put(segment(i), size, size[2], tex, places[i]);
    }
    for (i, (size, tex, on, _)) in SCALES.into_iter().enumerate() {
        // The last scales are set back as far as the second ones, though they are thinner.
        let depth = if i == 2 { SCALES[1].0[2] } else { size[2] };
        put(scales(i), size, depth, tex, places[on]);
    }
    LayerDefinition::create(mesh, 64, 32).bake_root()
}

/// How far segment `i` is turned (radians) and shifted sideways (texels) at `age` ticks.
fn wriggle(i: usize, age: f32) -> (f32, f32) {
    let from_middle = (i as f32 - 2.0).abs();
    let (sin, cos) = (age * 0.9 + i as f32 * 0.15 * PI).sin_cos();
    (
        cos * PI * 0.05 * (1.0 + from_middle),
        sin * PI * 0.2 * from_middle,
    )
}

fn pose(model: &mut ModelPart, age: f32) {
    for i in 0..BODY.len() {
        if let Some(part) = model.get_child_mut(&segment(i)) {
            (part.y_rot, part.x) = wriggle(i, age);
        }
    }
    for (i, (_, _, on, shifts)) in SCALES.into_iter().enumerate() {
        if let Some(part) = model.get_child_mut(&scales(i)) {
            let (turn, shift) = wriggle(on, age);
            part.y_rot = turn;
            if shifts {
                part.x = shift;
            }
        }
    }
}

/// How far it has rolled over, in degrees, `death_time` ticks after it died.
fn death_roll(death_time: f32) -> f32 {
    if death_time <= 0.0 {
        return 0.0;
    }
    let fallen = ((death_time - 1.0).max(0.0) / 20.0 * 1.6).sqrt().min(1.0);
    fallen * 180.0
}

struct Look {
    model: ModelPart,
}

impl EntityRenderer for Look {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(living) = &entity.living else {
            return Err(format!("{KIND} is not drawn as a living entity"));
        };
        let mut model = self.model.clone();
        pose(&mut model, entity.age);

        let scale = living.scale * living.age_scale;
        draw.scale([scale; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        let roll = death_roll(living.death_time);
        if roll > 0.0 {
            draw.rotate_about([0.0, 0.0, 1.0], -roll, [0.0; 3]);
        } else if living.is_upside_down {
            draw.translate([0.0, 0.4, 0.0]);
            draw.rotate_about([0.0, 0.0, 1.0], 180.0, [0.0; 3]);
        }
        // The model's own frame is upside down, with the ground 24 texels below.
        draw.scale([1.0, -1.0, -1.0]);
        draw.translate([0.0, -1.501, 0.0]);
        let tint = if living.has_red_overlay {
            0xFF_B3B3
        } else {
            0xFF_FFFF
        };
        if draw.model_part(&model, TEXTURE, tint) {
            Ok(())
        } else {
            Err(format!("no texture {TEXTURE}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The original's; the game reads it from the entity type file.
    const HELLFISH_HEALTH: f64 = 12.5;

    #[test]
    fn offsets_go_out_from_the_middle() {
        assert_eq!(offsets(2).collect::<Vec<_>>(), [0, 1, -1, 2, -2]);
        assert_eq!(offsets(CALL_HEIGHT).count(), 11);
    }

    #[test]
    fn a_call_searches_y_then_x_then_z() {
        let mut seen = Vec::new();
        let look = |offset| {
            seen.push(offset);
            false
        };
        assert!(called(look, || true).is_empty());
        assert_eq!(seen.len(), 11 * 21 * 21);
        assert_eq!(seen[..4], [[0, 0, 0], [0, 0, 1], [0, 0, -1], [0, 0, 2]]);
        assert_eq!(seen[21], [1, 0, 0]);
        assert_eq!(seen[21 * 21], [0, 1, 0]);
        assert_eq!(seen[2 * 21 * 21], [0, -1, 0]);
        assert_eq!(seen.last(), Some(&[-10, -5, -10]));
    }

    #[test]
    fn a_call_stops_on_the_coin() {
        let mut coins = [false, true, false].into_iter();
        let found = called(|[_, y, _]| y == 0, || coins.next().unwrap());
        assert_eq!(found, [[0, 0, 0], [0, 0, 1]]);
        assert_eq!(called(|_| true, || false).len(), 11 * 21 * 21);
    }

    #[test]
    fn calls_on_the_20th_tick_and_a_second_hit_does_not_restart_it() {
        let mut hellfish = Hellfish::default();
        let calls: Vec<u32> = (1..=60)
            .filter(|&tick| hellfish.count(tick == 1 || tick == 10))
            .collect();
        assert_eq!(calls, [20]);
        assert!(!hellfish.count(true));
        assert_eq!(hellfish.call, CALL_DELAY - 1);
    }

    #[test]
    fn forgets_a_target_only_after_a_while_without_a_path() {
        let mut hellfish = Hellfish::default();
        assert!((0..19).all(|_| !hellfish.forgets(true)));
        assert!(!hellfish.forgets(false));
        assert!((0..19).all(|_| !hellfish.forgets(true)));
        assert!(hellfish.forgets(true));
        assert_eq!(hellfish.lost, 0);
    }

    #[test]
    fn hits_are_noted_for_the_hellfish_in_them() {
        let mut known = Known::default();
        known.0.insert(7, Notes::default());
        known.note(3, 4, "minecraft:mob_attack");
        known.note(7, 0, "minecraft:fall");
        assert_eq!(known.0[&7], Notes::default());
        known.note(3, 7, "minecraft:mob_attack");
        known.note(3, 7, "minecraft:mob_attack");
        assert_eq!(known.0[&7].bitten, [3]);
        assert!(!known.0[&7].hit);
        known.note(7, 3, "minecraft:player_attack");
        assert!(known.0[&7].hit);
        assert_eq!(known.0.len(), 1);
    }

    #[test]
    fn entities_and_magic_start_a_call() {
        assert!(starts_call(5, "minecraft:arrow"));
        assert!(starts_call(0, "minecraft:magic"));
        assert!(!starts_call(0, "minecraft:cactus"));
    }

    #[test]
    fn fire_and_lava_are_fire() {
        assert!(is_fire("minecraft:lava") && is_fire("minecraft:on_fire"));
        assert!(!is_fire("minecraft:magic") && !is_fire("minecraft:explosion"));
    }

    #[test]
    fn hides_beside_its_feet_or_the_block_above_a_low_floor() {
        assert_eq!(hiding_place([2.5, 1.0, -0.5], 0), [2, 0, -1]);
        assert_eq!(hiding_place([2.5, 1.5, -0.5], 0), [2, 1, -1]);
        assert_eq!(hiding_place([2.5, 1.0, -0.5], 5), [3, 1, -1]);
    }

    #[test]
    fn rolls_stay_in_the_originals_ranges() {
        let [speed, attack, knockback] = attributes([0.0; 3]).map(|(_, value)| value);
        assert!((speed - 0.304_138).abs() < 1e-6 && attack == 1.5 && knockback == 0.0);
        let [speed, attack, knockback] = attributes([1.0; 3]).map(|(_, value)| value);
        assert!((speed - 0.320_156).abs() < 1e-6 && attack == 2.5 && knockback == 1.0);
    }

    #[test]
    fn only_the_roll_is_saved() {
        let codec = HELLFISH.codec.as_ref().unwrap();
        let state = Hellfish {
            rolled: true,
            call: 9,
            lost: 3,
        };
        let loaded = (codec.decode)(&(codec.encode)(&state).unwrap()).unwrap();
        assert!(loaded.rolled && loaded.call == 0 && loaded.lost == 0);
        assert!((codec.decode)(&Compound::new()).is_err());
    }

    #[test]
    fn hellfish_netherrack_is_in_building_blocks_only() {
        assert_eq!(
            creative_item("minecraft:building_blocks"),
            Some("rusty_nether_ores:hellfish_netherrack")
        );
        for tab in [
            "minecraft:natural_blocks",
            "minecraft:search",
            "rusty_nether_ores:rusty_nether_ores",
            "rusty_nether_ores:building_blocks",
        ] {
            assert_eq!(creative_item(tab), None, "{tab}");
        }
    }

    #[test]
    fn the_type_file_has_the_same_numbers() {
        let file =
            include_str!("../../content/data/rusty_nether_ores/horizon/entity_type/hellfish.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        let of = |name: &str| file["attributes"][name].as_f64();
        assert_eq!(of("minecraft:max_health"), Some(HELLFISH_HEALTH));
        // The file has the middle roll, to three places.
        let middle = of("minecraft:movement_speed").unwrap();
        assert!((middle - speed(0.5)).abs() < 5e-4);
    }

    #[test]
    fn the_model_is_ten_boxes_nose_to_tail() {
        let mut model = model();
        assert_eq!(model.children().count(), 10);
        assert!(model.children().all(|(_, part)| part.polygons.len() == 6));
        assert_eq!(places(), [-3.5, -1.5, 1.0, 4.0, 7.0, 9.5, 11.5]);
        pose(&mut model, 3.0);
        let of = |name: &str| model.get_child(name).unwrap();
        assert_eq!(of("layer0").y_rot, of("segment2").y_rot);
        assert_eq!(of("layer2").x, of("segment1").x);
        assert_eq!(of("segment2").x, 0.0);
    }

    #[test]
    fn rolls_onto_its_back_when_it_dies() {
        assert_eq!(death_roll(0.0), 0.0);
        assert_eq!(death_roll(20.0), 180.0);
    }
}
