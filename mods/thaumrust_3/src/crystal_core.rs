//! The crystal core (`TileCrystalCore`), the heart of the node magnet: built with a wand it spins up, then
//! pulls the closest aura node in, for a little vis.

use std::sync::{Mutex, PoisonError};

pub const BLOCK: &str = "thaumrust_3:crystal_core";

/// It sparkles at one display tick in this many.
pub const SPARKLE_ODDS: i32 = 4;

/// How far it looks for a node, in blocks.
pub const RANGE: f64 = 24.0;
/// It works above this speed.
const WORKING_SPEED: f32 = 0.9;
/// It takes in a node nearer than this.
const REACHED: f64 = 0.2;
/// It pulls a node one block in this many pulls.
const PULLS_A_BLOCK: f64 = 20.0;

/// It works once in this many ticks, and looks less often whether its node still exists, and pays.
const WORK_TICKS: i32 = 20;
const LOOK_TICKS: i32 = 100;
const COST_TICKS: i32 = 80;
/// All three fall together again after this many ticks.
const ROUND_TICKS: i32 = 400;

/// The pillar blocks seen from the core, the four upper ones first, in the order their runes light up.
pub const PILLARS: [[i32; 3]; 8] = [
    [-1, -1, -1],
    [1, -1, 1],
    [-1, -1, 1],
    [1, -1, -1],
    [-1, -2, -1],
    [1, -2, 1],
    [-1, -2, 1],
    [1, -2, -1],
];

/// Whether a running core accepts this block in a pillar. The original compared only the id that the totem
/// shares with the tile. Building the magnet takes totems alone.
pub fn is_pillar(block: &str) -> bool {
    matches!(
        block,
        "thaumrust_3:obsidian_totem" | "thaumrust_3:obsidian_tile"
    )
}

/// The middle of the core's block, where it pulls the node to.
pub fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|at| f64::from(at) + 0.5)
}

/// What the core asks of the level around it.
pub trait Around {
    fn pillars_stand(&self) -> bool;
    /// Where this node is; None if it is gone.
    fn node_at(&mut self, key: u32) -> Option<[f64; 3]>;
    /// The closest free node within [`RANGE`].
    fn closest_node(&mut self) -> Option<u32>;
    /// Takes 1 vis from the nodes that serve the core. If none has any, it works for nothing.
    fn take_vis(&mut self);
    fn move_node(&mut self, key: u32, by: [f32; 3]);
}

/// What a core keeps.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Core {
    pub active: bool,
    /// 0 at rest, about 1 at most. It is drawn this many blocks higher.
    pub speed: f32,
    /// The node it pulls. Kept when it stops, so that a magnet built again goes on with it.
    pub node: Option<u32>,
}

impl Core {
    /// Whether its ticks do nothing.
    pub fn rests(&self) -> bool {
        !self.active && self.speed == 0.0
    }

    /// Whether it is fast enough to pull.
    pub fn works(&self) -> bool {
        self.active && self.speed > WORKING_SPEED
    }

    /// One tick faster, or slower if it is not active.
    fn spin(&mut self) {
        if self.active {
            if self.speed < 1.0 {
                self.speed += 0.001 + self.speed / 100.0;
            } else {
                self.speed = 1.0;
            }
        } else if self.speed > 0.0 {
            self.speed -= 0.01;
        } else {
            self.speed = 0.0;
        }
    }

    /// One tick on the server. `count` is its own clock, which is not saved. True if the clients must be told.
    pub fn tick(&mut self, pos: [i32; 3], count: &mut i32, around: &mut impl Around) -> bool {
        *count = (*count + 1) % ROUND_TICKS;
        self.spin();
        if !self.works() || *count % WORK_TICKS != 0 {
            return false;
        }

        if *count % LOOK_TICKS == 0 {
            self.node = self.node.filter(|&key| around.node_at(key).is_some());
        }
        let mut tell = false;
        if !around.pillars_stand() {
            self.active = false;
            tell = true;
        }
        if self.node.is_none() {
            self.node = around.closest_node();
            self.active &= self.node.is_some();
            tell = true;
        }
        let Some(key) = self.node.filter(|_| self.active) else {
            return tell;
        };

        let node = around.node_at(key);
        if *count % COST_TICKS == 0 {
            around.take_vis();
        }
        if let Some(node) = node {
            let centre = centre(pos);
            let way: [f64; 3] = std::array::from_fn(|i| centre[i] - node[i]);
            let distance = way.iter().map(|d| d * d).sum::<f64>().sqrt();
            // The original also holds each step to 1/4 block, which neither of these reaches.
            let step = if distance < REACHED {
                self.active = false;
                tell = true;
                way
            } else {
                way.map(|d| d / (distance * PULLS_A_BLOCK))
            };
            around.move_node(key, step.map(|d| d as f32));
        }
        tell
    }
}

