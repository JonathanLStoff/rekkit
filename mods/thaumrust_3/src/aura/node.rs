//! Aura nodes (`AuraNode`, `AuraManager`): their state, and finding, drawing from
//! and giving to them.
//!
//! There is one [`AuraNodes`] per level. A change takes effect at once; the
//! original queued it for another thread. Functions that only see nodes in
//! loaded chunks take a closure that is asked with chunk coordinates.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::aspects::list::AspectList;

/// The most a node holds of one flux aspect.
pub const MAX_FLUX: i32 = 100;

/// How many chunks away [`AuraNodes::within_base`] still looks.
const REACH_CHUNKS: i32 = 16;

/// How many chunks away [`AuraNodes::closest_unlocked`] still looks.
const CLOSEST_CHUNKS: i32 = 5;

/// What a node does with flux.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "u8", from = "u8")]
#[repr(u8)]
pub enum NodeType {
    #[default]
    Normal = 0,
    Pure = 1,
    Dark = 2,
    Unstable = 3,
}

impl NodeType {
    pub const ALL: [NodeType; 4] = [Self::Normal, Self::Pure, Self::Dark, Self::Unstable];

    pub const fn id(self) -> u8 {
        self as u8
    }

    /// The type with this id; an id nothing has is `Normal`.
    pub fn from_id(id: u8) -> Self {
        Self::ALL.get(usize::from(id)).copied().unwrap_or_default()
    }
}

impl From<NodeType> for u8 {
    fn from(kind: NodeType) -> u8 {
        kind.id()
    }
}

impl From<u8> for NodeType {
    fn from(id: u8) -> Self {
        Self::from_id(id)
    }
}

/// One node. Only [`AuraNodes::change`] changes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuraNode {
    pub key: u32,
    pub pos: [f64; 3],
    pub level: i32,
    /// The level it regains by itself, and what its reach depends on.
    pub base: i32,
    pub kind: NodeType,
    /// A locked node is not pulled by others.
    pub locked: bool,
    pub flux: AspectList,
}

impl AuraNode {
    /// The chunk the node is in.
    pub fn chunk(&self) -> (i32, i32) {
        chunk_of(self.pos)
    }

    /// How far the node serves, in blocks.
    pub fn influence(&self) -> f64 {
        f64::from(self.base) / 4.0
    }

    /// Whether the position is near enough to draw from this node or give to it.
    pub fn serves(&self, pos: [f64; 3]) -> bool {
        reaches(self.influence(), self.distance_sq(pos))
    }

    pub fn distance_sq(&self, pos: [f64; 3]) -> f64 {
        (0..3).map(|i| (self.pos[i] - pos[i]).powi(2)).sum()
    }
}

/// What [`AuraNodes::change`] does to a node; the default changes nothing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeChange {
    pub level: i32,
    pub base: i32,
    pub toggle_lock: bool,
    /// Positive amounts are added. Negative ones are taken away, but only from
    /// an aspect the node has enough of.
    pub flux: AspectList,
    pub motion: [f32; 3],
}

impl NodeChange {
    /// A change of the level alone.
    pub fn level(amount: i32) -> Self {
        Self {
            level: amount,
            ..Self::default()
        }
    }
}

/// The nodes of one level. A save holds the next key and the nodes; the chunk
/// index is rebuilt from them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(into = "Saved", from = "Saved")]
pub struct AuraNodes {
    next_key: u32,
    nodes: BTreeMap<u32, AuraNode>,
    chunks: BTreeMap<(i32, i32), Vec<u32>>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    next_key: u32,
    nodes: Vec<AuraNode>,
}

impl From<AuraNodes> for Saved {
    fn from(store: AuraNodes) -> Self {
        Self {
            next_key: store.next_key,
            nodes: store.nodes.into_values().collect(),
        }
    }
}

impl From<Saved> for AuraNodes {
    fn from(saved: Saved) -> Self {
        let mut store = Self {
            next_key: saved.next_key,
            ..Self::default()
        };
        for node in saved.nodes {
            store.next_key = store.next_key.max(node.key.saturating_add(1));
            store.insert(node);
        }
        store
    }
}

