//! What an ore sets off when it goes: the ores around it are armed and zombified piglins turn on
//! the miner. Also frees the hellfish of a removed hellfish netherrack.
//!
//! How an ore went is told apart by position: the block parts note what a player or an explosion
//! is about to remove, and `block_changed` takes an ore that went without a note as removed by
//! something else. That hook can only read the world, so its work waits for the end of its level's
//! tick: an entity can only be made in the level the server ticks now.

use crate::settings::{EXPLOSION_CHANCE, EXPLOSION_CHANCE_OF, PIGLIN_RANGE};
use crate::{armed_ore, hellfish};
use mod_api::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

type Pos = [i32; 3];

/// Other blocks that act as nether ores, vanilla's quartz ore among them.
const TAG: &str = "rusty_nether_ores:acts_as_nether_ore";
const HELLFISH_NETHERRACK: &str = "rusty_nether_ores:hellfish_netherrack";
const PIGLIN: &str = "minecraft:zombified_piglin";
const FUSE_SOUND: &str = "minecraft:entity.tnt.primed";

/// How far a piglin that no miner angered looks for a player.
const SIGHT_RANGE: f64 = 16.0;
/// The most positions of each kind kept for one level between two of its ticks, as many as one `/fill` changes.
const QUEUE_KEPT: usize = 32_768;

/// The mod's ores: `rusty_nether_ores:nether_<name>_ore`.
const ORES: [&str; 32] = [
    "adamantium",
    "amber",
    "coal",
    "copper",
    "diamond",
    "emerald",
    "gold",
    "iridium",
    "iron",
    "lapis",
    "lead",
    "magnesium",
    "mithril",
    "nickel",
    "nikolite",
    "osmium",
    "peridot",
    "platinum",
    "redstone",
    "ruby",
    "rutile",
    "salt",
    "saltpeter",
    "sapphire",
    "silver",
    "steel",
    "sulfur",
    "tennantite",
    "tin",
    "titanium",
    "tungsten",
    "uranium",
];

// ---- the rules -------------------------------------------------------------

/// How an ore went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    Player {
        silk_touch: bool,
        fortune: u32,
    },
    Explosion,
    /// A command, a piston, a machine.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Anger {
    Calm,
    AtMiner,
    /// At the nearest player each piglin sees.
    AtNearest,
}

/// What an ore that went sets off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Effects {
    /// How many times each neighbour may be armed.
    checks: i32,
    anger: Anger,
}

/// The table of the spec's "Ore break order". `next` draws from 0 to its bound, not included.
fn ore_gone(cause: Cause, next: impl FnOnce(i32) -> i32) -> Effects {
    let (checks, anger) = match cause {
        Cause::Player {
            silk_touch: true, ..
        } => (0, Anger::Calm),
        Cause::Player { fortune: 0, .. } => (1, Anger::AtMiner),
        Cause::Player { fortune, .. } => (1 + next(fortune as i32), Anger::AtMiner),
        Cause::Explosion => (1, Anger::Calm),
        Cause::Other => (1, Anger::AtNearest),
    };
    Effects { checks, anger }
}

/// The 26 blocks around `pos`.
fn neighbours(pos: Pos) -> impl Iterator<Item = Pos> {
    (0..27).filter(|i| *i != 13).map(move |i| {
        [
            pos[0] + i / 9 - 1,
            pos[1] + i / 3 % 3 - 1,
            pos[2] + i % 3 - 1,
        ]
    })
}

/// Whether a neighbouring ore is armed, for a draw below [`EXPLOSION_CHANCE_OF`].
fn arms(draw: i32) -> bool {
    draw < EXPLOSION_CHANCE as i32
}

/// The box around the block at `pos` in which piglins turn angry.
fn anger_box(pos: Pos) -> [[f64; 3]; 2] {
    let pos = pos.map(f64::from);
    [
        pos.map(|c| c - PIGLIN_RANGE),
        pos.map(|c| c + 1.0 + PIGLIN_RANGE),
    ]
}

/// The box around both boxes.
fn around(a: [[f64; 3]; 2], b: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
    [
        std::array::from_fn(|i| a[0][i].min(b[0][i])),
        std::array::from_fn(|i| a[1][i].max(b[1][i])),
    ]
}

fn overlap(a: [[f64; 3]; 2], b: [[f64; 3]; 2]) -> bool {
    (0..3).all(|i| a[0][i] < b[1][i] && b[0][i] < a[1][i])
}

