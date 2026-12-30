//! What aura nodes do by themselves (`AuraWorldTicker`, `AuraCalculationThread`):
//! exchange vis, pull each other, merge, and regain vis.
//!
//! The caller runs [`tick`] once per server tick for each level and sends the
//! players what the returned [`Update`] lists. Flux events are not part of it:
//! see [`super::flux::roll_event`].

use std::collections::BTreeSet;

use rekkit_core::util::XorShift64;

use super::flux::{flux_change, random_flux, type_flux};
use super::node::{AuraNode, AuraNodes, NodeChange};
use crate::aspects::{aspect::Aspect, list::AspectList};

/// Each node updates once in this many ticks.
pub const UPDATE_TICKS: u64 = 20;

/// A node below its base regains 1 vis in this many ticks. The original has no
/// such regeneration.
pub const AURA_REGEN_TICKS: u64 = 1200;

/// Nodes pull each other only when their squared distance is above this.
const PULL_MIN_SQ: f64 = 0.25;

/// Nodes merge up to this squared distance.
const MERGE_MAX_SQ: f64 = 0.3_f32 as f64;

/// One in this many pulls gives the pulled node 1 `Motion` flux.
const MOTION_FLUX_ODDS: u64 = 25;

/// 1 vis that went from one node to another, for the effect between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transfer {
    pub from: [f64; 3],
    pub to: [f64; 3],
}

/// What the players have to be told after an update.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Update {
    pub transfers: Vec<Transfer>,
    /// Nodes that still exist and have another level, base, position or flux.
    pub changed: BTreeSet<u32>,
    /// Nodes that merged into another one.
    pub deleted: Vec<u32>,
}

impl Update {
    fn change(&mut self, nodes: &mut AuraNodes, key: u32, change: &NodeChange) {
        if *change != NodeChange::default() && nodes.change(key, change) {
            self.changed.insert(key);
        }
    }

    fn delete(&mut self, nodes: &mut AuraNodes, key: u32) -> Option<AuraNode> {
        let node = nodes.delete(key)?;
        self.changed.remove(&key);
        self.deleted.push(key);
        Some(node)
    }
}

/// Updates the nodes in loaded chunks whose turn it is. `tick` has to go up by 1
/// per call. `biome` gives the aspect of the biome at a position.
pub fn tick(
    nodes: &mut AuraNodes,
    tick: u64,
    rng: &mut XorShift64,
    loaded: impl Fn(i32, i32) -> bool,
    biome: impl Fn([f64; 3]) -> Aspect,
) -> Update {
    let due: Vec<u32> = nodes
        .iter()
        .map(|node| node.key)
        .filter(|&key| is_turn(key, tick, UPDATE_TICKS))
        .collect();
    let mut update = Update::default();
    for key in due {
        // An earlier node of this tick can have moved this one or merged with it.
        let Some(node) = nodes.get(key) else {
            continue;
        };
        let (x, z) = node.chunk();
        if !loaded(x, z) {
            continue;
        }
        update_node(nodes, key, rng, &loaded, &biome, &mut update);
        if is_turn(key, tick, AURA_REGEN_TICKS) {
            regenerate(nodes, key, &mut update);
        }
    }
    update
}

/// Whether a node has its turn in this tick; the keys spread the nodes evenly.
fn is_turn(key: u32, tick: u64, period: u64) -> bool {
    tick.wrapping_add(u64::from(key)).is_multiple_of(period)
}

/// Gives a node below its base 1 vis.
fn regenerate(nodes: &mut AuraNodes, key: u32, update: &mut Update) {
    if nodes.get(key).is_some_and(|node| node.level < node.base) {
        update.change(nodes, key, &NodeChange::level(1));
    }
}