impl AuraNodes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn get(&self, key: u32) -> Option<&AuraNode> {
        self.nodes.get(&key)
    }

    /// Every node, in key order.
    pub fn iter(&self) -> impl Iterator<Item = &AuraNode> {
        self.nodes.values()
    }

    /// Adds an unlocked node without flux whose base is its level, at an exact
    /// position. Returns its key; no key is used twice.
    pub fn register(&mut self, level: i32, kind: NodeType, pos: [f64; 3]) -> u32 {
        let key = self.next_key;
        self.next_key += 1;
        let level = level.max(0);
        self.insert(AuraNode {
            key,
            pos,
            level,
            base: level,
            kind,
            locked: false,
            flux: AspectList::new(),
        });
        key
    }

    /// [`register`](Self::register) in the middle of a block.
    pub fn register_at_block(&mut self, level: i32, kind: NodeType, block: [i32; 3]) -> u32 {
        self.register(level, kind, block.map(|c| f64::from(c) + 0.5))
    }

    /// Changes a node; false if there is none with this key.
    pub fn change(&mut self, key: u32, change: &NodeChange) -> bool {
        let Some(node) = self.nodes.get_mut(&key) else {
            return false;
        };
        node.level = node.level.saturating_add(change.level).max(0);
        node.base = node.base.saturating_add(change.base).max(0);
        node.locked ^= change.toggle_lock;
        for (aspect, amount) in change.flux.iter() {
            if amount > 0 {
                let room = MAX_FLUX - node.flux.amount(aspect);
                node.flux.add(aspect, amount.min(room));
            } else {
                node.flux.reduce(aspect, amount.saturating_neg());
            }
        }

        let from = node.chunk();
        for (coordinate, motion) in node.pos.iter_mut().zip(change.motion) {
            *coordinate += f64::from(motion);
        }
        let to = node.chunk();
        if from != to {
            self.unindex(key, from);
            self.chunks.entry(to).or_default().push(key);
        }
        true
    }

    /// Removes a node and returns it.
    pub fn delete(&mut self, key: u32) -> Option<AuraNode> {
        let node = self.nodes.remove(&key)?;
        self.unindex(key, node.chunk());
        Some(node)
    }

    /// Removes every node (`remove_aura_nodes`). Their keys stay used.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.chunks.clear();
    }

    /// The nodes, loaded or not, that are near enough to this one to exchange
    /// vis with it: within the larger influence of the two.
    pub fn neighbours(&self, key: u32) -> Vec<u32> {
        let Some(node) = self.get(key) else {
            return Vec::new();
        };
        self.iter()
            .filter(|other| other.key != key)
            .filter(|other| {
                let influence = node.influence().max(other.influence());
                reaches(influence, node.distance_sq(other.pos))
            })
            .map(|other| other.key)
            .collect()
    }

    /// Whether a node, of this type if one is given, is near a block; its chunk
    /// need not be loaded. As in the original the distance is measured from half
    /// a block below the block's corner on each axis, not from its middle.
    pub fn is_nearby(&self, block: [i32; 3], range: i32, kind: Option<NodeType>) -> bool {
        let range_sq = f64::from(range).powi(2);
        self.iter()
            .filter(|node| kind.is_none_or(|kind| node.kind == kind))
            .any(|node| {
                let distance_sq: f64 = (0..3)
                    .map(|i| f64::from(node.pos[i] as f32 - block[i] as f32 + 0.5).powi(2))
                    .sum();
                distance_sq < range_sq
            })
    }

    /// The nearest node in range that is loaded and not locked.
    pub fn closest_unlocked(
        &self,
        pos: [f64; 3],
        range: f64,
        loaded: impl Fn(i32, i32) -> bool,
    ) -> Option<u32> {
        let mut closest: Option<(f64, u32)> = None;
        for node in self.loaded_around(pos, CLOSEST_CHUNKS, &loaded) {
            let distance_sq = node.distance_sq(pos);
            if !node.locked
                && reaches(range, distance_sq)
                && closest.is_none_or(|(best, _)| distance_sq < best)
            {
                closest = Some((distance_sq, node.key));
            }
        }
        closest.map(|(_, key)| key)
    }

    /// The loaded nodes no farther away than their full base level
    /// (`getAurasWithin`), four times as far as they serve. The crystal
    /// capacitor and infused stones look this far.
    pub fn within_base(&self, pos: [f64; 3], loaded: impl Fn(i32, i32) -> bool) -> Vec<u32> {
        self.loaded_around(pos, REACH_CHUNKS, &loaded)
            .filter(|node| reaches(f64::from(node.base), node.distance_sq(pos)))
            .map(|node| node.key)
            .collect()
    }

    /// Draws vis from the nodes that serve a position, the nearest first
    /// (`decreaseClosestAura`). If they do not have it all, nothing is taken and
    /// the answer is false. An amount of 0 is always granted. Without `doit`
    /// this only tests.
    pub fn draw_vis(
        &mut self,
        pos: [f64; 3],
        amount: i32,
        doit: bool,
        loaded: impl Fn(i32, i32) -> bool,
    ) -> bool {
        let mut missing = amount.max(0);
        let mut nodes: Vec<(f64, u32, i32)> = self
            .serving(pos, &loaded)
            .map(|node| (node.distance_sq(pos), node.key, node.level))
            .collect();
        // Stable: of two equally near nodes the first found pays first.
        nodes.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut parts = Vec::new();
        for (_, key, level) in nodes {
            let part = level.min(missing);
            if part > 0 {
                parts.push((key, part));
                missing -= part;
            }
        }
        if missing > 0 {
            return false;
        }
        if doit {
            for (key, part) in parts {
                self.change(key, &NodeChange::level(-part));
            }
        }
        true
    }

    /// Gives vis to the node with the lowest level of those that serve a
    /// position; false if there is none (`increaseLowestAura`). With a limit only
    /// nodes below their base times the limit count
    /// (`increaseLowestAuraWithLimit`); the vis given may take one past it.
    pub fn give_vis(
        &mut self,
        pos: [f64; 3],
        amount: i32,
        limit: Option<f32>,
        loaded: impl Fn(i32, i32) -> bool,
    ) -> bool {
        // The first of several equally low nodes, as `min_by_key` picks.
        let lowest = self
            .serving(pos, &loaded)
            .filter(|node| limit.is_none_or(|limit| (node.level as f32) < node.base as f32 * limit))
            .min_by_key(|node| node.level)
            .map(|node| node.key);
        lowest.is_some_and(|key| self.change(key, &NodeChange::level(amount)))
    }

    /// The loaded nodes that serve a position.
    fn serving<'a>(
        &'a self,
        pos: [f64; 3],
        loaded: &'a dyn Fn(i32, i32) -> bool,
    ) -> impl Iterator<Item = &'a AuraNode> {
        self.loaded_around(pos, REACH_CHUNKS, loaded)
            .filter(move |node| node.serves(pos))
    }

    /// The nodes in loaded chunks at most `chunks` chunks away on each axis.
    fn loaded_around<'a>(
        &'a self,
        pos: [f64; 3],
        chunks: i32,
        loaded: &'a dyn Fn(i32, i32) -> bool,
    ) -> impl Iterator<Item = &'a AuraNode> {
        let (cx, cz) = chunk_of(pos);
        (cx - chunks..=cx + chunks)
            .flat_map(move |x| self.chunks.range((x, cz - chunks)..=(x, cz + chunks)))
            .filter(|(&(x, z), _)| loaded(x, z))
            .flat_map(|(_, keys)| keys)
            .filter_map(|&key| self.get(key))
    }

    fn insert(&mut self, node: AuraNode) {
        self.chunks.entry(node.chunk()).or_default().push(node.key);
        self.nodes.insert(node.key, node);
    }

    fn unindex(&mut self, key: u32, chunk: (i32, i32)) {
        if let Some(keys) = self.chunks.get_mut(&chunk) {
            keys.retain(|&k| k != key);
            if keys.is_empty() {
                self.chunks.remove(&chunk);
            }
        }
    }
}