/// Those within [`SIGHT_RANGE`] of `from`, the nearest first.
fn nearest_first<T>(from: [f64; 3], those: impl IntoIterator<Item = (T, [f64; 3])>) -> Vec<T> {
    let mut near: Vec<(f64, T)> = those
        .into_iter()
        .map(|(one, at)| ((0..3).map(|i| (at[i] - from[i]).powi(2)).sum(), one))
        .filter(|(squared, _)| *squared < SIGHT_RANGE * SIGHT_RANGE)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, one)| one).collect()
}

// ---- what waits for the level's tick ----------------------------------------

/// What one level's changed blocks set off at the end of its tick.
#[derive(Debug, Default, PartialEq, Eq)]
struct Waiting {
    /// Where ores went by neither a player nor an explosion.
    ores: Vec<Pos>,
    /// Where hellfish netherrack went.
    hellfish: Vec<Pos>,
}

/// Adds `pos` unless there are too many already.
fn keep(queue: &mut Vec<Pos>, pos: Pos) {
    if queue.len() < QUEUE_KEPT {
        queue.push(pos);
    } else {
        log::debug!("too many blocks changed in one tick, {pos:?} sets nothing off");
    }
}

/// The breaks of late, by the id of their level.
#[derive(Default)]
struct Breaks {
    /// How the ore at each position is about to go. A break can still be cancelled, so these
    /// last only for the tick.
    notes: HashMap<(String, Pos), Cause>,
    /// Kept until the level ticks or closes.
    waiting: BTreeMap<String, Waiting>,
}

impl Breaks {
    /// Notes that an explosion destroys the ore. False when that is noted already: an ore of
    /// ours that is also in the tag has the block part twice.
    fn exploded(&mut self, level: &str, pos: Pos) -> bool {
        self.notes.insert((level.into(), pos), Cause::Explosion) != Some(Cause::Explosion)
    }

    /// An ore became another block.
    fn ore_changed(&mut self, level: String, pos: Pos) {
        let key = (level, pos);
        match self.notes.get(&key) {
            // `player_destroyed_block` comes next and takes the note.
            Some(Cause::Player { .. }) => {}
            Some(_) => {
                self.notes.remove(&key);
            }
            None => keep(&mut self.waiting.entry(key.0).or_default().ores, pos),
        }
    }

    fn hellfish_gone(&mut self, level: String, pos: Pos) {
        keep(&mut self.waiting.entry(level).or_default().hellfish, pos);
    }

    /// Gives out what waits in `level`; the other levels keep theirs.
    fn take(&mut self, level: &str) -> Waiting {
        self.waiting.remove(level).unwrap_or_default()
    }

    /// Ends the server's tick: a break noted in it has happened by now or never will.
    fn end_tick(&mut self) {
        self.notes.clear();
    }
}

/// Never held while the world is written: that calls these hooks again.
fn breaks() -> MutexGuard<'static, Breaks> {
    static BREAKS: OnceLock<Mutex<Breaks>> = OnceLock::new();
    BREAKS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

// ---- in the world ----------------------------------------------------------