/// A core as a client moves it between two messages of the server: for its runes and its renderer.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spin {
    pub core: Core,
    /// Its ticks since this client first saw it.
    pub count: i32,
    /// Grows by the speed each tick.
    pub rotation: f32,
}

impl Spin {
    /// One tick. The upper pillar block, seen from the core, that gets a rune.
    pub fn tick(&mut self) -> Option<[i32; 3]> {
        self.count = self.count.wrapping_add(1);
        self.rotation += self.core.speed;
        self.core.spin();
        let lit = self.core.works() && self.core.node.is_some() && self.count % 2 == 0;
        lit.then(|| PILLARS[(self.count.rem_euclid(8) / 2) as usize])
    }
}

/// A rune shows for three times this many ticks.
pub const RUNE_TICKS: i32 = 20;

/// The purple of a rune, from two draws of 0 to 1.
pub fn rune_color([red, blue]: [f32; 2]) -> [f32; 3] {
    [0.3 + red * 0.7, 0.0, 0.3 + blue * 0.7]
}

/// The cores a client sees, by place. `O` tells one core from a later one at the same place.
pub struct Spins<O>(Mutex<Vec<([i32; 3], O, Spin)>>);

impl<O> Default for Spins<O> {
    fn default() -> Self {
        Self::new()
    }
}

impl<O> Spins<O> {
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    /// The core at `pos` as it is now: for the renderer.
    pub fn get(&self, pos: [i32; 3]) -> Option<Spin> {
        let spins = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let found = spins.iter().find(|(at, _, _)| *at == pos);
        found.map(|(_, _, spin)| *spin)
    }

    /// The cores fast enough to pull that have a node, for their beams. One whose owner is no longer `alive`
    /// is left out.
    pub fn working(&self, alive: impl Fn(&O) -> bool) -> Vec<([i32; 3], Spin)> {
        let spins = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        spins
            .iter()
            .filter(|(_, of, spin)| spin.core.works() && spin.core.node.is_some() && alive(of))
            .map(|(at, _, spin)| (*at, *spin))
            .collect()
    }
}

