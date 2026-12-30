//! The aura nodes the client knows (`AuraManagerClient`): filled by the aura
//! packets, read by the goggles, the Thaumometer and the node renderer.

use std::collections::BTreeMap;

/// A drawn position covers this part of the way to the real one each tick.
const EASE_DIVISOR: f32 = 50.0;

/// One node as the server last sent it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnownNode {
    pub key: i32,
    pub pos: [f32; 3],
    pub dimension: i32,
    pub level: i16,
    pub base_level: i16,
    /// All the node's flux aspects added up.
    pub flux: i16,
    pub locked: bool,
    /// The node type's ordinal, as the packet carries it.
    pub kind: u8,
}

/// A node's level and flux before its last update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Previous {
    pub level: i16,
    pub flux: i16,
}

/// Every node the client was told about, by key.
#[derive(Debug, Clone, Default)]
pub struct KnownNodes {
    nodes: BTreeMap<i32, KnownNode>,
    previous: BTreeMap<i32, Previous>,
    drawn: BTreeMap<i32, [f32; 3]>,
    /// The dimension of the last world seen; 0 before the first.
    dimension: i32,
}

impl KnownNodes {
    pub fn new() -> Self {
        Self::default()
    }

    /// A node packet arrived. A node's first one is its own previous value, so
    /// the goggles show no rise or fall for it.
    pub fn update(&mut self, node: KnownNode) {
        let before = self.nodes.insert(node.key, node).unwrap_or(node);
        self.previous.insert(
            node.key,
            Previous {
                level: before.level,
                flux: before.flux,
            },
        );
    }

    /// A delete packet arrived. The drawn position stays, as in the original:
    /// a node sent again under the same key moves on from there.
    pub fn remove(&mut self, key: i32) {
        self.nodes.remove(&key);
        self.previous.remove(&key);
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.previous.clear();
        self.drawn.clear();
    }

    /// Call each client tick with the dimension of the world the player is in,
    /// `None` outside a world. Leaving or changing dimension clears the store.
    pub fn track_world(&mut self, dimension: Option<i32>) {
        if dimension != Some(self.dimension) {
            self.clear();
        }
        if let Some(dimension) = dimension {
            self.dimension = dimension;
        }
    }

    pub fn get(&self, key: i32) -> Option<&KnownNode> {
        self.nodes.get(&key)
    }

    /// The level and flux the node had before its last update.
    pub fn previous(&self, key: i32) -> Option<Previous> {
        self.previous.get(&key).copied()
    }

    /// The nodes of one dimension, in key order.
    pub fn in_dimension(&self, dimension: i32) -> impl Iterator<Item = &KnownNode> {
        self.nodes
            .values()
            .filter(move |node| node.dimension == dimension)
    }

    /// The node of `dimension` nearest to `from`, at any distance. Of two
    /// equally near, the lower key.
    pub fn closest(&self, dimension: i32, from: [f64; 3]) -> Option<&KnownNode> {
        let mut best = None;
        let mut best_distance = f64::MAX;
        for node in self.in_dimension(dimension) {
            let distance = distance_squared(node.pos, from);
            if distance < best_distance {
                best_distance = distance;
                best = Some(node);
            }
        }
        best
    }

    /// Where the node is drawn now: its real position until it is first eased.
    pub fn drawn(&self, key: i32) -> Option<[f32; 3]> {
        let node = self.nodes.get(&key)?;
        Some(self.drawn.get(&key).copied().unwrap_or(node.pos))
    }

    /// Moves the drawn position 1/50 of the way to the real one, times `ticks`
    /// (1 for a tick, the partial tick for a frame), and returns it.
    pub fn ease(&mut self, key: i32, ticks: f32) -> Option<[f32; 3]> {
        let target = self.nodes.get(&key)?.pos;
        let drawn = self.drawn.entry(key).or_insert(target);
        for (at, to) in drawn.iter_mut().zip(target) {
            *at += (to - *at) / EASE_DIVISOR * ticks;
        }
        Some(*drawn)
    }
}

