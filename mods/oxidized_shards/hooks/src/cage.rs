//! The soul cage's block: its waves, its signal, its filling by a shard and the shard it gives back.
//!
//! When a wave is due and where its mobs are tried is `souls::cage`'s, whether one may appear
//! there `souls::spawn_rules`'. This module reads the world for both.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;
use rekkit_core::grid::BlockPos as CagePos;
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Entity, Game, bridge};
use souls::cage::{self as rules, Cage, PLAYER_RANGE, Wave};
use souls::shard::Soul;
use souls::spawn_rules::{self, Place};

use crate::told::Told;
use crate::{shard, spawned_mobs};

const NAME: &str = "soul_cage";
/// The block and its block entity.
pub const ID: &str = "oxidized_shards:soul_cage";

const THE_END: &str = "minecraft:the_end";

/// What the client needs to draw the mob inside, under the names it is saved by. The special form
/// is not drawn.
const SHOWN: [&str; 2] = ["mobType", "tier"];

/// The spawner's flames, around the cage.
const FLAMES: i32 = 2004;
/// The puff around a mob that a spawner made.
const PUFF: u8 = 20;

/// What a cage has only while it is loaded.
struct Live {
    /// The level's id.
    dimension: &'static str,
    pos: [i32; 3],
    /// The cage with its wait, which is not saved: a loaded cage waits its whole delay again.
    cage: Option<Cage>,
    /// The signal a neighbour's change left, until the next tick saves it.
    signal: Option<bool>,
}

static LIVE: Mutex<Vec<Live>> = Mutex::new(Vec::new());

fn live() -> MutexGuard<'static, Vec<Live>> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes what is known of the cage at `pos` out of the list.
fn take(list: &mut Vec<Live>, dimension: &str, pos: [i32; 3]) -> Option<Live> {
    let index = list
        .iter()
        .position(|live| live.pos == pos && live.dimension == dimension)?;
    Some(list.swap_remove(index))
}

/// Forgets the cages of `dimension` in `chunk`.
fn forget_chunk(list: &mut Vec<Live>, dimension: &str, chunk: [i32; 2]) {
    list.retain(|live| {
        let [x, _, z] = live.pos;
        live.dimension != dimension || [x >> 4, z >> 4] != chunk
    });
}

/// Forgets the cages of `dimension`.
fn forget_level(list: &mut Vec<Live>, dimension: &str) {
    list.retain(|live| live.dimension != dimension);
}

/// Forgets a cage whose block is gone, however it went.
pub fn block_changed(level: &dyn LevelHost, event: &BlockChangedEvent) {
    if event.old.block() == event.new.block() || level.state_block(event.old) != Some(ID) {
        return;
    }
    let BlockPos { x, y, z } = event.pos;
    take(&mut live(), event.dimension.key().id(), [x, y, z]);
}

pub fn chunk_unload(event: &ChunkUnloadEvent<'_>) {
    forget_chunk(&mut live(), event.dimension, event.chunk);
}

/// A closing world tells only this, not its chunks' unloads.
pub fn level_unload(event: &LevelUnloadEvent<'_>) {
    forget_level(&mut live(), event.dimension);
}

/// The cage as saved, with the wait of the one in memory if that is still the same cage, and with
/// the signal read since.
fn current(saved: Cage, live: Option<Live>) -> Cage {
    let Some(live) = live else {
        return saved;
    };
    let signal = live.signal.unwrap_or(saved.signal);
    let mut cage = live
        .cage
        .filter(|cage| cage.filling == saved.filling)
        .unwrap_or(saved);
    cage.signal = signal;
    cage
}

/// Puts a shard's mob into the cage at `pos`; the next tick makes a wave, unless a signal stops
/// it. False if there is no cage.
pub fn fill(host: &mut dyn ServerHost, pos: [i32; 3], mob: &str, special: bool, tier: u32) -> bool {
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if game.native_block(pos) != ID {
        return false;
    }
    let Some(before) = bridge::copy(&mut game, pos) else {
        return false;
    };
    let signal = game.level.has_neighbor_signal(&*game.host, pos);
    let mut cage = Cage::load(&before);
    cage.fill(mob, special, tier, signal);
    let mut after = before.clone();
    cage.save(&mut after);
    bridge::save(&mut game, pos, &before, &after);
    game.sync(pos);

    let dimension = game.level.dimension_id();
    let mut list = live();
    take(&mut list, dimension, pos);
    list.push(Live {
        dimension,
        pos,
        cage: Some(cage),
        signal: None,
    });
    true
}

