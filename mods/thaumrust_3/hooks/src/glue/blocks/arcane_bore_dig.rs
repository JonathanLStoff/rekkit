//! The arcane bore's work in the game: it digs, hands out what it dug, wears and mends its tools, and shows its
//! players what it digs. `arcane_bore` calls [`tick`] from the bore's own tick.

use std::sync::Mutex;

use mod_api::*;
use rekkit_core::side::Direction;
use rekkit_hooks::{Game, game::face};
use tc::arcane_bore::{
    FACING, FORTUNE, PICKAXE_SLOT, Stats, WAND_SLOT, base_pos, beside, level_of, turn_pitch,
};
use tc::arcane_bore_base::FACING as BASE_FACING;
use tc::arcane_bore_dig::{
    CHARGE, CHARGING, CORE_PICKAXE, Digger, FRUGAL, MEND, REPAIR, RUMBLE, RUMBLE_SPREAD,
    RUMBLE_VOLUME, SILK_TOUCH, UNBREAKING, charge_period, cluster_chance, cluster_of, dig_ticks,
    mend_period, spared, throw, wand_wears,
};
use tc::aspects::table::Facts;
use tc::items::core_pickaxe::mined;
use tc::net::{BORE_RANGE, Message};

use super::held::{self, Queue};
use crate::glue::aspect_table::GameFacts;
use crate::glue::client::particle_bore;
use crate::glue::{aura, lying_item, net};

/// The bores a wand was used on. The side may be the one they had, which the block does not tell. One that is gone
/// before its tick stays here, and does nothing to a new bore, which has no target yet.
static TURNED: Mutex<Queue<()>> = Mutex::new(Queue::new());

/// A wand turned the bore at `pos`: it starts anew in its next tick.
pub fn turned(dimension: &str, pos: [i32; 3]) {
    held::lock(&TURNED).push_new(dimension, pos, ());
}

/// Whether a wand was used on the bore at `pos` since its last tick.
fn was_turned(dimension: &str, pos: [i32; 3]) -> bool {
    let turned = held::lock(&TURNED).take(dimension, |at| at == pos);
    !turned.is_empty()
}

pub fn register(_r: &mut dyn Registrar) {}

/// A bore in one of its ticks.
pub struct Bore {
    pub pos: [i32; 3],
    pub facing: Direction,
    pub hung: bool,
    /// It has power and two good tools.
    pub running: bool,
    /// Whether the right tool is in each slot.
    pub tools: [bool; 2],
}

impl Bore {
    /// The place before its head.
    fn mouth(&self) -> [i32; 3] {
        beside(self.pos, self.facing)
    }

    /// Where it asks the aura for vis.
    fn spot(&self) -> [f64; 3] {
        self.pos.map(f64::from)
    }
}

/// The side that a state's property names.
pub fn side_named(name: Option<&str>) -> Option<Direction> {
    let name = name?;
    let mut sides = Direction::ALL.into_iter();
    sides.find(|side| tc::crystal_cluster::facing_name(*side) == name)
}

/// One tick. `memory` is the bore's `Digger`, `items` its slots; true if either changed.
pub fn tick(
    game: &mut Game,
    bore: &Bore,
    items: &mut [Option<ItemStack>],
    memory: &mut Vec<i32>,
) -> bool {
    let mut digger = Digger::load(memory).unwrap_or_else(|| Digger::new(bore.facing));
    digger.face(bore.facing);
    if was_turned(game.host.dimension(), bore.pos) {
        digger.turn(bore.facing);
    }
    let mut changed = false;
    if digger.swing() && bore.running {
        changed |= work(game, bore, &mut digger, items);
    }
    changed |= mend(game, bore, items);
    let numbers = digger.save();
    if *memory != numbers {
        *memory = numbers;
        changed = true;
    }
    changed
}

/// `dig`, on the server; true if the tools changed.
fn work(
    game: &mut Game,
    bore: &Bore,
    digger: &mut Digger,
    items: &mut [Option<ItemStack>],
) -> bool {
    let roll = below(game, RUMBLE_SPREAD);
    if digger.rumbles(roll) {
        let pitch = turn_pitch(chance(game));
        game.play_sound(RUMBLE, middle(bore.pos), RUMBLE_VOLUME, pitch);
    }
    if !digger.waited() {
        return false;
    }
    let target = digger.take_target();
    if let Some(target) = target {
        // What it dug may be gone or changed since: the tools wear all the same.
        let there = solid(game, target).is_some();
        if there {
            hand_out(game, bore, target, items);
        }
        wear(game, items);
        if there {
            game.level.remove_block(game.host, target, false);
        }
    }
    aim(game, bore, digger, items);
    target.is_some()
}