/// One node's update (`updateNode`): flux from its type and from being overfull,
/// then what it does with each neighbour in a loaded chunk.
fn update_node(
    nodes: &mut AuraNodes,
    key: u32,
    rng: &mut XorShift64,
    loaded: &impl Fn(i32, i32) -> bool,
    biome: &impl Fn([f64; 3]) -> Aspect,
    update: &mut Update,
) {
    let Some(node) = nodes.get(key) else {
        return;
    };
    let aspect = biome(node.pos);
    let from_type = type_flux(rng, node, aspect);
    let overfull = node.level > node.base && rng.unit() > node.base as f32 / node.level as f32;
    update.change(nodes, key, &flux_change(from_type));
    if overfull {
        update.change(nodes, key, &flux_change(random_flux(rng, aspect, 1)));
    }

    for neighbour in nodes.neighbours(key) {
        let (Some(node), Some(other)) = (nodes.get(key), nodes.get(neighbour)) else {
            continue;
        };
        let (x, z) = other.chunk();
        if !loaded(x, z) {
            continue;
        }
        let distance_sq = node.distance_sq(other.pos);

        let draws = node.level < node.base
            && node.level < other.level
            && rng.unit() > node.level as f32 / other.level as f32;
        if draws {
            let flux = random_flux(rng, biome(node.pos), 1);
            let gain = NodeChange {
                flux,
                ..NodeChange::level(1)
            };
            update.change(nodes, key, &gain);
            update.change(nodes, neighbour, &NodeChange::level(-1));
        }

        let merged = meet(nodes, key, neighbour, distance_sq, rng, biome, update);
        if draws {
            // Of two that merged, the survivor is where both are now.
            let place = |key| nodes.get(key).map(|node| node.pos);
            if let Some(to) = place(key).or(place(neighbour)) {
                let from = place(neighbour).unwrap_or(to);
                update.transfers.push(Transfer { from, to });
            }
        }
        if merged == Some(neighbour) {
            // The node itself is gone. The original went on with its copy, which
            // could give the same vis to a second neighbour.
            return;
        }
    }
}

/// Pulls two nodes together or merges them, by their distance before either
/// moved. Returns the survivor if they merged.
fn meet(
    nodes: &mut AuraNodes,
    key: u32,
    neighbour: u32,
    distance_sq: f64,
    rng: &mut XorShift64,
    biome: &impl Fn([f64; 3]) -> Aspect,
    update: &mut Update,
) -> Option<u32> {
    let (node, other) = (nodes.get(key)?, nodes.get(neighbour)?);
    // Half the sum is rounded down, as in the original.
    let pull_max_sq = f64::from((node.level + other.level) / 2);
    if distance_sq > PULL_MIN_SQ && distance_sq < pull_max_sq {
        let moves = [
            (key, node.locked, pull(node, other, distance_sq)),
            (neighbour, other.locked, pull(other, node, distance_sq)),
        ];
        for (key, locked, motion) in moves {
            if locked {
                continue;
            }
            let mut flux = AspectList::new();
            if rng.below(MOTION_FLUX_ODDS) == 0 {
                flux.add(Aspect::Motion, 1);
            }
            let change = NodeChange {
                flux,
                motion,
                ..NodeChange::default()
            };
            update.change(nodes, key, &change);
        }
        None
    } else if distance_sq <= MERGE_MAX_SQ {
        let (survivor, lost) = if node.base > other.base {
            (key, neighbour)
        } else {
            (neighbour, key)
        };
        merge(nodes, survivor, lost, survivor == key, rng, biome, update);
        Some(survivor)
    } else {
        None
    }
}

/// How far `node` moves toward `other`: further when the other has more vis.
fn pull(node: &AuraNode, other: &AuraNode, distance_sq: f64) -> [f32; 3] {
    let sum = f64::from(node.level + other.level);
    [0, 1, 2]
        .map(|i| ((other.pos[i] - node.pos[i]) / distance_sq / sum * f64::from(other.level)) as f32)
}