/// Whether a player is near enough for a cage of tier 1 or 2.
fn player_near(game: &Game, pos: [i32; 3]) -> bool {
    let centre = pos.map(|c| f64::from(c) + 0.5);
    nearest_player(&*game.host, game.level, centre).is_some_and(|d| d < PLAYER_RANGE)
}

/// Blocks from `at` to the nearest player who is not a spectator.
fn nearest_player(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<f64> {
    level
        .online_players(host)?
        .into_iter()
        .filter(|player| player.is_spectator(host) != Some(true))
        .filter_map(|player| player.entity().position(host))
        .map(|there| distance(at, there))
        .min_by(f64::total_cmp)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// The types that count for the crowd of a cage of `kind`: with the kinds whose class extended its
/// class in the original.
fn crowd_kinds(kind: &str) -> Vec<&str> {
    let mut kinds = spawned_mobs::counts_as(kind);
    kinds.extend(match kind {
        "minecraft:spider" => Some("minecraft:cave_spider"),
        "minecraft:slime" => Some("minecraft:magma_cube"),
        "minecraft:cow" => Some("minecraft:mooshroom"),
        _ => None,
    });
    kinds
}

fn kind_of(host: &dyn ServerHost, entity: EntityRef) -> Option<String> {
    Some(entity.kind(host)?.id(host).to_string())
}

/// How many mobs of `kinds` are around the cage. A crowd that cannot be read is a full one.
fn crowd(game: &Game, pos: [i32; 3], kinds: &[&str]) -> u32 {
    let (min, max) = rules::crowd_box(CagePos(pos[0], pos[1], pos[2]));
    let Some(found) = game.level.entities_in(&*game.host, min, max) else {
        return u32::MAX;
    };
    let counts = |entity: &EntityRef| {
        kind_of(&*game.host, *entity).is_some_and(|kind| kinds.contains(&kind.as_str()))
    };
    found.into_iter().filter(counts).count() as u32
}

/// How many living cage-made mobs are near enough to count for the cap. A level that cannot be read
/// is a full one.
fn cage_mobs(game: &mut Game, cage: CagePos) -> u32 {
    let Some(all) = game.level.all_entities(&*game.host) else {
        return u32::MAX;
    };
    let mut count = 0;
    for entity in all {
        let near = entity
            .position(&*game.host)
            .is_some_and(|[x, _, z]| rules::in_cap_range(cage, x, z));
        if near
            && entity.is_alive(&*game.host) == Some(true)
            && spawned_mobs::is_cage_made(game.host, entity.id())
        {
            count += 1;
        }
    }
    count
}

/// A wave's own random, drawn from the level's.
fn random(game: &mut Game) -> XorShift64 {
    let level = game.level;
    let mut draw = || {
        level
            .with_random(game.host, |random| random.next_int_bound(i32::MAX))
            .and_then(Result::ok)
            .map_or(1, i32::unsigned_abs)
    };
    let seed = (u64::from(draw()) << 31) | u64::from(draw());
    XorShift64::new(seed)
}

/// The kinds the log was told do not exist.
static UNKNOWN: Told = Told::new();

/// Makes the mobs of a wave.
fn run_wave(game: &mut Game, pos: [i32; 3], soul: &Soul, tier: u32, wave: &mut Wave) {
    let kind = spawned_mobs::kind_for(&soul.mob, soul.special);
    let cage = CagePos(pos[0], pos[1], pos[2]);
    let mut rng = random(game);
    let Some(size) = game.host.entity_type_dimensions(kind) else {
        if UNKNOWN.first(kind) {
            log::warn!("{ID}: there is no mob {kind}");
        }
        // Lost like a wave with a full crowd: its tick is not counted either.
        wave.next_try(cage, u32::MAX, &mut rng);
        return;
    };
    wave.check_cap(|| cage_mobs(game, cage));
    let kinds = crowd_kinds(kind);
    while let Some(at) = wave.next_try(cage, crowd(game, pos, &kinds), &mut rng) {
        let feet = [at.x, at.y, at.z];
        let (width, height) = spawn_rules::box_of(kind, size.width, size.height, &mut rng);
        let slime_size = spawn_rules::slime_size(kind, width);
        let spot = Spot {
            host: &*game.host,
            level: game.level,
            feet,
            width: f64::from(width),
            height: f64::from(height),
            slime_size: slime_size.unwrap_or(1),
        };
        if !spawn_rules::may_spawn(kind, tier, &spot, &mut rng) {
            continue;
        }
        let level = game.level;
        let made = spawned_mobs::spawn(game.host, level, kind, &at, slime_size, wave.persistent());
        if let Some(mob) = made {
            level.level_event(game.host, FLAMES, pos, 0);
            mob.broadcast_event(game.host, PUFF);
        }
    }
}

/// One place where a mob is tried, read from the world.
struct Spot<'a> {
    host: &'a dyn ServerHost,
    level: LevelRef,
    feet: [f64; 3],
    width: f64,
    height: f64,
    /// The size of the slime or magma cube tried; 1 for any other mob.
    slime_size: u32,
}

impl Spot<'_> {
    /// The lowest and the highest corner of the mob's box.
    fn corners(&self) -> [[f64; 3]; 2] {
        let [x, y, z] = self.feet;
        let half = self.width / 2.0;
        [
            [x - half, y, z - half],
            [x + half, y + self.height, z + half],
        ]
    }

    /// The block the feet are in.
    fn cell(&self) -> [i32; 3] {
        self.feet.map(|c| c.floor() as i32)
    }

    /// The light of a layer at the feet; full where it cannot be read.
    fn light(&self, layer: LightLayer) -> i32 {
        self.level
            .brightness(self.host, layer, self.cell())
            .unwrap_or(15)
    }
}