/// `findNextBlockToDig`.
fn aim(game: &mut Game, bore: &Bore, digger: &mut Digger, items: &[Option<ItemStack>]) {
    let stats = Stats::of(
        &enchantments(items, WAND_SLOT),
        &enchantments(items, PICKAXE_SLOT),
    );
    // Most of what it looks at is the same few blocks.
    let mut last: Option<(BlockState, Option<f32>)> = None;
    let found = digger.search(bore.mouth(), stats.area, |pos| {
        let state = game.level.block_state(&*game.host, pos)?;
        if let Some((known, hardness)) = last
            && known == state
        {
            return hardness;
        }
        let hardness = hardness(&*game.host, state);
        last = Some((state, hardness));
        hardness
    });
    let Some((mut target, mut hardness)) = found else {
        return;
    };
    // The original asks this of every block it finds; one refusal is enough here, the next tick asks again.
    if !aura::draw_vis(game.host, bore.spot(), digger.price(), true) {
        return;
    }
    // A block in the way is dug instead.
    let (from, to) = (middle(bore.mouth()), middle(target));
    let hit = game
        .level
        .clip(&*game.host, from, to, ClipBlock::Collider, ClipFluid::None);
    if let Some(hit) = hit.filter(|hit| !hit.miss)
        && let Some(nearer) = solid(game, hit.block)
    {
        (target, hardness) = (hit.block, nearer);
    }
    digger.aim(target, dig_ticks(hardness, stats.speed));
    let message = Message::BoreDig {
        at: bore.pos,
        dig: relative(bore.pos, target),
    };
    net::to_near(game.host, game.level, bore.spot(), BORE_RANGE, &message);
}

/// The hardness of the block at `pos` if the bore can dig it.
fn solid(game: &Game, pos: [i32; 3]) -> Option<f32> {
    let state = game.level.block_state(&*game.host, pos)?;
    hardness(&*game.host, state)
}

/// Not for air, fluids and all else without collision, nor for what cannot be broken.
fn hardness(host: &dyn Host, state: BlockState) -> Option<f32> {
    let states = host.block_states();
    let hardness = states.destroy_speed(state)?;
    let solid = match states.collision(state)? {
        StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes) => !boxes.is_empty(),
        _ => true,
    };
    (solid && hardness > -1.0).then_some(hardness)
}

/// Gives what the block at `target` drops, and what lies around it, to the inventory before the base; the rest is
/// thrown out there.
fn hand_out(game: &mut Game, bore: &Bore, target: [i32; 3], items: &[Option<ItemStack>]) {
    let pickaxe = enchantments(items, PICKAXE_SLOT);
    let fortune = Stats::of(&enchantments(items, WAND_SLOT), &pickaxe).fortune;
    let silk = level_of(&pickaxe, SILK_TOUCH) > 0;
    let Some(tool) = items.get(PICKAXE_SLOT).and_then(Option::as_ref) else {
        return;
    };
    let core = game.item_id(tool.item()) == CORE_PICKAXE;
    let tool = looting(tool, silk, fortune);

    // Before the block goes, so that the clients still know what it was.
    let message = Message::BoreDug {
        at: bore.pos,
        dig: relative(bore.pos, target),
    };
    net::to_near(game.host, game.level, bore.spot(), BORE_RANGE, &message);

    let seeks = core && !silk;
    let ore = if seeks {
        ore_cluster(game, target)
    } else {
        None
    };
    let drops = game.level.block_drops(game.host, target, Some(&tool), None);
    let drops = match drops {
        Ok(drops) => drops.unwrap_or_default(),
        Err(error) => {
            log::error!("an arcane bore got no drops at {target:?}: {error:?}");
            Vec::new()
        }
    };
    let lucky = ore.is_some() && chance(game) <= cluster_chance(fortune);
    let mut drops = dug_up(drops, ore, lucky);
    for stack in pick_up(game, target) {
        let cluster = if seeks { clustered(game, &stack) } else { None };
        let lucky = cluster.is_some() && chance(game) <= cluster_chance(fortune);
        drops.push(cluster.filter(|_| lucky).unwrap_or(stack));
    }

    let base = base_pos(bore.pos, bore.hung);
    let Some(out) = side_named(game.native_block_property(base, BASE_FACING).as_deref()) else {
        return;
    };
    let chest = beside(base, out);
    let way = throw(bore.pos, bore.hung, out);
    let side = face(out.opposite());
    for stack in drops {
        let stack = game.stack(&stack);
        let Some(rest) = game.native_insert_item(chest, side, stack) else {
            continue;
        };
        let Some(rest) = game.engine(&rest) else {
            continue;
        };
        let [x, y, z] = way.at;
        let level = game.level;
        let thrown = level.spawn_item_with_motion(game.host, x, y, z, rest, way.motion, 0);
        if let Err(error) = thrown {
            log::error!("an arcane bore could not throw an item: {error:?}");
        }
    }
}