fn reaches(range: f64, distance_sq: f64) -> bool {
    range * range >= distance_sq
}

fn chunk_of(pos: [f64; 3]) -> (i32, i32) {
    let chunk = |c: f64| (c.floor() as i32).div_euclid(16);
    (chunk(pos[0]), chunk(pos[2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;

    const ORIGIN: [f64; 3] = [0.0, 64.0, 0.0];

    fn all(_: i32, _: i32) -> bool {
        true
    }

    /// A normal node `x` blocks east of `ORIGIN`.
    fn node(store: &mut AuraNodes, x: f64, level: i32, base: i32) -> u32 {
        let key = store.register(base, NodeType::Normal, [x, 64.0, 0.0]);
        store.change(key, &NodeChange::level(level - base));
        key
    }

    fn level(store: &AuraNodes, key: u32) -> i32 {
        store.get(key).unwrap().level
    }

    fn flux(pairs: &[(Aspect, i32)]) -> NodeChange {
        NodeChange {
            flux: pairs.iter().copied().collect(),
            ..NodeChange::default()
        }
    }

    fn motion(x: f32) -> NodeChange {
        NodeChange {
            motion: [x, 0.0, 0.0],
            ..NodeChange::default()
        }
    }

    #[test]
    fn a_new_node_is_full_unlocked_and_in_the_middle_of_its_block() {
        let mut store = AuraNodes::new();
        let key = store.register_at_block(40, NodeType::Dark, [-3, 10, 7]);
        let node = store.get(key).unwrap();
        assert_eq!(node.pos, [-2.5, 10.5, 7.5]);
        assert_eq!((node.level, node.base), (40, 40));
        assert_eq!(node.kind, NodeType::Dark);
        assert!(!node.locked && node.flux.is_empty());
        assert_eq!(node.chunk(), (-1, 0));
    }

    #[test]
    fn keys_are_never_used_twice() {
        let mut store = AuraNodes::new();
        assert_eq!(node(&mut store, 0.0, 1, 1), 0);
        assert_eq!(node(&mut store, 0.0, 1, 1), 1);
        assert_eq!(store.delete(1).map(|n| n.key), Some(1));
        assert_eq!(node(&mut store, 0.0, 1, 1), 2);
        store.clear();
        assert!(store.is_empty());
        assert_eq!(node(&mut store, 0.0, 1, 1), 3);
    }

    #[test]
    fn level_and_base_stop_at_zero() {
        let mut store = AuraNodes::new();
        let key = node(&mut store, 0.0, 5, 9);
        let change = NodeChange {
            level: -6,
            base: -4,
            ..NodeChange::default()
        };
        assert!(store.change(key, &change));
        assert_eq!((level(&store, key), store.get(key).unwrap().base), (0, 5));
        store.change(key, &change);
        store.change(key, &change);
        assert_eq!(store.get(key).unwrap().base, 0);
        // Nothing holds the level to the base.
        store.change(key, &NodeChange::level(50));
        assert_eq!(level(&store, key), 50);
    }

    #[test]
    fn a_change_toggles_the_lock() {
        let mut store = AuraNodes::new();
        let key = node(&mut store, 0.0, 5, 5);
        let toggle = NodeChange {
            toggle_lock: true,
            ..NodeChange::default()
        };
        store.change(key, &toggle);
        assert!(store.get(key).unwrap().locked);
        store.change(key, &NodeChange::default());
        assert!(store.get(key).unwrap().locked);
        store.change(key, &toggle);
        assert!(!store.get(key).unwrap().locked);
    }

    #[test]
    fn flux_is_held_to_100_and_only_taken_when_there_is_enough() {
        let mut store = AuraNodes::new();
        let key = node(&mut store, 0.0, 5, 5);
        store.change(key, &flux(&[(Aspect::Fire, 70), (Aspect::Evil, 3)]));
        store.change(key, &flux(&[(Aspect::Fire, 70), (Aspect::Evil, -4)]));
        let held = &store.get(key).unwrap().flux;
        assert_eq!(held.amount(Aspect::Fire), 100);
        assert_eq!(held.amount(Aspect::Evil), 3);
        store.change(key, &flux(&[(Aspect::Fire, -1), (Aspect::Evil, -3)]));
        store.change(key, &flux(&[(Aspect::Death, -1)]));
        let held = &store.get(key).unwrap().flux;
        assert_eq!(held.iter().collect::<Vec<_>>(), [(Aspect::Fire, 99)]);
    }

    #[test]
    fn a_key_without_a_node_changes_nothing() {
        let mut store = AuraNodes::new();
        assert!(!store.change(7, &NodeChange::level(1)));
        assert_eq!(store.delete(7), None);
        assert!(store.neighbours(7).is_empty());
        assert!(store.is_empty());
    }

    #[test]
    fn a_moved_node_is_found_in_its_new_chunk() {
        let mut store = AuraNodes::new();
        let key = node(&mut store, 0.5, 40, 40);
        store.change(key, &motion(-1.0));
        assert_eq!(store.get(key).unwrap().pos, [-0.5, 64.0, 0.0]);
        let only = |x: i32| move |cx: i32, _: i32| cx == x;
        assert_eq!(store.closest_unlocked(ORIGIN, 5.0, only(-1)), Some(key));
        assert_eq!(store.closest_unlocked(ORIGIN, 5.0, only(0)), None);
        store.delete(key);
        assert_eq!(store.closest_unlocked(ORIGIN, 5.0, all), None);
        assert!(store.chunks.is_empty());
    }

    #[test]
    fn neighbours_are_within_a_quarter_of_the_larger_base() {
        let mut store = AuraNodes::new();
        let big = node(&mut store, 0.0, 0, 40);
        let edge = node(&mut store, 10.0, 4, 4);
        let beyond = node(&mut store, -10.1, 4, 4);
        assert_eq!(store.neighbours(big), [edge]);
        assert_eq!(store.neighbours(edge), [big]);
        assert!(store.neighbours(beyond).is_empty());
        store.change(beyond, &motion(0.5));
        assert_eq!(store.neighbours(big), [edge, beyond]);
        assert_eq!(store.neighbours(beyond), [big]);
    }

    #[test]
    fn nearby_measures_from_half_a_block_below_the_corner() {
        let mut store = AuraNodes::new();
        store.register_at_block(1, NodeType::Pure, [4, 64, 0]);
        // Offsets are 5, 1 and 1: 27 squared.
        assert!(store.is_nearby([0, 64, 0], 6, None));
        assert!(!store.is_nearby([0, 64, 0], 5, None));
        // On the other side they are 3, 1 and 1: 11 squared.
        assert!(store.is_nearby([8, 64, 0], 4, None));
        assert!(!store.is_nearby([8, 64, 0], 3, None));
        assert!(store.is_nearby([0, 64, 0], 6, Some(NodeType::Pure)));
        assert!(!store.is_nearby([0, 64, 0], 6, Some(NodeType::Dark)));
    }

    #[test]
    fn the_closest_node_is_unlocked_loaded_and_in_range() {
        let mut store = AuraNodes::new();
        let locked = node(&mut store, 1.0, 5, 5);
        let near = node(&mut store, -2.0, 0, 5);
        let far = node(&mut store, 6.0, 5, 5);
        store.change(
            locked,
            &NodeChange {
                toggle_lock: true,
                ..NodeChange::default()
            },
        );
        assert_eq!(store.closest_unlocked(ORIGIN, 6.0, all), Some(near));
        assert_eq!(
            store.closest_unlocked(ORIGIN, 6.0, |x, _| x == 0),
            Some(far)
        );
        assert_eq!(store.closest_unlocked(ORIGIN, 5.9, |x, _| x == 0), None);
    }

    #[test]
    fn within_base_reaches_four_times_as_far_as_serving() {
        let mut store = AuraNodes::new();
        let key = node(&mut store, 20.0, 20, 20);
        node(&mut store, 20.1, 20, 20);
        assert_eq!(store.within_base(ORIGIN, all), [key]);
        assert!(store.within_base(ORIGIN, |_, _| false).is_empty());
        assert!(!store.draw_vis(ORIGIN, 1, true, all));
        assert!(!store.give_vis(ORIGIN, 1, None, all));
    }

    #[test]
    fn a_draw_empties_the_nearest_node_then_takes_the_rest_from_the_next() {
        let mut store = AuraNodes::new();
        let far = node(&mut store, 5.0, 30, 40);
        let near = node(&mut store, 2.0, 30, 40);
        assert!(store.draw_vis(ORIGIN, 50, true, all));
        assert_eq!((level(&store, near), level(&store, far)), (0, 10));
    }

    #[test]
    fn a_draw_the_nodes_cannot_pay_in_full_takes_nothing() {
        let mut store = AuraNodes::new();
        let a = node(&mut store, 1.0, 4, 40);
        let b = node(&mut store, 2.0, 3, 40);
        assert!(!store.draw_vis(ORIGIN, 8, true, all));
        assert_eq!((level(&store, a), level(&store, b)), (4, 3));
        assert!(store.draw_vis(ORIGIN, 7, true, all));
        assert_eq!((level(&store, a), level(&store, b)), (0, 0));
    }

    #[test]
    fn a_test_draw_takes_nothing() {
        let mut store = AuraNodes::new();
        let key = node(&mut store, 1.0, 4, 40);
        assert!(store.draw_vis(ORIGIN, 4, false, all));
        assert!(!store.draw_vis(ORIGIN, 5, false, all));
        assert_eq!(level(&store, key), 4);
    }

    #[test]
    fn drawing_nothing_is_granted_without_a_node() {
        let mut store = AuraNodes::new();
        assert!(store.draw_vis(ORIGIN, 0, true, all));
        assert!(!store.draw_vis(ORIGIN, 1, true, all));
    }

    #[test]
    fn a_draw_skips_nodes_out_of_reach_and_unloaded_ones() {
        let mut store = AuraNodes::new();
        let edge = node(&mut store, 10.0, 40, 40);
        let beyond = node(&mut store, 10.1, 40, 40);
        let unloaded = node(&mut store, -1.0, 40, 40);
        assert!(!store.draw_vis(ORIGIN, 41, true, |x, _| x >= 0));
        assert!(store.draw_vis(ORIGIN, 40, true, |x, _| x >= 0));
        let levels = [edge, beyond, unloaded].map(|key| level(&store, key));
        assert_eq!(levels, [0, 40, 40]);
    }

    #[test]
    fn vis_goes_to_the_lowest_node_in_reach() {
        let mut store = AuraNodes::new();
        let near = node(&mut store, 1.0, 20, 40);
        let low = node(&mut store, 9.0, 10, 40);
        let beyond = node(&mut store, 11.0, 0, 40);
        assert!(store.give_vis(ORIGIN, 3, None, all));
        let levels = [near, low, beyond].map(|key| level(&store, key));
        assert_eq!(levels, [20, 13, 0]);
    }

    #[test]
    fn a_limit_passes_over_nodes_at_or_above_it() {
        let mut store = AuraNodes::new();
        let small = node(&mut store, 1.0, 18, 20);
        let big = node(&mut store, 2.0, 35, 40);
        assert!(store.give_vis(ORIGIN, 5, Some(0.9), all));
        assert_eq!((level(&store, small), level(&store, big)), (18, 40));
        assert!(!store.give_vis(ORIGIN, 5, Some(0.9), all));
        assert!(store.give_vis(ORIGIN, 5, None, all));
        assert_eq!(level(&store, small), 23);
    }

    #[test]
    fn a_reload_keeps_every_node_and_the_next_key() {
        let mut store = AuraNodes::new();
        for kind in NodeType::ALL {
            let key = store.register(9, kind, [f64::from(kind.id()) * 20.0, 64.25, -0.5]);
            store.change(key, &flux(&[(Aspect::Evil, 4)]));
            store.change(key, &NodeChange::level(-2));
        }
        let last = node(&mut store, 0.0, 1, 1);
        store.delete(last);

        let json = serde_json::to_string(&store).unwrap();
        let mut loaded: AuraNodes = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded, store);
        assert_eq!(loaded.get(1).unwrap().kind, NodeType::Pure);
        assert_eq!(loaded.get(3).unwrap().kind, NodeType::Unstable);
        assert_eq!(node(&mut loaded, 0.0, 1, 1), last + 1);
    }

    #[test]
    fn an_unknown_type_id_is_normal() {
        assert_eq!(NodeType::from_id(4), NodeType::Normal);
        assert_eq!(NodeType::from_id(2), NodeType::Dark);
    }
}