/// Merges `lost` into `survivor`, halfway between them. A lock does not stop it.
///
/// The new flux depends on whose update it is: 10% and 30% of the lost node's
/// base if the survivor's, of the survivor's new base if the lost node's.
fn merge(
    nodes: &mut AuraNodes,
    survivor: u32,
    lost: u32,
    survivors_update: bool,
    rng: &mut XorShift64,
    biome: &impl Fn([f64; 3]) -> Aspect,
    update: &mut Update,
) {
    let Some(kept) = nodes.get(survivor) else {
        return;
    };
    let (pos, base) = (kept.pos, kept.base);
    let Some(lost) = update.delete(nodes, lost) else {
        return;
    };
    let gained_base = part(lost.base, 0.33);
    let flux_base = if survivors_update {
        lost.base
    } else {
        base + gained_base
    };
    let middle = [0, 1, 2].map(|i| (pos[i] + lost.pos[i]) / 2.0);

    let mut flux = lost.flux;
    flux.add(Aspect::Exchange, part(flux_base, 0.1));
    let tries = part(flux_base, 0.3).unsigned_abs();
    for (aspect, amount) in random_flux(rng, biome(middle), tries).iter() {
        flux.add(aspect, amount);
    }
    let change = NodeChange {
        level: part(lost.level, 0.75),
        base: gained_base,
        flux,
        motion: [0, 1, 2].map(|i| (middle[i] - pos[i]) as f32),
        ..NodeChange::default()
    };
    update.change(nodes, survivor, &change);
}