/// The pickaxe as it digs: with the higher fortune of both tools. A block that gives itself to silk touch ignores it.
fn looting(pickaxe: &ItemStack, silk: bool, fortune: u32) -> ItemStack {
    let mut levels = Compound::default();
    if silk {
        levels.insert(SILK_TOUCH.into(), Tag::Int(1));
    }
    if fortune > 0 {
        levels.insert(FORTUNE.into(), Tag::Int(fortune.cast_signed()));
    }
    let mut tool = pickaxe.clone();
    let patch = [("minecraft:enchantments".into(), Tag::Compound(levels))].into();
    if let Err(error) = tool.apply_components(&patch) {
        log::error!("an arcane bore's pickaxe took no fortune: {error:?}");
    }
    tool
}

/// Takes the items that lie within a block of `target`.
fn pick_up(game: &mut Game, target: [i32; 3]) -> Vec<ItemStack> {
    let min = target.map(|v| f64::from(v) - 1.0);
    let max = target.map(|v| f64::from(v) + 2.0);
    let level = game.level;
    let near = level.entities_in(&*game.host, min, max).unwrap_or_default();
    let mut taken = Vec::new();
    for entity in near {
        if let Some(item) = game.host.item_entity(entity)
            && let Some(stack) = item.stack(&*game.host)
            && lying_item::remove(game.host, item)
        {
            taken.push(stack);
        }
    }
    taken
}

/// The one cluster that may be in the block at `target`. By the block and its tags, as for the pickaxe in hand.
fn ore_cluster(game: &Game, target: [i32; 3]) -> Option<ItemStack> {
    let ore = game.level.block_state(&*game.host, target)?.block();
    let cluster = cluster_of(&ore.id(&*game.host), |tag| {
        game.host.block_in_tag(ore, tag) == Some(true)
    })?;
    ItemStack::new(game.key(cluster)?, 1)
}

/// What a dug block gives: with luck the one `cluster` for all its drops, whatever the Fortune made of them.
fn dug_up<T>(drops: Vec<T>, cluster: Option<T>, lucky: bool) -> Vec<T> {
    let found = cluster.filter(|_| lucky && !drops.is_empty());
    mined(drops, found)
}

/// As many clusters as `stack`, which lay beside the dug block, is ore blocks.
fn clustered(game: &Game, stack: &ItemStack) -> Option<ItemStack> {
    let id = game.item_id(stack.item());
    let cluster = lying_cluster(&id, |tag| GameFacts(&*game.host).in_tag(&id, tag))?;
    ItemStack::new(game.key(cluster)?, stack.count())
}

/// The cluster of an ore block that lies there as an item. Not of raw metal: one ore may have given many of it.
fn lying_cluster(item: &str, in_tag: impl Fn(&str) -> bool) -> Option<&'static str> {
    if item.starts_with("minecraft:raw_") {
        return None;
    }
    cluster_of(item, |tag| tag.starts_with("c:ores/") && in_tag(tag))
}

/// One use of each tool. The bore stops before the last, so neither breaks.
fn wear(game: &mut Game, items: &mut [Option<ItemStack>]) {
    let frugal = level_of(&enchantments(items, WAND_SLOT), FRUGAL);
    let wand = wand_wears(frugal, chance(game));
    for (slot, wears) in [(WAND_SLOT, wand), (PICKAXE_SLOT, true)] {
        let unbreaking = level_of(&enchantments(items, slot), UNBREAKING);
        let roll = below(game, unbreaking.cast_signed().saturating_add(1));
        if let Some(tool) = items.get_mut(slot).and_then(Option::as_mut)
            && wears
            && !spared(unbreaking, roll)
        {
            tool.set_damage(tool.damage() + 1);
        }
    }
}