struct Keys {
    ores: HashSet<BlockKey>,
    hellfish_netherrack: BlockKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// Whether `block` is one of our ores or, by `in_tag`, acts as one.
fn is_ore(block: BlockKey, in_tag: impl FnOnce(BlockKey) -> Option<bool>) -> bool {
    KEYS.get().is_some_and(|keys| keys.ores.contains(&block)) || in_tag(block) == Some(true)
}

/// A draw from the level's random, from 0 to `bound`, not included.
fn draw(host: &mut dyn ServerHost, level: LevelRef, bound: i32) -> Option<i32> {
    level
        .with_random(host, |random| random.next_int_bound(bound))?
        .ok()
}

/// Gives each ore around `pos` its chance to be armed.
fn arm_around(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    for neighbour in neighbours(pos) {
        let Some(block) = level.block(&*host, neighbour) else {
            continue;
        };
        if !is_ore(block, |block| host.block_in_tag(block, TAG)) {
            continue;
        }
        let armed = draw(host, level, EXPLOSION_CHANCE_OF as i32).is_some_and(arms)
            && armed_ore::arm(host, level, neighbour);
        if armed {
            let at = pos.map(|c| f64::from(c) + 0.5);
            level.play_sound(host, FUSE_SOUND, at, SoundSource::Blocks, 1.0, 1.0);
        }
    }
}

/// Turns the zombified piglins around any of `places` on `miner`, or each on the nearest player
/// it sees.
fn anger(host: &mut dyn ServerHost, level: LevelRef, places: &[Pos], miner: Option<LivingRef>) {
    let boxes: Vec<_> = places.iter().copied().map(anger_box).collect();
    let Some([min, max]) = boxes.iter().copied().reduce(around) else {
        return;
    };
    for entity in level.entities_in(&*host, min, max).unwrap_or_default() {
        let is_piglin = entity
            .kind(&*host)
            .is_some_and(|kind| kind.id(&*host) == PIGLIN);
        if !is_piglin {
            continue;
        }
        let in_reach = entity
            .bounding_box(&*host)
            .is_some_and(|body| boxes.iter().any(|&reach| overlap(body, reach)));
        let Some(mob) = host.mob(entity).filter(|_| in_reach) else {
            continue;
        };
        let target = miner.or_else(|| nearest_seen(&*host, level, mob));
        if let Some(target) = target
            && !mob.set_target(host, Some(target))
        {
            log::debug!("a zombified piglin does not take {target:?} as its target");
        }
    }
}

/// The nearest player `mob` sees and could hurt.
fn nearest_seen(host: &dyn Host, level: LevelRef, mob: MobRef) -> Option<LivingRef> {
    let from = mob.entity().position(host)?;
    let players = level
        .online_players(host)?
        .into_iter()
        .filter_map(|player| {
            let safe = matches!(
                player.game_mode(host),
                Some(GameMode::Creative | GameMode::Spectator)
            );
            let living = host.living(player.entity())?;
            let hunted = !safe && living.alive(host) != Some(false);
            hunted.then_some((living, player.entity().position(host)?))
        });
    nearest_first(from, players)
        .into_iter()
        .find(|player| mob.living().has_line_of_sight(host, player.entity()) == Some(true))
}

/// Notes on every ore how it is about to go.
struct Ore;

#[mod_api::horizon_part]
impl BlockPart for Ore {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        // A machine's fake player is only found as the acting one.
        let player = host
            .acting_player()
            .or_else(|| event.player_ref(&*host))?
            .entity();
        let level = player.level(&*host)?.dimension().id(&*host)?;
        let enchantments = event.tool.map(ItemStack::enchantments).unwrap_or_default();
        let enchanted = |id: &str| {
            enchantments
                .iter()
                .find(|(name, _)| name == id)
                .map_or(0, |(_, level)| *level)
        };
        let cause = Cause::Player {
            silk_touch: enchanted("minecraft:silk_touch") > 0,
            fortune: enchanted("minecraft:fortune"),
        };
        breaks().notes.insert((level, event.pos), cause);
        None
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if !breaks().exploded(event.explosion.dimension, pos) {
            return;
        }
        let Some(level) = host.level(event.explosion.dimension) else {
            return;
        };
        let effects = ore_gone(Cause::Explosion, |_| 0);
        for _ in 0..effects.checks {
            arm_around(host, level, pos);
        }
    }
}

// ---- hooks -----------------------------------------------------------------

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let ores: HashSet<BlockKey> = ORES
        .iter()
        .map(|name| r.block_key(&format!("rusty_nether_ores:nether_{name}_ore")))
        .collect();
    for &ore in &ores {
        r.block_part(ore, Ore);
    }
    r.block_part_tag(TAG, Ore);
    let _ = KEYS.set(Keys {
        ores,
        hellfish_netherrack: r.block_key(HELLFISH_NETHERRACK),
    });
}

/// The ore a player mined is gone, in creative too.
pub fn player_destroyed_block(host: &mut dyn ServerHost, event: &mut PlayerDestroyedBlockEvent) {
    let Some(player) = host.acting_player() else {
        return;
    };
    let Some(level) = player.entity().level(&*host) else {
        return;
    };
    let Some(dimension) = level.dimension().id(&*host) else {
        return;
    };
    let Some(cause) = breaks().notes.remove(&(dimension, event.pos)) else {
        return;
    };
    let effects = ore_gone(cause, |bound| draw(host, level, bound).unwrap_or(0));
    if effects.anger == Anger::AtMiner
        && let Some(miner) = host.living(player.entity())
    {
        anger(host, level, &[event.pos], Some(miner));
    }
    for _ in 0..effects.checks {
        arm_around(host, level, event.pos);
    }
}