/// A share of a level or base, rounded down.
fn part(amount: i32, share: f32) -> i32 {
    (amount as f32 * share) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aura::node::NodeType;

    const BIOME: Aspect = Aspect::Plant;

    /// A normal node `x` blocks east of the origin.
    fn node(nodes: &mut AuraNodes, x: f64, level: i32, base: i32) -> u32 {
        let key = nodes.register(base, NodeType::Normal, [x, 64.0, 0.0]);
        nodes.change(key, &NodeChange::level(level - base));
        key
    }

    /// Updates one node, with every chunk loaded and no regeneration.
    fn step(nodes: &mut AuraNodes, key: u32, rng: &mut XorShift64) -> Update {
        let mut update = Update::default();
        update_node(nodes, key, rng, &|_, _| true, &|_| BIOME, &mut update);
        update
    }

    /// Runs the ticks `from..to` with every chunk loaded.
    fn run(nodes: &mut AuraNodes, from: u64, to: u64) {
        let mut rng = XorShift64::new(7);
        for now in from..to {
            tick(nodes, now, &mut rng, |_, _| true, |_| BIOME);
        }
    }

    fn state(nodes: &AuraNodes, key: u32) -> (i32, i32) {
        let node = nodes.get(key).unwrap();
        (node.level, node.base)
    }

    fn x(nodes: &AuraNodes, key: u32) -> f64 {
        nodes.get(key).unwrap().pos[0]
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    fn total_flux(nodes: &AuraNodes, key: u32) -> i32 {
        let flux = &nodes.get(key).unwrap().flux;
        flux.iter().map(|(_, amount)| amount).sum()
    }

    #[test]
    fn a_node_has_one_turn_in_20_ticks_and_the_keys_spread_them() {
        for key in 0..40 {
            let turns = (100..120).filter(|&now| is_turn(key, now, UPDATE_TICKS));
            assert_eq!(turns.count(), 1);
        }
        let at_once = (0..40).filter(|&key| is_turn(key, 100, UPDATE_TICKS));
        assert_eq!(at_once.count(), 2);
    }

    #[test]
    fn a_lone_node_goes_from_0_to_its_base_and_stops() {
        let mut nodes = AuraNodes::new();
        let key = node(&mut nodes, 0.0, 0, 5);
        let mut start = 13;
        for level in [1, 2, 3, 4, 5, 5, 5] {
            run(&mut nodes, start, start + AURA_REGEN_TICKS);
            assert_eq!(state(&nodes, key), (level, 5));
            start += AURA_REGEN_TICKS;
        }
    }

    #[test]
    fn a_node_at_or_above_its_base_does_not_regenerate_or_sink() {
        let mut nodes = AuraNodes::new();
        let full = node(&mut nodes, 0.0, 5, 5);
        let overfull = node(&mut nodes, 100.0, 9, 5);
        run(&mut nodes, 0, 3 * AURA_REGEN_TICKS);
        assert_eq!(state(&nodes, full), (5, 5));
        assert_eq!(state(&nodes, overfull), (9, 5));
    }

    #[test]
    fn a_node_in_an_unloaded_chunk_does_nothing() {
        let mut nodes = AuraNodes::new();
        node(&mut nodes, 0.0, 0, 40);
        node(&mut nodes, 1.0, 40, 40);
        let before = nodes.clone();
        let mut rng = XorShift64::new(1);
        for now in 0..AURA_REGEN_TICKS {
            let update = tick(&mut nodes, now, &mut rng, |_, _| false, |_| BIOME);
            assert_eq!(update, Update::default());
        }
        assert_eq!(nodes, before);
    }

    #[test]
    fn a_neighbour_in_an_unloaded_chunk_is_left_alone() {
        let mut nodes = AuraNodes::new();
        let empty = node(&mut nodes, 15.0, 0, 40);
        node(&mut nodes, 17.0, 40, 40);
        let before = nodes.clone();
        let mut update = Update::default();
        let rng = &mut XorShift64::new(1);
        let west = |x: i32, _: i32| x == 0;
        update_node(&mut nodes, empty, rng, &west, &|_| BIOME, &mut update);
        assert_eq!(nodes, before);
    }

    #[test]
    fn an_empty_node_draws_1_vis_from_a_fuller_neighbour() {
        let mut nodes = AuraNodes::new();
        let empty = node(&mut nodes, 0.0, 0, 40);
        let full = node(&mut nodes, 8.0, 40, 40);
        // Not a small seed: the first float of one is 0, which never draws.
        let update = step(&mut nodes, empty, &mut XorShift64::new(0));
        assert_eq!(state(&nodes, empty), (1, 40));
        assert_eq!(state(&nodes, full), (39, 40));
        let transfer = Transfer {
            from: [8.0, 64.0, 0.0],
            to: [0.0, 64.0, 0.0],
        };
        assert_eq!(update.transfers, [transfer]);
        assert_eq!(update.changed, BTreeSet::from([empty, full]));
        assert!(update.deleted.is_empty());
    }

    #[test]
    fn exchange_evens_two_nodes_out_and_loses_no_vis() {
        let mut nodes = AuraNodes::new();
        let empty = node(&mut nodes, 0.0, 0, 40);
        let full = node(&mut nodes, 8.0, 40, 40);
        let mut rng = XorShift64::new(3);
        for _ in 0..1000 {
            step(&mut nodes, empty, &mut rng);
            step(&mut nodes, full, &mut rng);
        }
        let (a, b) = (state(&nodes, empty).0, state(&nodes, full).0);
        assert_eq!(a + b, 40);
        assert!((a - b).abs() <= 2, "{a} and {b}");
    }

    #[test]
    fn no_vis_goes_to_a_node_at_its_base_or_from_an_emptier_one() {
        let mut rng = XorShift64::new(3);
        for (level, base, other) in [(20, 20, 40), (10, 20, 10), (10, 20, 5)] {
            let mut nodes = AuraNodes::new();
            let key = node(&mut nodes, 0.0, level, base);
            node(&mut nodes, 8.0, other, 40);
            for _ in 0..200 {
                assert!(step(&mut nodes, key, &mut rng).transfers.is_empty());
            }
            assert_eq!(state(&nodes, key), (level, base));
        }
    }

    #[test]
    fn the_chance_to_draw_is_1_minus_the_ratio_of_the_levels() {
        let mut rng = XorShift64::new(11);
        let drawn = (0..4000).filter(|_| {
            let mut nodes = AuraNodes::new();
            let key = node(&mut nodes, 0.0, 30, 40);
            node(&mut nodes, 8.0, 40, 40);
            !step(&mut nodes, key, &mut rng).transfers.is_empty()
        });
        let drawn = drawn.count();
        assert!((900..1100).contains(&drawn), "{drawn} of 4000, not 1000");
    }

    #[test]
    fn an_overfull_node_gets_flux_by_how_overfull_it_is() {
        let mut rng = XorShift64::new(5);
        let mut fluxed = |level, base| {
            let hits = (0..10_000).filter(|_| {
                let mut nodes = AuraNodes::new();
                let key = node(&mut nodes, 0.0, level, base);
                step(&mut nodes, key, &mut rng);
                total_flux(&nodes, key) == 1
            });
            hits.count()
        };
        assert_eq!(fluxed(20, 20), 0);
        // A chance of 1/2 for a try, which gives flux 1 time in 5.
        let half = fluxed(40, 20);
        assert!((900..1100).contains(&half), "{half} of 10000, not 1000");
    }

    #[test]
    fn a_dark_node_makes_its_own_flux() {
        let mut nodes = AuraNodes::new();
        let key = nodes.register(20, NodeType::Dark, [0.0, 64.0, 0.0]);
        let mut rng = XorShift64::new(5);
        for _ in 0..200 {
            step(&mut nodes, key, &mut rng);
        }
        let flux = &nodes.get(key).unwrap().flux;
        assert!(flux.amount(Aspect::Evil) > 0 && flux.amount(Aspect::Death) > 0);
        assert_eq!(flux.len(), 2);
    }

    #[test]
    fn the_node_with_less_vis_is_pulled_further() {
        let mut nodes = AuraNodes::new();
        let strong = node(&mut nodes, 0.0, 30, 30);
        let weak = node(&mut nodes, 2.0, 10, 10);
        let update = step(&mut nodes, strong, &mut XorShift64::new(1));
        assert!(near(x(&nodes, strong), 0.125));
        assert!(near(x(&nodes, weak), 1.625));
        assert_eq!(update.changed, BTreeSet::from([strong, weak]));
    }

    #[test]
    fn a_locked_node_stays_where_it_is_but_still_pulls() {
        let mut nodes = AuraNodes::new();
        let locked = node(&mut nodes, 0.0, 30, 30);
        let free = node(&mut nodes, 2.0, 10, 10);
        let lock = NodeChange {
            toggle_lock: true,
            ..NodeChange::default()
        };
        nodes.change(locked, &lock);
        step(&mut nodes, locked, &mut XorShift64::new(1));
        assert!(near(x(&nodes, locked), 0.0));
        assert!(near(x(&nodes, free), 1.625));
    }

    #[test]
    fn half_the_sum_of_the_levels_rounded_down_limits_the_pull() {
        // 2 blocks apart, so the squared distance is 4.
        for (level, pulled) in [(4, false), (5, false), (6, true)] {
            let mut nodes = AuraNodes::new();
            let key = node(&mut nodes, 0.0, 4, 4);
            node(&mut nodes, 2.0, level, 40);
            step(&mut nodes, key, &mut XorShift64::new(1));
            assert_eq!(x(&nodes, key) > 0.0, pulled, "level {level}");
        }
    }

    #[test]
    fn one_pull_in_25_gives_motion_flux() {
        let mut rng = XorShift64::new(9);
        let mut motion = 0;
        for _ in 0..5000 {
            let mut nodes = AuraNodes::new();
            let key = node(&mut nodes, 0.0, 20, 20);
            let other = node(&mut nodes, 2.0, 20, 20);
            step(&mut nodes, key, &mut rng);
            for key in [key, other] {
                motion += nodes.get(key).unwrap().flux.amount(Aspect::Motion);
            }
        }
        assert!((330..470).contains(&motion), "{motion} of 10000, not 400");
    }

    /// A 40/40 node with 7 `Fire` flux and an 80/100 node on nearly one spot.
    fn pair(nodes: &mut AuraNodes) -> (u32, u32) {
        let low = node(nodes, 0.0, 40, 40);
        let high = node(nodes, 0.5, 80, 100);
        nodes.change(low, &flux_change([(Aspect::Fire, 7)].into_iter().collect()));
        (low, high)
    }

    #[test]
    fn the_higher_base_survives_a_merge_whoever_updates() {
        for highs_update in [false, true] {
            let mut nodes = AuraNodes::new();
            let (low, high) = pair(&mut nodes);
            let key = if highs_update { high } else { low };
            let update = step(&mut nodes, key, &mut XorShift64::new(2));
            assert_eq!(nodes.len(), 1);
            assert_eq!(state(&nodes, high), (110, 113));
            assert!(near(x(&nodes, high), 0.25));
            assert_eq!(update.deleted, [low]);
            assert_eq!(update.changed, BTreeSet::from([high]));
        }
    }

    #[test]
    fn a_merge_passes_flux_on_and_makes_more() {
        // 10% and 30% of 113 in the low node's update, of 40 in the high one's.
        for (highs_update, exchange, tries) in [(false, 11, 33), (true, 4, 12)] {
            let mut rng = XorShift64::new(2);
            let mut extra = 0;
            for _ in 0..500 {
                let mut nodes = AuraNodes::new();
                let (low, high) = pair(&mut nodes);
                step(&mut nodes, if highs_update { high } else { low }, &mut rng);
                let flux = &nodes.get(high).unwrap().flux;
                assert!(flux.amount(Aspect::Fire) >= 7);
                assert_eq!(flux.amount(Aspect::Exchange), exchange);
                extra += total_flux(&nodes, high) - 7 - exchange;
            }
            // Each try gives flux 1 time in 5.
            let expected = tries * 100;
            assert!((extra - expected).abs() < expected / 5, "{extra}");
        }
    }

    #[test]
    fn with_equal_bases_the_neighbour_survives() {
        let mut nodes = AuraNodes::new();
        let updated = node(&mut nodes, 0.0, 40, 40);
        let neighbour = node(&mut nodes, 0.0, 40, 40);
        let update = step(&mut nodes, updated, &mut XorShift64::new(2));
        assert_eq!(update.deleted, [updated]);
        assert_eq!(state(&nodes, neighbour), (70, 53));
    }

    #[test]
    fn nodes_too_weak_to_pull_merge_from_slightly_further() {
        // Squared distances of 0.2809 and 0.3025, on both sides of 0.3.
        for (distance, left) in [(0.53, 1), (0.55, 2)] {
            let mut nodes = AuraNodes::new();
            let key = node(&mut nodes, 0.0, 1, 4);
            node(&mut nodes, distance, 0, 40);
            step(&mut nodes, key, &mut XorShift64::new(2));
            assert_eq!(nodes.len(), left);
        }
    }

    #[test]
    fn a_node_that_merged_away_does_nothing_more() {
        let mut nodes = AuraNodes::new();
        let updated = node(&mut nodes, 0.0, 40, 40);
        let first = node(&mut nodes, 0.0, 40, 40);
        let second = node(&mut nodes, 0.0, 40, 40);
        let update = step(&mut nodes, updated, &mut XorShift64::new(2));
        assert_eq!(update.deleted, [updated]);
        assert_eq!(state(&nodes, first), (70, 53));
        assert_eq!(state(&nodes, second), (40, 40));
    }

    #[test]
    fn vis_drawn_in_a_merge_is_shown_at_the_survivor() {
        let mut nodes = AuraNodes::new();
        let empty = node(&mut nodes, 0.0, 0, 40);
        let full = node(&mut nodes, 0.4, 40, 40);
        let update = step(&mut nodes, empty, &mut XorShift64::new(0));
        // 1 of the 40 went over, and 75% of 1 is nothing.
        assert_eq!(state(&nodes, full), (39, 53));
        let pos = nodes.get(full).unwrap().pos;
        assert_eq!(update.transfers, [Transfer { from: pos, to: pos }]);
    }

    #[test]
    fn two_nodes_three_blocks_apart_come_together_and_merge() {
        let mut nodes = AuraNodes::new();
        node(&mut nodes, 0.0, 36, 36);
        let high = node(&mut nodes, 3.0, 40, 40);
        run(&mut nodes, 0, 2000);
        assert_eq!(nodes.len(), 1);
        assert_eq!(state(&nodes, high), (67, 51));
    }
}