/// Charging mends the wand and Repair the pickaxe, for 1 vis each time; without power too.
fn mend(game: &mut Game, bore: &Bore, items: &mut [Option<ItemStack>]) -> bool {
    let now = game.game_time();
    let [wand, pickaxe] = [
        charge_period(level_of(&enchantments(items, WAND_SLOT), CHARGING)),
        mend_period(level_of(&enchantments(items, PICKAXE_SLOT), REPAIR)),
    ];
    let mut changed = false;
    for (slot, period, gain) in [(WAND_SLOT, wand, CHARGE), (PICKAXE_SLOT, pickaxe, MEND)] {
        let due = bore.tools[slot] && period.is_some_and(|period| now % period == 0);
        if let Some(tool) = items.get_mut(slot).and_then(Option::as_mut)
            && due
            && tool.damage() > 0
            && aura::draw_vis(game.host, bore.spot(), 1, true)
        {
            tool.set_damage(tool.damage().saturating_sub(gain));
            changed = true;
        }
    }
    changed
}

fn enchantments(items: &[Option<ItemStack>], slot: usize) -> Vec<(String, u32)> {
    let stack = items.get(slot).and_then(Option::as_ref);
    stack.map(ItemStack::enchantments).unwrap_or_default()
}

fn middle(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|v| f64::from(v) + 0.5)
}

/// `pos` as the messages give it, from the bore. It never digs farther than 65 blocks.
fn relative(bore: [i32; 3], pos: [i32; 3]) -> [i8; 3] {
    std::array::from_fn(|axis| (pos[axis] - bore[axis]) as i8)
}

/// A random number in 0..1 from the level.
fn chance(game: &mut Game) -> f32 {
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_float());
    roll.unwrap_or(0.5)
}

/// A random number from 0 to one less than `bound`.
fn below(game: &mut Game, bound: i32) -> i32 {
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    roll.and_then(Result::ok).unwrap_or(0)
}

/// The client hears that the bore at `at` dug a block: its sound, and crumbs that fly to the bore.
pub fn dug(host: &mut dyn ClientHost, at: [i32; 3], dig: [i8; 3]) {
    let pos = std::array::from_fn(|axis| at[axis] + i32::from(dig[axis]));
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let facing = level.block_property(&*host, at, FACING);
    let (Some(state), Some(facing)) = (
        level.block_state(&*host, pos),
        side_named(facing.as_deref()),
    ) else {
        return;
    };
    if let Some(kind) = host.block_states().sound(state) {
        let mut sound = SoundPlay::at(&kind.break_sound, SoundSource::Blocks, middle(pos));
        sound.volume = (kind.volume + 1.0) / 2.0;
        sound.pitch = kind.pitch * 0.8;
        host.play_local_sound(&sound, 0);
    }
    particle_bore::bore_dig(host, pos, state, beside(at, facing));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_ore_gives_one_cluster_whatever_it_drops() {
        let drops = vec![("raw_copper", 5), ("raw_copper", 3)];
        let cluster = Some(("cluster", 1));
        assert_eq!(dug_up(drops.clone(), cluster, true), [("cluster", 1)]);
        assert_eq!(dug_up(drops.clone(), cluster, false), drops);
        assert_eq!(dug_up(drops.clone(), None, true), drops);
        // What drops nothing has no cluster either.
        assert_eq!(dug_up(Vec::new(), cluster, true), []);
    }

    #[test]
    fn ore_blocks_that_lie_there_are_ores_and_raw_metal_is_not() {
        let none = |_: &str| false;
        let iron = Some("thaumrust_3:native_iron_cluster");
        assert_eq!(lying_cluster("minecraft:iron_ore", none), iron);
        assert_eq!(lying_cluster("minecraft:raw_iron", none), None);
        assert!(lying_cluster("other:tin_ore", |tag| tag == "c:ores/tin").is_some());
        let raw = |tag: &str| tag == "c:raw_materials/tin";
        assert_eq!(lying_cluster("other:raw_tin", raw), None);
    }

    #[test]
    fn a_wand_starts_only_its_own_bore_anew_and_once() {
        const LEVEL: &str = "test:turned";
        turned(LEVEL, [1, 64, 0]);
        turned(LEVEL, [1, 64, 0]);
        assert!(!was_turned(LEVEL, [2, 64, 0]));
        assert!(!was_turned("test:other", [1, 64, 0]));
        assert!(was_turned(LEVEL, [1, 64, 0]));
        assert!(!was_turned(LEVEL, [1, 64, 0]));
    }
}
