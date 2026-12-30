//! Flux held by aura nodes (`AuraManager`, `AuraCalculationThread#checkFlux`):
//! how it gets there, and the events it sets off.
//!
//! An event goes in three steps. [`roll_event`] says whether a node has one,
//! [`FluxEvent::action`] what it does, and once the caller has done that in the
//! world, [`pay`] takes its cost. An event that did not work costs nothing.

use rekkit_core::util::XorShift64;

use super::node::{AuraNode, AuraNodes, NodeChange, NodeType};
use crate::aspects::{aspect::Aspect, list::AspectList};

/// [`roll_event`] rolls below this for each aspect.
const EVENT_ROLL: u64 = 2500;

/// The most creatures one [`Action::Effect`] reaches.
pub const EFFECT_CREATURES: usize = 3;

/// What [`random_flux`] picks from when it takes neither the biome's aspect nor
/// `Flux`. An aspect listed twice is twice as likely.
const RANDOM_ASPECTS: [Aspect; 20] = [
    Aspect::Wind,
    Aspect::Wind,
    Aspect::Motion,
    Aspect::Fire,
    Aspect::Fire,
    Aspect::Power,
    Aspect::Water,
    Aspect::Water,
    Aspect::Cold,
    Aspect::Earth,
    Aspect::Earth,
    Aspect::Rock,
    Aspect::Poison,
    Aspect::Plant,
    Aspect::Wood,
    Aspect::Magic,
    Aspect::Magic,
    Aspect::Beast,
    Aspect::Death,
    Aspect::Weather,
];

/// Gives spilled aspects to the nearest loaded node that serves the position
/// (`addFluxToClosest`) and returns its key. With no such node they are lost.
pub fn spill(
    nodes: &mut AuraNodes,
    pos: [f64; 3],
    spilled: &AspectList,
    loaded: impl Fn(i32, i32) -> bool,
) -> Option<u32> {
    let flux: AspectList = spilled.iter().filter(|&(_, amount)| amount > 0).collect();
    if flux.is_empty() {
        return None;
    }
    let (_, key) = nodes
        .within_base(pos, loaded)
        .into_iter()
        .filter_map(|key| nodes.get(key))
        .filter(|node| node.serves(pos))
        .map(|node| (node.distance_sq(pos), node.key))
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    nodes.change(key, &flux_change(flux));
    Some(key)
}

/// A change of a node's flux alone.
pub fn flux_change(flux: AspectList) -> NodeChange {
    NodeChange {
        flux,
        ..NodeChange::default()
    }
}

/// Random flux to add to a node (`addRandomFlux`): each try has a chance of 1 in
/// 5 to give 1 of something. `biome` is the aspect of the biome at the node.
pub fn random_flux(rng: &mut XorShift64, biome: Aspect, tries: u32) -> AspectList {
    let mut flux = AspectList::new();
    for _ in 0..tries {
        if rng.below(5) != 0 {
            continue;
        }
        let aspect = match rng.below(3) {
            0 => biome,
            1 => RANDOM_ASPECTS[rng.below(RANDOM_ASPECTS.len() as u64) as usize],
            _ => Aspect::Flux,
        };
        flux.add(aspect, 1);
    }
    flux
}

/// The change that takes random flux from a node (`removeRandomFlux`): each try
/// has a chance of 1 in 5 to take 1. As in the original only the node's first
/// aspect ever goes.
pub fn random_removal(rng: &mut XorShift64, held: &AspectList, tries: u32) -> AspectList {
    let mut flux = AspectList::new();
    if let Some((aspect, amount)) = held.iter().next() {
        for _ in 0..tries {
            if rng.below(5) == 0 && -flux.amount(aspect) < amount {
                flux.add(aspect, -1);
            }
        }
    }
    flux
}

/// The average amount of the aspects in a list, rounded down; 0 if it is empty.
pub fn average(flux: &AspectList) -> i32 {
    let total: i32 = flux.iter().map(|(_, amount)| amount).sum();
    total / (flux.len() as i32).max(1)
}