pub fn block_changed(level: &dyn LevelHost, event: &mut BlockChangedEvent) {
    let old = event.old.block();
    if old == event.new.block() {
        return;
    }
    let dimension = || event.dimension.key().to_string();
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    if KEYS
        .get()
        .is_some_and(|keys| keys.hellfish_netherrack == old)
    {
        breaks().hellfish_gone(dimension(), pos);
    } else if is_ore(old, |block| level.block_in_tag(block, TAG)) {
        breaks().ore_changed(dimension(), pos);
    }
}

/// Sets off what the changed blocks of `level` left waiting, now that it is the level in place.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(dimension) = level.dimension().id(&*host) else {
        return;
    };
    let Waiting { mut ores, hellfish } = breaks().take(&dimension);
    // What was unloaded since then sets nothing off.
    for pos in hellfish {
        if level.is_loaded(&*host, pos) {
            hellfish::release(host, level, pos);
        }
    }
    ores.retain(|&pos| level.is_loaded(&*host, pos));
    let mut angering = Vec::new();
    for &pos in &ores {
        let effects = ore_gone(Cause::Other, |_| 0);
        for _ in 0..effects.checks {
            arm_around(host, level, pos);
        }
        if effects.anger == Anger::AtNearest {
            angering.push(pos);
        }
    }
    anger(host, level, &angering, None);
}

/// Forgets the notes at the end of the server's tick.
pub fn server_tick(event: &ServerTickEvent<'_>) {
    if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
        breaks().end_tick();
    }
}

/// Drops what waits for a tick the closed level will not have.
pub fn level_unload(event: &LevelUnloadEvent<'_>) {
    breaks().take(event.dimension);
}