/// The sky's light for the spawn rules, where the level's own is `read`. The original's End had
/// none; today's has it at full strength, which would keep endermen from spawning in the open.
fn sky_light_in(dimension: &str, read: impl FnOnce() -> i32) -> i32 {
    if dimension == THE_END { 0 } else { read() }
}

/// The cells a box reaches into.
fn cells([min, max]: [[f64; 3]; 2]) -> impl Iterator<Item = [i32; 3]> {
    let low = min.map(|c| c.floor() as i32);
    let high = max.map(|c| c.ceil() as i32);
    (low[0]..high[0]).flat_map(move |x| {
        (low[1]..high[1]).flat_map(move |y| (low[2]..high[2]).map(move |z| [x, y, z]))
    })
}

/// Whether a kind that is no living thing is in a mob's way.
fn is_obstacle(kind: &str) -> bool {
    matches!(kind, "minecraft:tnt" | "minecraft:falling_block")
        || kind.ends_with("minecart")
        || kind.ends_with("_boat")
        || kind.ends_with("_raft")
}

impl Place for Spot<'_> {
    fn has_collision(&self) -> bool {
        let [[x0, y0, z0], [x1, y1, z1]] = self.corners();
        self.level
            .has_collisions(self.host, [x0, y0, z0, x1, y1, z1])
            != Some(false)
    }

    fn has_liquid(&self) -> bool {
        cells(self.corners()).any(|cell| {
            let fluid = self.level.fluid_state(self.host, cell);
            fluid.is_some_and(|fluid| fluid.amount > 0)
        })
    }

    fn has_entity(&self) -> bool {
        let [min, max] = self.corners();
        let Some(found) = self.level.entities_in(self.host, min, max) else {
            return true;
        };
        found.into_iter().any(|entity| {
            self.host.living(entity).is_some()
                || kind_of(self.host, entity).is_some_and(|kind| is_obstacle(&kind))
        })
    }

    fn sky_light(&self) -> i32 {
        sky_light_in(self.level.dimension_id(), || self.light(LightLayer::Sky))
    }

    fn block_light(&self) -> i32 {
        self.light(LightLayer::Block)
    }

    fn sky_darkening(&self) -> i32 {
        self.level.get_sky_darken(self.host).unwrap_or(0)
    }

    fn is_thundering(&self) -> bool {
        self.level.is_thundering(self.host) == Some(true)
    }

    fn is_peaceful(&self) -> bool {
        self.level.difficulty(self.host) == Some("peaceful")
    }

    fn is_flat(&self) -> bool {
        let generator = self.level.generator_type(self.host);
        generator.is_some_and(|id| id.to_string() == "minecraft:flat")
    }

    fn is_bat_season(&self) -> bool {
        // The UTC date, as std knows no time zone. The original took the computer's local date;
        // a few hours' difference at the two ends of the season is accepted.
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let (month, day) =
            spawn_rules::month_and_day(now.map_or(0, |time| time.as_secs() / 86_400));
        spawn_rules::is_bat_season(month, day)
    }

    fn slime_size(&self) -> u32 {
        self.slime_size
    }

    fn is_nether(&self) -> bool {
        self.level.dimension() == DimensionKey::NETHER
    }

    fn biome(&self) -> String {
        let biome = self.level.biome_at(self.host, self.cell());
        biome.unwrap_or_default()
    }

    fn is_slime_chunk(&self) -> bool {
        let [x, _, z] = self.cell();
        let chunk = self.level.chunk_ref(self.host, [x >> 4, z >> 4]);
        chunk.is_some_and(|chunk| chunk.is_slime_chunk(self.host) == Some(true))
    }

    fn block_below(&self) -> String {
        let [x, y, z] = self.cell();
        let block = self.level.block(self.host, [x, y - 1, z]);
        block.map_or_else(String::new, |key| key.id(self.host).to_string())
    }

    fn player_distance(&self) -> Option<f64> {
        nearest_player(self.host, self.level, self.feet)
    }

    fn y(&self) -> i32 {
        self.cell()[1]
    }

    fn day_time(&self) -> i64 {
        self.level.day_time(self.host).unwrap_or(0)
    }

    fn is_enemy(&self, kind: &str) -> bool {
        self.host.entity_type_is_enemy(kind)
    }

    fn is_animal(&self, kind: &str) -> bool {
        self.host.entity_type_is_animal(kind)
    }
}