impl<O: PartialEq> Spins<O> {
    /// Runs `f` on the core at `pos`. One not yet kept for this owner starts as `sent`, and then those whose
    /// owner is no longer `alive` are forgotten.
    pub fn edit<R>(
        &self,
        pos: [i32; 3],
        owner: O,
        alive: impl Fn(&O) -> bool,
        sent: impl FnOnce() -> Core,
        f: impl FnOnce(&mut Spin) -> R,
    ) -> R {
        let mut spins = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = spins
            .iter_mut()
            .find(|(at, of, _)| *at == pos && *of == owner);
        if let Some((_, _, spin)) = kept {
            return f(spin);
        }
        spins.retain(|(at, of, _)| *at != pos && alive(of));
        let mut spin = Spin {
            core: sent(),
            ..Spin::default()
        };
        let out = f(&mut spin);
        spins.push((pos, owner, spin));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aura::node::{AuraNodes, NodeChange, NodeType};

    const POS: [i32; 3] = [4, 60, -9];

    /// An aura without regeneration around a whole magnet.
    struct Place {
        nodes: AuraNodes,
        whole: bool,
    }

    impl Place {
        /// Nodes this far east of the core, with their levels.
        fn with(nodes: &[(f64, i32)]) -> Self {
            let mut place = Self {
                nodes: AuraNodes::new(),
                whole: true,
            };
            for &(east, level) in nodes {
                place.add(east, level);
            }
            place
        }

        fn add(&mut self, east: f64, level: i32) -> u32 {
            let [x, y, z] = centre(POS);
            self.nodes
                .register(level, NodeType::Normal, [x + east, y, z])
        }

        fn east(&self, key: u32) -> f64 {
            self.nodes.get(key).unwrap().pos[0] - centre(POS)[0]
        }

        fn level(&self, key: u32) -> i32 {
            self.nodes.get(key).unwrap().level
        }
    }

    impl Around for Place {
        fn pillars_stand(&self) -> bool {
            self.whole
        }
        fn node_at(&mut self, key: u32) -> Option<[f64; 3]> {
            self.nodes.get(key).map(|node| node.pos)
        }
        fn closest_node(&mut self) -> Option<u32> {
            self.nodes.closest_unlocked(centre(POS), RANGE, |_, _| true)
        }
        fn take_vis(&mut self) {
            self.nodes.draw_vis(centre(POS), 1, true, |_, _| true);
        }
        fn move_node(&mut self, key: u32, by: [f32; 3]) {
            let change = NodeChange {
                motion: by,
                ..NodeChange::default()
            };
            assert!(self.nodes.change(key, &change));
        }
    }

    fn at_speed() -> Core {
        Core {
            active: true,
            speed: 1.0,
            node: None,
        }
    }

    /// Ticks from a fresh clock; how often the clients were told.
    fn run(core: &mut Core, place: &mut Place, ticks: i32) -> usize {
        let mut count = 0;
        (0..ticks)
            .filter(|_| core.tick(POS, &mut count, place))
            .count()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn it_is_fast_enough_after_232_ticks_and_settles_at_1() {
        let mut core = Core {
            active: true,
            ..Core::default()
        };
        let mut ticks = 0;
        while !core.works() {
            core.spin();
            ticks += 1;
        }
        assert_eq!(ticks, 232);
        for _ in 0..20 {
            core.spin();
            assert!(core.speed < 1.012);
        }
        assert_eq!(core.speed, 1.0);
    }

    #[test]
    fn it_slows_down_to_rest_in_about_a_hundred_ticks() {
        let mut core = at_speed();
        core.active = false;
        for _ in 0..99 {
            core.spin();
        }
        assert!(core.speed > 0.0);
        for _ in 0..3 {
            core.spin();
        }
        assert!(core.rests());
    }

    #[test]
    fn nothing_happens_while_it_spins_up() {
        let mut place = Place::with(&[(5.0, 40)]);
        place.whole = false;
        let mut core = Core {
            active: true,
            ..Core::default()
        };
        assert_eq!(run(&mut core, &mut place, 220), 0);
        assert!(core.active && core.node.is_none());
        assert_eq!((place.east(0), place.level(0)), (5.0, 40));
    }

    #[test]
    fn it_pulls_the_closest_node_a_twentieth_of_a_block_every_20_ticks() {
        let mut place = Place::with(&[(11.0, 8), (-8.0, 8)]);
        let mut core = at_speed();
        assert_eq!(run(&mut core, &mut place, 19), 0);
        // Told once, when it found the node.
        assert_eq!(run(&mut core, &mut place, 200), 1);
        assert_eq!(core.node, Some(1));
        assert!(near(place.east(1), -7.5), "{}", place.east(1));
        assert_eq!(place.east(0), 11.0);
    }

    #[test]
    fn it_pulls_straight_towards_its_middle() {
        let mut place = Place::with(&[]);
        let [x, y, z] = centre(POS);
        let at = [x + 3.0, y + 4.0, z - 12.0];
        let key = place.nodes.register(8, NodeType::Normal, at);
        run(&mut at_speed(), &mut place, 20);
        let pos = place.nodes.get(key).unwrap().pos;
        // 13 blocks away.
        for (i, way) in [-3.0, -4.0, 12.0].into_iter().enumerate() {
            assert!(near(pos[i] - at[i], way / 13.0 / 20.0));
        }
    }

    #[test]
    fn a_node_closer_than_a_fifth_of_a_block_is_taken_in_and_ends_it() {
        let mut place = Place::with(&[(0.23, 8)]);
        let mut core = at_speed();
        run(&mut core, &mut place, 20);
        assert!(core.active && near(place.east(0), 0.18));
        assert_eq!(run(&mut core, &mut place, 20), 1);
        assert!(!core.active && near(place.east(0), 0.0));
        assert_eq!(core.node, Some(0));
    }

    #[test]
    fn it_reaches_24_blocks_and_stops_with_nothing_in_range() {
        let mut core = at_speed();
        run(&mut core, &mut Place::with(&[(24.0, 8)]), 20);
        assert!(core.active);
        let mut core = at_speed();
        assert_eq!(run(&mut core, &mut Place::with(&[(24.1, 8)]), 20), 1);
        assert!(!core.active);
    }

    #[test]
    fn it_costs_1_vis_every_80_ticks_from_a_node_that_serves_it() {
        // The closer one serves only 2 blocks, the farther one 10.
        let mut place = Place::with(&[(6.0, 8), (9.0, 40)]);
        run(&mut at_speed(), &mut place, 800);
        assert_eq!((place.level(0), place.level(1)), (8, 30));
        // Without any vis it still works.
        let mut place = Place::with(&[(6.0, 0)]);
        run(&mut at_speed(), &mut place, 80);
        assert!(near(place.east(0), 5.8));
    }

    #[test]
    fn a_broken_magnet_stops_and_goes_on_with_its_node_when_built_again() {
        let mut place = Place::with(&[(8.0, 40)]);
        let mut core = at_speed();
        run(&mut core, &mut place, 20);
        place.whole = false;
        assert_eq!(run(&mut core, &mut place, 80), 1);
        assert!(!core.active);
        assert!(near(place.east(0), 7.95));
        assert_eq!(place.level(0), 40);

        place.whole = true;
        run(&mut core, &mut place, 80);
        assert!(!core.active && near(place.east(0), 7.95));
        let closer = place.add(2.0, 8);
        core = Core {
            node: core.node,
            ..at_speed()
        };
        run(&mut core, &mut place, 20);
        assert!(near(place.east(0), 7.9) && place.east(closer) == 2.0);
    }

    #[test]
    fn it_notices_every_100_ticks_that_its_node_is_gone() {
        let mut place = Place::with(&[(5.0, 8), (9.0, 8)]);
        let mut core = at_speed();
        let mut count = 0;
        for tick in 1..=300 {
            if tick == 30 {
                place.nodes.delete(0);
            }
            if tick == 130 {
                place.nodes.delete(1);
            }
            core.tick(POS, &mut count, &mut place);
            match tick {
                99 => assert_eq!(core.node, Some(0)),
                100 | 199 => assert_eq!((core.active, core.node), (true, Some(1))),
                200 | 300 => assert_eq!((core.active, core.node), (false, None)),
                _ => {}
            }
        }
    }

    #[test]
    fn the_pillars_are_the_corners_one_and_two_below() {
        for y in [-1, -2] {
            for x in [-1, 1] {
                for z in [-1, 1] {
                    assert!(PILLARS.contains(&[x, y, z]));
                }
            }
        }
        assert!(PILLARS[..4].iter().all(|[_, y, _]| *y == -1));
        assert!(is_pillar("thaumrust_3:obsidian_tile"));
        assert!(!is_pillar("minecraft:obsidian"));
    }

    #[test]
    fn runes_go_round_the_upper_pillar_blocks_while_it_works() {
        let mut spin = Spin {
            core: at_speed(),
            ..Spin::default()
        };
        assert!((0..8).all(|_| spin.tick().is_none()), "it has no node");
        spin.core.node = Some(3);
        let lit: Vec<_> = (0..8).filter_map(|_| spin.tick()).collect();
        assert_eq!(lit, [PILLARS[1], PILLARS[2], PILLARS[3], PILLARS[0]]);
        assert_eq!((spin.count, spin.rotation), (16, 16.0));
        spin.core.active = false;
        assert!((0..8).all(|_| spin.tick().is_none()));
        assert_eq!(rune_color([0.0, 1.0]), [0.3, 0.0, 1.0]);
    }

    #[test]
    fn a_client_forgets_cores_that_are_gone() {
        let spins = Spins::new();
        spins.edit(POS, 1, |_| true, at_speed, |spin| spin.tick());
        spins.edit(POS, 1, |_| true, Core::default, |spin| spin.tick());
        let spin = spins.get(POS).unwrap();
        assert_eq!((spin.count, spin.core), (2, at_speed()));
        // Another core at the same place starts anew.
        spins.edit(POS, 2, |_| true, Core::default, |_| ());
        assert_eq!(spins.get(POS), Some(Spin::default()));
        spins.edit([0; 3], 3, |of| *of != 2, Core::default, |_| ());
        assert_eq!(spins.get(POS), None);
    }
}