/// Forgets the closed world's breaks.
pub fn server_stopped() {
    *breaks() = Breaks::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    const NETHER: &str = "minecraft:the_nether";
    const OVERWORLD: &str = "minecraft:overworld";
    const POS: Pos = [4, 50, -7];

    fn mined(silk_touch: bool, fortune: u32) -> Cause {
        Cause::Player {
            silk_touch,
            fortune,
        }
    }

    fn effects(checks: i32, anger: Anger) -> Effects {
        Effects { checks, anger }
    }

    fn no_draw(_: i32) -> i32 {
        panic!("nothing to draw")
    }

    #[test]
    fn a_mined_ore_arms_once_and_angers_at_the_miner() {
        let gone = ore_gone(mined(false, 0), no_draw);
        assert_eq!(gone, effects(1, Anger::AtMiner));
    }

    #[test]
    fn fortune_arms_up_to_its_level_times() {
        for fortune in 1..=3 {
            for drawn in 0..fortune {
                let gone = ore_gone(mined(false, fortune as u32), |bound| {
                    assert_eq!(bound, fortune);
                    drawn
                });
                assert_eq!(gone, effects(1 + drawn, Anger::AtMiner));
            }
        }
    }

    #[test]
    fn silk_touch_sets_nothing_off() {
        for fortune in [0, 3] {
            let gone = ore_gone(mined(true, fortune), no_draw);
            assert_eq!(gone, effects(0, Anger::Calm));
        }
    }

    #[test]
    fn an_explosion_arms_and_angers_no_one() {
        let gone = ore_gone(Cause::Explosion, no_draw);
        assert_eq!(gone, effects(1, Anger::Calm));
    }

    #[test]
    fn anything_else_arms_and_angers_without_a_miner() {
        let gone = ore_gone(Cause::Other, no_draw);
        assert_eq!(gone, effects(1, Anger::AtNearest));
    }

    #[test]
    fn the_neighbours_are_the_26_around_it() {
        let found: HashSet<Pos> = neighbours(POS).collect();
        assert_eq!(found.len(), 26);
        assert!(!found.contains(&POS));
        assert!(
            found
                .iter()
                .all(|n| (0..3).all(|i| (n[i] - POS[i]).abs() <= 1))
        );
    }

    #[test]
    fn arms_75_in_1000() {
        let armed = (0..EXPLOSION_CHANCE_OF as i32).filter(|&d| arms(d)).count();
        assert_eq!((armed, EXPLOSION_CHANCE_OF), (75, 1000));
    }

    #[test]
    fn angers_32_blocks_each_way() {
        let reach = anger_box([0, 50, 0]);
        assert_eq!(reach, [[-32.0, 18.0, -32.0], [33.0, 83.0, 33.0]]);
        let piglin = |x: f64| [[x - 0.3, 50.0, 0.2], [x + 0.3, 51.95, 0.8]];
        assert!(overlap(piglin(28.5), reach) && overlap(piglin(33.2), reach));
        assert!(!overlap(piglin(33.4), reach) && !overlap(piglin(44.5), reach));
        assert!(overlap(piglin(-32.2), reach) && !overlap(piglin(-32.4), reach));
    }

    #[test]
    fn several_ores_share_one_search() {
        let both = around(anger_box([0, 0, 0]), anger_box([100, -5, 3]));
        assert_eq!(both, [[-32.0, -37.0, -32.0], [133.0, 33.0, 36.0]]);
    }

    #[test]
    fn the_nearest_player_within_16_comes_first() {
        let players = [
            ("far", [16.0, 0.0, 0.0]),
            ("second", [0.0, 15.9, 0.0]),
            ("first", [3.0, 0.0, -3.0]),
        ];
        assert_eq!(nearest_first([0.0; 3], players), ["first", "second"]);
    }

    #[test]
    fn an_ore_that_goes_without_a_note_waits() {
        let mut breaks = Breaks::default();
        breaks.ore_changed(NETHER.into(), POS);
        breaks.hellfish_gone("minecraft:overworld".into(), POS);
        let nether = breaks.take(NETHER);
        assert_eq!(nether.ores, [POS]);
        assert!(nether.hellfish.is_empty());
    }

    #[test]
    fn taking_one_levels_queue_leaves_the_others() {
        let mut breaks = Breaks::default();
        breaks.hellfish_gone(NETHER.into(), POS);
        breaks.ore_changed(NETHER.into(), POS);
        breaks.hellfish_gone(OVERWORLD.into(), POS);
        assert_eq!(breaks.take(OVERWORLD).hellfish, [POS]);
        assert_eq!(breaks.take(OVERWORLD), Waiting::default());
        // The end of the server's tick does not take what the Nether has yet to do.
        breaks.end_tick();
        let nether = breaks.take(NETHER);
        assert_eq!((nether.ores, nether.hellfish), (vec![POS], vec![POS]));
        assert!(breaks.waiting.is_empty());
    }

    #[test]
    fn a_mined_ore_is_left_to_the_players_hook() {
        let mut breaks = Breaks::default();
        let key = (NETHER.to_string(), POS);
        breaks.notes.insert(key.clone(), mined(false, 2));
        breaks.ore_changed(NETHER.into(), POS);
        assert_eq!(breaks.notes.remove(&key), Some(mined(false, 2)));
        assert!(breaks.waiting.is_empty());
    }

    #[test]
    fn an_explosion_counts_once_for_each_ore() {
        let mut breaks = Breaks::default();
        assert!(breaks.exploded(NETHER, POS));
        assert!(!breaks.exploded(NETHER, POS));
        breaks.ore_changed(NETHER.into(), POS);
        assert!(breaks.waiting.is_empty());
        // Another ore put there in the same tick is a new one.
        assert!(breaks.exploded(NETHER, POS));
    }

    #[test]
    fn a_note_is_for_its_level_and_its_tick() {
        let mut breaks = Breaks::default();
        breaks.exploded(NETHER, POS);
        breaks.ore_changed(OVERWORLD.into(), POS);
        assert_eq!(breaks.take(OVERWORLD).ores, [POS]);
        breaks.end_tick();
        breaks.ore_changed(NETHER.into(), POS);
        assert_eq!(breaks.take(NETHER).ores, [POS]);
    }

    #[test]
    fn the_queue_is_bounded() {
        let mut queue = vec![POS; QUEUE_KEPT - 1];
        keep(&mut queue, POS);
        keep(&mut queue, POS);
        assert_eq!(queue.len(), QUEUE_KEPT);
    }

    #[test]
    fn lists_every_ore_of_the_mod() {
        let blocks = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/data/rusty_nether_ores/horizon/block"
        );
        let mut found: Vec<String> = std::fs::read_dir(blocks)
            .unwrap()
            .filter_map(|file| {
                let name = file.unwrap().file_name().into_string().unwrap();
                let ore = name.strip_prefix("nether_")?.strip_suffix("_ore.json")?;
                Some(ore.to_owned())
            })
            .collect();
        found.sort();
        assert_eq!(found, ORES);
    }
}