fn distance_squared(node: [f32; 3], from: [f64; 3]) -> f64 {
    node.iter()
        .zip(from)
        .map(|(&n, f)| (f64::from(n) - f).powi(2))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: [f64; 3] = [0.0, 64.0, 0.0];

    fn node(key: i32, x: f32, dimension: i32) -> KnownNode {
        KnownNode {
            key,
            pos: [x, 64.0, 0.0],
            dimension,
            level: 100,
            base_level: 200,
            flux: 5,
            locked: false,
            kind: 0,
        }
    }

    fn store(nodes: &[KnownNode]) -> KnownNodes {
        let mut known = KnownNodes::new();
        for &n in nodes {
            known.update(n);
        }
        known
    }

    fn closest_key(known: &KnownNodes, dimension: i32, from: [f64; 3]) -> Option<i32> {
        known.closest(dimension, from).map(|n| n.key)
    }

    #[test]
    fn update_keeps_the_values_before_the_last_one() {
        let mut known = store(&[node(1, 0.0, 0)]);
        let prev = |level, flux| Some(Previous { level, flux });
        assert_eq!(known.previous(1), prev(100, 5));

        let second = KnownNode {
            level: 120,
            flux: 9,
            ..node(1, 0.0, 0)
        };
        known.update(second);
        assert_eq!(known.get(1), Some(&second));
        assert_eq!(known.previous(1), prev(100, 5));

        known.update(second);
        assert_eq!(known.previous(1), prev(120, 9));
        assert_eq!(known.previous(2), None);
    }

    #[test]
    fn closest_is_by_distance_not_order_or_level() {
        let fuller = KnownNode {
            level: 900,
            ..node(1, 30.0, 0)
        };
        let known = store(&[fuller, node(2, -10.0, 0), node(3, 20.0, 0)]);
        assert_eq!(closest_key(&known, 0, HERE), Some(2));
        assert_eq!(closest_key(&known, 0, [29.0, 64.0, 0.0]), Some(1));
    }

    #[test]
    fn closest_counts_height_and_has_no_range() {
        let above = KnownNode {
            pos: [0.0, 100.0, 0.0],
            ..node(1, 0.0, 0)
        };
        let known = store(&[above, node(2, 10.0, 0)]);
        assert_eq!(closest_key(&known, 0, HERE), Some(2));
        assert!(known.closest(0, [1.0e6, 0.0, 0.0]).is_some());
    }

    #[test]
    fn closest_ignores_other_dimensions() {
        let known = store(&[node(1, 1.0, -1), node(2, 50.0, 0)]);
        assert_eq!(closest_key(&known, 0, HERE), Some(2));
        assert_eq!(closest_key(&known, -1, HERE), Some(1));
        assert_eq!(closest_key(&known, 1, HERE), None);
    }

    #[test]
    fn drawn_position_eases_a_fiftieth_each_tick() {
        let mut known = store(&[node(1, 0.0, 0)]);
        assert_eq!(known.ease(1, 1.0), Some([0.0, 64.0, 0.0]));

        known.update(node(1, 50.0, 0));
        assert_eq!(known.drawn(1), Some([0.0, 64.0, 0.0]));
        assert_eq!(known.ease(1, 1.0), Some([1.0, 64.0, 0.0]));
        let x = known.ease(1, 1.0).unwrap()[0];
        assert!((x - 1.98).abs() < 1e-5);
        assert_eq!(known.drawn(1).unwrap()[0], x);
        let half = known.ease(1, 0.5).unwrap()[0];
        assert!((half - (x + (50.0 - x) / 100.0)).abs() < 1e-5);
        assert_eq!(known.ease(9, 1.0), None);
    }

    #[test]
    fn removing_forgets_the_node_but_not_where_it_was_drawn() {
        let mut known = store(&[node(1, 0.0, 0), node(2, 5.0, 0)]);
        known.ease(1, 1.0);
        known.remove(1);
        assert_eq!(known.get(1), None);
        assert_eq!(known.previous(1), None);
        assert_eq!(known.drawn(1), None);
        assert_eq!(closest_key(&known, 0, HERE), Some(2));

        known.update(node(1, 50.0, 0));
        assert_eq!(known.drawn(1), Some([0.0, 64.0, 0.0]));
    }

    #[test]
    fn leaving_or_changing_dimension_clears_everything() {
        for next in [None, Some(-1)] {
            let mut known = store(&[node(1, 0.0, 0)]);
            known.ease(1, 1.0);
            known.track_world(Some(0));
            assert!(known.get(1).is_some(), "same dimension keeps the nodes");

            known.track_world(next);
            assert_eq!(known.get(1), None);
            assert_eq!(known.previous(1), None);
            known.update(node(1, 50.0, 0));
            assert_eq!(known.drawn(1), Some([50.0, 64.0, 0.0]));
        }
    }

    #[test]
    fn nodes_sent_after_the_change_stay() {
        let mut known = KnownNodes::new();
        known.track_world(Some(-1));
        known.update(node(1, 0.0, -1));
        known.track_world(Some(-1));
        assert!(known.get(1).is_some());
    }
}