/// What a cage gives when its block goes: a shard of its mob with the first soul count of its
/// tier. The original does not write the special flag, so a wither skeleton cage gives a skeleton
/// shard.
fn given_back(cage: &Cage) -> Option<(Soul, u32)> {
    let filling = cage.filling.as_ref()?;
    let soul = Soul {
        mob: filling.soul.mob.clone(),
        special: false,
    };
    Some((soul, 32 << filling.tier))
}

/// The cage in a block entity's saved data.
fn saved(nbt: &Compound) -> Cage {
    Cage::load(&rekkit_core::hooks::ModBlockEntity {
        nbt: bridge::nbt(nbt),
        ..Default::default()
    })
}

/// The soul cage's block and block entity.
struct SoulCage;

#[mod_api::horizon_part]
impl BlockPart for SoulCage {
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        let signal = level.has_neighbor_signal(pos);
        let dimension = event.dimension.key().id();
        let mut list = live();
        let known = take(&mut list, dimension, pos);
        list.push(Live {
            dimension,
            pos,
            cage: known.and_then(|live| live.cage),
            signal: Some(signal),
        });
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SoulCage {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// Placed or loaded anew: whatever stood here before, its wait is over.
    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        // In single player the client's copy loads in the same process.
        if let HostSide::Server(_) = host {
            take(&mut live(), event.level.dimension_id(), event.pos);
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let dimension = game.level.dimension_id();
        let known = take(&mut live(), dimension, pos);
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let before = bridge::entity(&game, &entity);
        let stored = Cage::load(&before);
        let old_signal = stored.signal;
        let mut cage = current(stored, known);

        let near = cage.filling.is_some() && player_near(&game, pos);
        let wave = cage.tick(near);
        if let (Some(mut wave), Some(filling)) = (wave, &cage.filling) {
            run_wave(&mut game, pos, &filling.soul, filling.tier, &mut wave);
            cage.end_wave(&wave);
        }

        if cage.signal == old_signal {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            let mut after = before.clone();
            cage.save(&mut after);
            bridge::store(&game, &before, &after, &mut entity);
            *event.entity = (*entity).clone();
        }
        if cage.filling.is_some() {
            live().push(Live {
                dimension,
                pos,
                cage: Some(cage),
                signal: None,
            });
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        for name in SHOWN {
            if let Some(value) = event.entity.nbt.get(&name.into()) {
                sent.insert(name.into(), value.clone());
            }
        }
        Some(sent)
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if let Some((soul, souls)) = given_back(&saved(&event.entity.nbt)) {
            event.drops.extend(shard::stack_of(&soul, souls));
        }
    }
}

/// Attaches this module's parts. A block entity type's part is its blocks' `BlockPart` too:
/// attaching it to the block as well is refused, and the game does not start.
pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, SoulCage) {
        log::error!("{ID}: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(tier: u32) -> Cage {
        let mut cage = Cage::default();
        cage.fill("minecraft:skeleton", true, tier, false);
        cage
    }

    fn known(cage: Option<Cage>, signal: Option<bool>) -> Option<Live> {
        Some(Live {
            dimension: "minecraft:overworld",
            pos: [0; 3],
            cage,
            signal,
        })
    }

    /// Whether a mob may appear in the cage's next wave.
    fn makes_mobs(cage: &mut Cage) -> bool {
        let mut rng = XorShift64::new(7);
        cage.tick(true)
            .is_some_and(|mut wave| wave.next_try(CagePos(0, 64, 0), 0, &mut rng).is_some())
    }

    /// Open grass under a clear noon sky, with nothing in the way.
    struct Open {
        dimension: &'static str,
    }

    impl Place for Open {
        fn has_collision(&self) -> bool {
            false
        }
        fn has_liquid(&self) -> bool {
            false
        }
        fn has_entity(&self) -> bool {
            false
        }
        fn sky_light(&self) -> i32 {
            sky_light_in(self.dimension, || 15)
        }
        fn block_light(&self) -> i32 {
            0
        }
        fn sky_darkening(&self) -> i32 {
            0
        }
        fn is_thundering(&self) -> bool {
            false
        }
        fn is_peaceful(&self) -> bool {
            false
        }
        fn is_flat(&self) -> bool {
            false
        }
        fn is_bat_season(&self) -> bool {
            false
        }
        fn slime_size(&self) -> u32 {
            1
        }
        fn is_nether(&self) -> bool {
            false
        }
        fn biome(&self) -> String {
            self.dimension.to_owned()
        }
        fn is_slime_chunk(&self) -> bool {
            false
        }
        fn block_below(&self) -> String {
            "minecraft:grass_block".to_owned()
        }
        fn player_distance(&self) -> Option<f64> {
            None
        }
        fn y(&self) -> i32 {
            64
        }
        fn day_time(&self) -> i64 {
            6000
        }
        fn is_enemy(&self, _: &str) -> bool {
            false
        }
        fn is_animal(&self, _: &str) -> bool {
            false
        }
    }

    #[test]
    fn the_end_has_no_sky_light() {
        let mut rng = XorShift64::new(7);
        for (dimension, enderman, cow) in
            [(THE_END, true, false), ("minecraft:overworld", false, true)]
        {
            let place = Open { dimension };
            for tier in 1..=4 {
                for (kind, passes) in [("minecraft:enderman", enderman), ("minecraft:cow", cow)] {
                    let all = (0..50)
                        .all(|_| spawn_rules::may_spawn(kind, tier, &place, &mut rng) == passes);
                    assert!(all, "{kind} in {dimension}, tier {tier}");
                }
            }
        }
    }

    #[test]
    fn unloaded_cages_are_forgotten() {
        let at = |dimension, pos| Live {
            dimension,
            pos,
            cage: Some(filled(5)),
            signal: None,
        };
        let overworld = "minecraft:overworld";
        let mut list = vec![
            at(overworld, [-1, 64, 15]),
            at(overworld, [0, 64, 15]),
            at(THE_END, [-16, 64, 0]),
        ];
        forget_chunk(&mut list, overworld, [-1, 0]);
        let left: Vec<_> = list.iter().map(|live| (live.dimension, live.pos)).collect();
        assert_eq!(left, [(overworld, [0, 64, 15]), (THE_END, [-16, 64, 0])]);
        forget_level(&mut list, overworld);
        assert_eq!(list.len(), 1);
        assert!(take(&mut list, THE_END, [-16, 64, 0]).is_some());
        assert!(list.is_empty());
    }

    /// The cage as it comes back from its saved data.
    fn reloaded(cage: &Cage) -> Cage {
        let mut to = rekkit_core::hooks::ModBlockEntity::default();
        cage.save(&mut to);
        Cage::load(&to)
    }

    #[test]
    fn the_wait_goes_on_only_in_memory() {
        let cage = filled(5);
        let mut same = current(reloaded(&cage), known(Some(cage.clone()), None));
        assert!(same.tick(true).is_some());
        assert!(current(reloaded(&cage), None).tick(true).is_none());
    }

    #[test]
    fn another_cage_in_its_place_does_not_take_the_wait() {
        let old = known(Some(filled(5)), None);
        assert_eq!(current(Cage::default(), old), Cage::default());
        let old = known(Some(filled(5)), None);
        assert!(current(reloaded(&filled(4)), old).tick(true).is_none());
    }

    #[test]
    fn a_neighbours_signal_reaches_the_cage() {
        let cage = filled(5);
        for signal in [true, false] {
            let live = known(Some(cage.clone()), Some(signal));
            let mut now = current(reloaded(&cage), live);
            assert_eq!(now.signal, signal);
            assert_eq!(makes_mobs(&mut now), !signal);
        }
        assert!(current(reloaded(&cage), known(None, Some(true))).signal);
    }

    #[test]
    fn a_cage_gives_the_first_souls_of_its_tier_and_no_special_form() {
        assert_eq!(given_back(&Cage::default()), None);
        for (tier, souls) in [(1, 64), (2, 128), (3, 256), (4, 512), (5, 1024)] {
            let (soul, count) = given_back(&filled(tier)).unwrap();
            assert_eq!(soul.kind(), "minecraft:skeleton");
            assert_eq!(count, souls);
            assert_eq!(souls::shard::tier(count), tier);
        }
    }

    #[test]
    fn subclasses_count_for_their_parent_only() {
        assert_eq!(
            crowd_kinds("minecraft:spider"),
            ["minecraft:spider", "minecraft:cave_spider"]
        );
        assert_eq!(
            crowd_kinds("minecraft:cave_spider"),
            ["minecraft:cave_spider"]
        );
        assert_eq!(crowd_kinds("minecraft:slime").len(), 2);
        assert_eq!(crowd_kinds("minecraft:cow").len(), 2);
        assert_eq!(crowd_kinds("oxidized_shards:spawned_zombie").len(), 2);
    }

    #[test]
    fn a_box_reaches_into_these_cells() {
        let one: Vec<_> = cells([[0.2, 64.0, -0.8], [0.8, 65.0, -0.2]]).collect();
        assert_eq!(one, [[0, 64, -1]]);
        assert_eq!(cells([[-0.3, 64.0, 0.5], [0.3, 65.8, 1.1]]).count(), 8);
    }

    #[test]
    fn vehicles_lit_tnt_and_falling_blocks_are_in_the_way() {
        for kind in [
            "minecart",
            "chest_minecart",
            "oak_boat",
            "bamboo_raft",
            "tnt",
            "falling_block",
        ] {
            assert!(is_obstacle(&format!("minecraft:{kind}")), "{kind}");
        }
        for kind in ["item", "arrow", "experience_orb"] {
            assert!(!is_obstacle(&format!("minecraft:{kind}")), "{kind}");
        }
    }
}