/// How a node's type changes its flux in one update; often not at all. `biome`
/// is the aspect of the biome at the node.
pub fn type_flux(rng: &mut XorShift64, node: &AuraNode, biome: Aspect) -> AspectList {
    let average = average(&node.flux).max(0) as u64;
    match node.kind {
        NodeType::Pure if rng.below(20) == 0 => random_removal(rng, &node.flux, 1),
        NodeType::Dark if rng.below(5 + average) == 0 => {
            let aspect = if rng.below(2) == 0 {
                Aspect::Evil
            } else {
                Aspect::Death
            };
            [(aspect, 1)].into_iter().collect()
        }
        NodeType::Unstable if rng.below(1 + average) == 0 => random_flux(rng, biome, 1),
        _ => AspectList::new(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSize {
    Minor,
    Moderate,
    Major,
}

impl EventSize {
    /// The flux an event needs, and uses up if it works.
    pub const fn cost(self) -> i32 {
        match self {
            Self::Minor => 10,
            Self::Moderate => 25,
            Self::Major => 50,
        }
    }

    /// What a roll below [`EVENT_ROLL`] gives with this much of an aspect.
    fn from_roll(roll: u64, amount: i32) -> Option<Self> {
        let size = match roll {
            0..=9 => Self::Minor,
            10..=14 => Self::Moderate,
            15..=19 => Self::Major,
            _ => return None,
        };
        (amount >= size.cost()).then_some(size)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FluxEvent {
    pub aspect: Aspect,
    pub size: EventSize,
}

/// Rolls once for each aspect of a node, until one sets off an event
/// (`checkFlux`).
pub fn roll_event(rng: &mut XorShift64, flux: &AspectList) -> Option<FluxEvent> {
    flux.iter().find_map(|(aspect, amount)| {
        let size = EventSize::from_roll(rng.below(EVENT_ROLL), amount)?;
        Some(FluxEvent { aspect, size })
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluxMob {
    AngryZombie,
    GiantAngryZombie,
    Firebat,
    Witch,
}

/// What an event does in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// A wisp of this aspect appears at the node.
    Wisp(Aspect),
    /// Lightning strikes a creature near the node that is under the open sky.
    Lightning,
    /// Up to [`EFFECT_CREATURES`] creatures near the node get this effect at its
    /// first level, each for its own [`effect_ticks`].
    Effect(&'static str),
    /// A creature appears, [`mob_spread`] away at most.
    Mob(FluxMob),
    /// Bone meal works on the surface, [`growth_spread`] away at most.
    Growth,
    /// Rain starts; does not work if it rains already.
    Rain,
    /// A thunderstorm starts; does not work if it rains already.
    Thunderstorm,
    /// Nothing happens, but the flux is used up.
    OnlyRemove,
}

impl FluxEvent {
    /// What the event does; `None` if nothing, and then it costs nothing.
    pub fn action(self, rng: &mut XorShift64) -> Option<Action> {
        match self.size {
            EventSize::Minor if rng.below(3) == 0 => Some(Action::Wisp(self.aspect)),
            EventSize::Minor => minor_action(self.aspect),
            EventSize::Moderate => match self.aspect {
                Aspect::Pure => Some(Action::OnlyRemove),
                Aspect::Weather => (rng.below(10) == 0).then_some(Action::Rain),
                Aspect::Death => Some(Action::Mob(FluxMob::GiantAngryZombie)),
                _ => None,
            },
            EventSize::Major => match self.aspect {
                Aspect::Pure => Some(Action::OnlyRemove),
                Aspect::Weather | Aspect::Power => Some(Action::Thunderstorm),
                _ => None,
            },
        }
    }
}

/// What a minor event does when it does not make a wisp.
fn minor_action(aspect: Aspect) -> Option<Action> {
    Some(match aspect {
        Aspect::Pure => Action::OnlyRemove,
        Aspect::Power | Aspect::Destruction => Action::Lightning,
        Aspect::Death => Action::Mob(FluxMob::AngryZombie),
        Aspect::Evil => Action::Mob(FluxMob::Witch),
        Aspect::Fire => Action::Mob(FluxMob::Firebat),
        Aspect::Poison | Aspect::Insect => Action::Effect("minecraft:poison"),
        Aspect::Dark | Aspect::Void => Action::Effect("minecraft:blindness"),
        Aspect::Armor => Action::Effect("minecraft:resistance"),
        Aspect::Motion => Action::Effect("minecraft:speed"),
        Aspect::Flight => Action::Effect("minecraft:jump_boost"),
        Aspect::Tool => Action::Effect("minecraft:haste"),
        Aspect::Rock => Action::Effect("minecraft:mining_fatigue"),
        Aspect::Cold => Action::Effect("minecraft:slowness"),
        Aspect::Sound | Aspect::Knowledge | Aspect::Fungus => Action::Effect("minecraft:nausea"),
        Aspect::Crop | Aspect::Plant | Aspect::Wood => Action::Growth,
        _ => return None,
    })
}

/// Takes the cost of an event that worked from its node; false if the node is
/// gone. A node that no longer has enough of the aspect keeps what it has.
pub fn pay(nodes: &mut AuraNodes, key: u32, event: FluxEvent) -> bool {
    let cost = [(event.aspect, -event.size.cost())].into_iter().collect();
    nodes.change(key, &flux_change(cost))
}

/// How long an [`Action::Effect`] lasts for one creature.
pub fn effect_ticks(rng: &mut XorShift64) -> u32 {
    100 + rng.below(200) as u32
}

/// The spread of [`Action::Mob`] around a node with this base, for [`offset`].
pub const fn mob_spread(base: i32) -> i32 {
    base / 4 / 3
}

/// The spread of [`Action::Growth`] around a node with this base, for [`offset`].
pub const fn growth_spread(base: i32) -> i32 {
    base / 8
}

/// A random distance from the node on one axis, less than `spread` either way.
/// Without a spread it is 0; the original threw an exception there.
pub fn offset(rng: &mut XorShift64, spread: i32) -> i32 {
    let Some(spread) = u64::try_from(spread).ok().filter(|&spread| spread > 0) else {
        return 0;
    };
    rng.below(spread) as i32 - rng.below(spread) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use EventSize::*;

    fn rng() -> XorShift64 {
        XorShift64::new(0x5EED_1234_ABCD)
    }

    fn list(entries: &[(Aspect, i32)]) -> AspectList {
        entries.iter().copied().collect()
    }

    fn everywhere(_: i32, _: i32) -> bool {
        true
    }

    /// A store with one node that holds this flux.
    fn node_with(kind: NodeType, flux: &[(Aspect, i32)]) -> (AuraNodes, u32) {
        let mut nodes = AuraNodes::new();
        let key = nodes.register(100, kind, [0.0; 3]);
        nodes.change(key, &flux_change(list(flux)));
        (nodes, key)
    }

    /// Asserts that `hits` of `runs` is about 1 in `one_in`.
    fn assert_chance(hits: usize, runs: usize, one_in: f64) {
        let expected = runs as f64 / one_in;
        assert!(
            (hits as f64 - expected).abs() < 5.0 * expected.sqrt(),
            "{hits} of {runs}, expected about {expected}"
        );
    }

    #[test]
    fn a_spill_goes_to_the_nearest_serving_node() {
        let mut nodes = AuraNodes::new();
        let big = nodes.register(400, NodeType::Normal, [10.0, 0.0, 0.0]);
        let near = nodes.register(40, NodeType::Normal, [5.0, 0.0, 0.0]);
        // The nearest of all, but it serves only 1 block.
        let weak = nodes.register(4, NodeType::Normal, [2.0, 0.0, 0.0]);
        let spilled = list(&[(Aspect::Fire, 7), (Aspect::Water, 0), (Aspect::Evil, -3)]);

        assert_eq!(
            spill(&mut nodes, [0.0; 3], &spilled, everywhere),
            Some(near)
        );
        assert_eq!(nodes.get(near).unwrap().flux, list(&[(Aspect::Fire, 7)]));
        assert!(nodes.get(big).unwrap().flux.is_empty());
        assert!(nodes.get(weak).unwrap().flux.is_empty());
    }

    #[test]
    fn a_spill_out_of_reach_or_unloaded_or_empty_is_lost() {
        let (mut nodes, key) = node_with(NodeType::Normal, &[]);
        let fire = list(&[(Aspect::Fire, 7)]);
        assert_eq!(spill(&mut nodes, [25.1, 0.0, 0.0], &fire, everywhere), None);
        assert_eq!(spill(&mut nodes, [0.0; 3], &fire, |_, _| false), None);
        assert_eq!(spill(&mut nodes, [0.0; 3], &list(&[]), everywhere), None);
        assert!(nodes.get(key).unwrap().flux.is_empty());
        assert_eq!(
            spill(&mut nodes, [25.0, 0.0, 0.0], &fire, everywhere),
            Some(key)
        );
    }

    #[test]
    fn a_node_holds_100_of_each_aspect() {
        let (mut nodes, key) = node_with(NodeType::Normal, &[(Aspect::Fire, 95)]);
        let spilled = list(&[(Aspect::Fire, 10), (Aspect::Water, 250), (Aspect::Evil, 99)]);
        spill(&mut nodes, [0.0; 3], &spilled, everywhere);
        assert_eq!(
            nodes.get(key).unwrap().flux,
            list(&[
                (Aspect::Fire, 100),
                (Aspect::Water, 100),
                (Aspect::Evil, 99)
            ])
        );
    }

    #[test]
    fn random_flux_has_the_originals_chances() {
        let runs = 600_000;
        let flux = random_flux(&mut rng(), Aspect::Eldritch, runs);
        let amount = |aspect| flux.amount(aspect) as usize;
        let runs = runs as usize;
        assert_chance(amount(Aspect::Eldritch), runs, 15.0);
        assert_chance(amount(Aspect::Flux), runs, 15.0);
        for twice in [
            Aspect::Wind,
            Aspect::Fire,
            Aspect::Water,
            Aspect::Earth,
            Aspect::Magic,
        ] {
            assert_chance(amount(twice), runs, 150.0);
        }
        for once in [
            Aspect::Motion,
            Aspect::Power,
            Aspect::Cold,
            Aspect::Rock,
            Aspect::Poison,
            Aspect::Plant,
            Aspect::Wood,
            Aspect::Beast,
            Aspect::Death,
            Aspect::Weather,
        ] {
            assert_chance(amount(once), runs, 300.0);
        }
        assert_eq!(flux.len(), 17);
        assert!(random_flux(&mut rng(), Aspect::Eldritch, 0).is_empty());
    }

    #[test]
    fn random_removal_takes_the_first_aspect_and_no_more_than_there_is() {
        let held = list(&[(Aspect::Evil, 50), (Aspect::Wind, 3)]);
        let mut rng = rng();
        assert_eq!(
            random_removal(&mut rng, &held, 1000),
            list(&[(Aspect::Wind, -3)])
        );
        assert!(random_removal(&mut rng, &list(&[]), 1000).is_empty());
        let taken = (0..50_000)
            .filter(|_| !random_removal(&mut rng, &held, 1).is_empty())
            .count();
        assert_chance(taken, 50_000, 5.0);
    }

    #[test]
    fn the_average_is_rounded_down() {
        assert_eq!(average(&list(&[])), 0);
        assert_eq!(average(&list(&[(Aspect::Fire, 4), (Aspect::Evil, 9)])), 6);
    }

    #[test]
    fn each_node_type_changes_its_flux_its_own_way() {
        const RUNS: usize = 200_000;
        let mut rng = rng();
        let mut changes = |kind, held: &[(Aspect, i32)]| -> Vec<AspectList> {
            let (nodes, key) = node_with(kind, held);
            let node = nodes.get(key).unwrap();
            (0..RUNS)
                .map(|_| type_flux(&mut rng, node, Aspect::Eldritch))
                .filter(|flux| !flux.is_empty())
                .collect()
        };
        let held = [(Aspect::Fire, 4), (Aspect::Evil, 9)];

        assert!(changes(NodeType::Normal, &held).is_empty());

        let pure = changes(NodeType::Pure, &held);
        assert_chance(pure.len(), RUNS, 100.0);
        assert!(pure.iter().all(|f| *f == list(&[(Aspect::Fire, -1)])));
        assert!(changes(NodeType::Pure, &[]).is_empty());

        assert_chance(changes(NodeType::Dark, &[]).len(), RUNS, 5.0);
        let dark = changes(NodeType::Dark, &held);
        assert_chance(dark.len(), RUNS, 11.0);
        let evil = list(&[(Aspect::Evil, 1)]);
        let death = list(&[(Aspect::Death, 1)]);
        assert!(dark.iter().all(|f| *f == evil || *f == death));
        assert_chance(dark.iter().filter(|f| **f == evil).count(), RUNS, 22.0);

        assert_chance(changes(NodeType::Unstable, &[]).len(), RUNS, 5.0);
        let unstable = changes(NodeType::Unstable, &held);
        assert_chance(unstable.len(), RUNS, 35.0);
        assert!(
            unstable
                .iter()
                .all(|f| f.iter().map(|(_, amount)| amount).eq([1]))
        );
    }

    #[test]
    fn the_event_roll_limits() {
        for (roll, amount, size) in [
            (0, 9, None),
            (0, 10, Some(Minor)),
            (9, 10, Some(Minor)),
            (9, 100, Some(Minor)),
            (10, 24, None),
            (10, 25, Some(Moderate)),
            (14, 25, Some(Moderate)),
            (14, 100, Some(Moderate)),
            (15, 49, None),
            (15, 50, Some(Major)),
            (19, 50, Some(Major)),
            (20, 100, None),
            (EVENT_ROLL - 1, 100, None),
        ] {
            assert_eq!(EventSize::from_roll(roll, amount), size, "{roll} {amount}");
        }
    }

    #[test]
    fn a_node_rolls_for_each_aspect_that_has_enough() {
        const RUNS: usize = 1_000_000;
        let mut rng = rng();
        let flux = list(&[(Aspect::Fire, 9), (Aspect::Death, 25), (Aspect::Evil, 50)]);
        let events: Vec<FluxEvent> = (0..RUNS)
            .filter_map(|_| roll_event(&mut rng, &flux))
            .collect();
        let count = |aspect, size| {
            let event = FluxEvent { aspect, size };
            events.iter().filter(|&&e| e == event).count()
        };
        assert_chance(count(Aspect::Death, Minor), RUNS, 250.0);
        assert_chance(count(Aspect::Death, Moderate), RUNS, 500.0);
        assert_eq!(count(Aspect::Death, Major), 0);
        assert_chance(count(Aspect::Evil, Minor), RUNS, 250.0);
        assert_chance(count(Aspect::Evil, Moderate), RUNS, 500.0);
        assert_chance(count(Aspect::Evil, Major), RUNS, 500.0);
        assert!(events.iter().all(|e| e.aspect != Aspect::Fire));
        assert_eq!(roll_event(&mut rng, &list(&[])), None);
    }

    /// The action of a minor event that makes no wisp, for every aspect.
    fn minor_table(aspect: Aspect) -> Option<Action> {
        const TABLE: &[(Action, &[Aspect])] = &[
            (Action::OnlyRemove, &[Aspect::Pure]),
            (Action::Lightning, &[Aspect::Power, Aspect::Destruction]),
            (Action::Mob(FluxMob::AngryZombie), &[Aspect::Death]),
            (Action::Mob(FluxMob::Witch), &[Aspect::Evil]),
            (Action::Mob(FluxMob::Firebat), &[Aspect::Fire]),
            (
                Action::Effect("minecraft:poison"),
                &[Aspect::Poison, Aspect::Insect],
            ),
            (
                Action::Effect("minecraft:blindness"),
                &[Aspect::Dark, Aspect::Void],
            ),
            (Action::Effect("minecraft:resistance"), &[Aspect::Armor]),
            (Action::Effect("minecraft:speed"), &[Aspect::Motion]),
            (Action::Effect("minecraft:jump_boost"), &[Aspect::Flight]),
            (Action::Effect("minecraft:haste"), &[Aspect::Tool]),
            (Action::Effect("minecraft:mining_fatigue"), &[Aspect::Rock]),
            (Action::Effect("minecraft:slowness"), &[Aspect::Cold]),
            (
                Action::Effect("minecraft:nausea"),
                &[Aspect::Sound, Aspect::Knowledge, Aspect::Fungus],
            ),
            (Action::Growth, &[Aspect::Crop, Aspect::Plant, Aspect::Wood]),
        ];
        TABLE
            .iter()
            .find(|(_, aspects)| aspects.contains(&aspect))
            .map(|&(action, _)| action)
    }

    #[test]
    fn the_whole_event_table() {
        const RUNS: usize = 3000;
        let mut rng = rng();
        for &aspect in Aspect::ALL {
            let mut actions = |size| -> Vec<Option<Action>> {
                let event = FluxEvent { aspect, size };
                (0..RUNS).map(|_| event.action(&mut rng)).collect()
            };

            let wisp = Some(Action::Wisp(aspect));
            let (wisps, others): (Vec<_>, Vec<_>) =
                actions(Minor).into_iter().partition(|a| *a == wisp);
            assert_chance(wisps.len(), RUNS, 3.0);
            let expected = minor_table(aspect);
            assert!(others.iter().all(|a| *a == expected), "minor {aspect:?}");

            let moderate = actions(Moderate);
            if aspect == Aspect::Weather {
                let rain = moderate.iter().flatten().count();
                assert_chance(rain, RUNS, 10.0);
                assert!(moderate.iter().flatten().all(|a| *a == Action::Rain));
            } else {
                let expected = match aspect {
                    Aspect::Pure => Some(Action::OnlyRemove),
                    Aspect::Death => Some(Action::Mob(FluxMob::GiantAngryZombie)),
                    _ => None,
                };
                assert!(
                    moderate.iter().all(|a| *a == expected),
                    "moderate {aspect:?}"
                );
            }

            let expected = match aspect {
                Aspect::Pure => Some(Action::OnlyRemove),
                Aspect::Weather | Aspect::Power => Some(Action::Thunderstorm),
                _ => None,
            };
            assert!(
                actions(Major).iter().all(|a| *a == expected),
                "major {aspect:?}"
            );
        }
    }

    #[test]
    fn an_event_that_worked_costs_10_25_or_50_of_its_aspect() {
        for (size, cost) in [(Minor, 10), (Moderate, 25), (Major, 50)] {
            let aspect = Aspect::Pure;
            let held = [(aspect, 60), (Aspect::Evil, 60)];
            let (mut nodes, key) = node_with(NodeType::Normal, &held);
            assert!(pay(&mut nodes, key, FluxEvent { aspect, size }));
            assert_eq!(
                nodes.get(key).unwrap().flux,
                list(&[(aspect, 60 - cost), (Aspect::Evil, 60)])
            );
        }
    }

    #[test]
    fn paying_the_last_flux_or_too_little_or_at_no_node() {
        let event = FluxEvent {
            aspect: Aspect::Weather,
            size: Major,
        };
        let (mut nodes, key) = node_with(NodeType::Normal, &[(Aspect::Weather, 50)]);
        assert!(pay(&mut nodes, key, event));
        assert!(nodes.get(key).unwrap().flux.is_empty());

        let little = [(Aspect::Weather, 49)];
        let (mut nodes, key) = node_with(NodeType::Normal, &little);
        assert!(pay(&mut nodes, key, event));
        assert_eq!(nodes.get(key).unwrap().flux, list(&little));

        assert!(!pay(&mut nodes, key + 1, event));
    }

    #[test]
    fn effects_last_5_to_15_seconds() {
        let mut rng = rng();
        let ticks: Vec<u32> = (0..20_000).map(|_| effect_ticks(&mut rng)).collect();
        assert_eq!(ticks.iter().min(), Some(&100));
        assert_eq!(ticks.iter().max(), Some(&299));
    }

    #[test]
    fn events_spread_with_the_base_and_not_at_all_at_a_low_one() {
        assert_eq!(
            [0, 4, 11, 12, 23, 24, 100].map(mob_spread),
            [0, 0, 0, 1, 1, 2, 8]
        );
        assert_eq!([0, 4, 7, 8, 100].map(growth_spread), [0, 0, 0, 1, 12]);
        let mut rng = rng();
        assert_eq!([-1, 0, 1].map(|spread| offset(&mut rng, spread)), [0; 3]);
        let offsets: Vec<i32> = (0..5000).map(|_| offset(&mut rng, 8)).collect();
        assert_eq!(offsets.iter().min(), Some(&-7));
        assert_eq!(offsets.iter().max(), Some(&7));
    }
}
