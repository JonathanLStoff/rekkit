//! The infused stones (`BlockCustomOre` meta 1 to 6): their dealings with aura nodes, their experience and
//! their colours.

/// One random tick in this many looks at the nodes.
pub const TICK_ODDS: i32 = 500;
/// One look in this many, for each node, may turn plain stone.
const SPREAD_ODDS: i32 = 50;
/// What a stone gives a drained node, or a dull one takes from an overfull node.
const CHARGE: i32 = 10;
/// How far over its base a node must be before stone turns, and what each stone costs it.
const SPREAD_OVER: i32 = 100;
const SPREAD_COST: i32 = 50;
/// One dull stone in this many goes by the biome when no infused stone touches it.
const BIOME_ODDS: i32 = 3;
/// The sparkles of a hit, on all particles.
pub const SPARKLES: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Air,
    Fire,
    Water,
    Earth,
    Vis,
    Dull,
}

impl Kind {
    /// In the order of the original's metadata, from 1.
    pub const ALL: [Self; 6] = [
        Self::Air,
        Self::Fire,
        Self::Water,
        Self::Earth,
        Self::Vis,
        Self::Dull,
    ];
    /// Those with an element, in the order in which a dull stone looks for them.
    const ELEMENTS: [Self; 5] = [Self::Air, Self::Fire, Self::Water, Self::Earth, Self::Vis];

    pub const fn block(self) -> &'static str {
        match self {
            Self::Air => "thaumrust_3:air_infused_stone",
            Self::Fire => "thaumrust_3:fire_infused_stone",
            Self::Water => "thaumrust_3:water_infused_stone",
            Self::Earth => "thaumrust_3:earth_infused_stone",
            Self::Vis => "thaumrust_3:vis_infused_stone",
            Self::Dull => "thaumrust_3:dull_infused_stone",
        }
    }

    pub fn of_block(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.block() == id)
    }

    /// The stone of an aspect's element, 1 to 5.
    fn of_element(element: u8) -> Self {
        let index = usize::from(element).wrapping_sub(1);
        Self::ELEMENTS.get(index).copied().unwrap_or(Self::Air)
    }

    /// The colour of the overlay (`BlockCustomOreItem.colors`), ARGB.
    pub const fn color(self) -> u32 {
        match self {
            Self::Air => 0xFFFF_FF7E,
            Self::Fire => 0xFFFF_3C01,
            Self::Water => 0xFF00_90FF,
            Self::Earth => 0xFF00_A000,
            Self::Vis => 0xFFAA_32FC,
            Self::Dull => 0xFFB0_B0BC,
        }
    }

    /// The colour number of the sparkles of a hit (`UtilsFX#infusedStoneSparkle`); dull stone has none.
    pub const fn sparkle(self) -> Option<i32> {
        match self {
            Self::Air => Some(1),
            Self::Fire => Some(4),
            Self::Water => Some(2),
            Self::Earth => Some(3),
            Self::Vis => Some(0),
            Self::Dull => None,
        }
    }
}

/// What touches a stone on one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beside {
    /// Plain stone, which can turn.
    Stone,
    Infused(Kind),
    Other,
}

/// The six neighbours, in the order in which they are looked at: down, up, north, south, west, east.
pub const SIDES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// A trade with one node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade {
    pub node: u32,
    /// The change to the node's level.
    pub vis: i32,
    /// The block that changes, from the stone: itself or a neighbour.
    pub at: [i32; 3],
    pub becomes: Kind,
}

/// What a stone does once its random tick has hit [`TICK_ODDS`] (`BlockCustomOre#b`). `nodes` are key, level
/// and base level of those in range, in their order; `biome` is the element of the biome's aspect; `draw` gives
/// a number from 0 to below its bound.
pub fn trade(
    kind: Kind,
    nodes: &[(u32, i32, i32)],
    beside: [Beside; 6],
    biome: u8,
    mut draw: impl FnMut(i32) -> i32,
) -> Option<Trade> {
    if kind == Kind::Dull {
        let (node, ..) = *nodes
            .iter()
            .find(|(_, level, base)| level - CHARGE >= *base)?;
        return Some(Trade {
            node,
            vis: -CHARGE,
            at: [0; 3],
            becomes: element(beside, biome, draw),
        });
    }
    let stone = beside.iter().position(|side| *side == Beside::Stone);
    for &(node, level, base) in nodes {
        if level + CHARGE <= base {
            return Some(Trade {
                node,
                vis: CHARGE,
                at: [0; 3],
                becomes: Kind::Dull,
            });
        }
        let spreads = draw(SPREAD_ODDS) == 0 && level - SPREAD_OVER >= base;
        if let Some(side) = stone.filter(|_| spreads) {
            return Some(Trade {
                node,
                vis: -SPREAD_COST,
                at: SIDES[side],
                becomes: kind,
            });
        }
    }
    None
}

/// The element a dull stone gains.
fn element(beside: [Beside; 6], biome: u8, mut draw: impl FnMut(i32) -> i32) -> Kind {
    let touching = Kind::ELEMENTS
        .into_iter()
        .find(|kind| beside.contains(&Beside::Infused(*kind)));
    touching.unwrap_or_else(|| {
        if draw(BIOME_ODDS) == 0 {
            Kind::of_element(biome)
        } else {
            Kind::ELEMENTS[draw(5).clamp(0, 4) as usize]
        }
    })
}

/// The experience of a broken stone, silk touch or not: 3 to 7, and 1 more for each level of fortune.
pub fn experience(fortune: u32, mut draw: impl FnMut(i32) -> i32) -> u32 {
    let shards = 1 + draw(2).unsigned_abs() + fortune;
    2 + draw(4).unsigned_abs() + shards
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;
    use serde_json::Value;

    const NOTHING: [Beside; 6] = [Beside::Other; 6];

    /// Answers the draws from a list, and fails on one too many.
    fn draws(list: &[i32]) -> impl FnMut(i32) -> i32 + '_ {
        let mut left = list.iter();
        move |bound| {
            let draw = *left.next().expect("a draw too many");
            assert!((0..bound).contains(&draw), "{draw} of {bound}");
            draw
        }
    }

    #[test]
    fn an_element_stone_gives_10_vis_from_10_under_the_base() {
        for kind in Kind::ELEMENTS {
            let given = trade(kind, &[(7, 90, 100)], NOTHING, 1, draws(&[]));
            let expected = Trade {
                node: 7,
                vis: 10,
                at: [0; 3],
                becomes: Kind::Dull,
            };
            assert_eq!(given, Some(expected));
            let near = trade(kind, &[(7, 91, 100)], NOTHING, 1, draws(&[0]));
            assert_eq!(near, None);
        }
    }

    #[test]
    fn the_first_node_with_room_gets_the_vis() {
        let nodes = [(1, 100, 100), (2, 50, 100), (3, 0, 100)];
        let given = trade(Kind::Air, &nodes, NOTHING, 1, draws(&[1])).unwrap();
        assert_eq!(given.node, 2);
        assert_eq!(trade(Kind::Air, &[], NOTHING, 1, draws(&[])), None);
    }

    #[test]
    fn stone_turns_1_time_in_50_from_100_over_the_base() {
        let mut beside = NOTHING;
        beside[3] = Beside::Stone;
        beside[5] = Beside::Stone;
        let turn = |level, draw| trade(Kind::Fire, &[(4, level, 10)], beside, 1, draws(&[draw]));
        let expected = Trade {
            node: 4,
            vis: -50,
            at: [0, 0, 1],
            becomes: Kind::Fire,
        };
        assert_eq!(turn(110, 0), Some(expected));
        assert_eq!(turn(109, 0), None);
        assert!((1..50).all(|draw| turn(110, draw).is_none()));
    }

    #[test]
    fn without_stone_beside_it_the_next_node_is_asked() {
        let nodes = [(1, 500, 10), (2, 0, 10)];
        let beside = [Beside::Infused(Kind::Dull); 6];
        let given = trade(Kind::Vis, &nodes, beside, 1, draws(&[0])).unwrap();
        assert_eq!((given.node, given.vis), (2, 10));
    }

    #[test]
    fn a_dull_stone_takes_10_vis_from_10_over_the_base() {
        let nodes = [(1, 19, 10), (2, 20, 10), (3, 90, 10)];
        let taken = trade(Kind::Dull, &nodes, NOTHING, 2, draws(&[0])).unwrap();
        assert_eq!((taken.node, taken.vis, taken.at), (2, -10, [0; 3]));
        assert_eq!(trade(Kind::Dull, &nodes[..1], NOTHING, 2, draws(&[])), None);
    }

    #[test]
    fn a_dull_stone_takes_the_first_element_that_touches_it() {
        // The sides in the opposite order of the elements, so that only theirs decides.
        for first in 0..5 {
            let mut beside = [Beside::Infused(Kind::Dull); 6];
            for (i, kind) in Kind::ELEMENTS.into_iter().enumerate().skip(first) {
                beside[5 - i] = Beside::Infused(kind);
            }
            assert_eq!(element(beside, 1, draws(&[])), Kind::ELEMENTS[first]);
        }
    }

    #[test]
    fn alone_a_dull_stone_goes_1_time_in_3_by_the_biome() {
        let fire = Aspect::Fire.element();
        assert_eq!(element(NOTHING, fire, draws(&[0])), Kind::Fire);
        for (i, kind) in Kind::ELEMENTS.into_iter().enumerate() {
            assert_eq!(element(NOTHING, fire, draws(&[1, i as i32])), kind);
            assert_eq!(element(NOTHING, fire, draws(&[2, i as i32])), kind);
            assert_eq!(element(NOTHING, i as u8 + 1, draws(&[0])), kind);
        }
    }

    #[test]
    fn experience_is_3_to_7_and_1_more_a_level_of_fortune() {
        for fortune in 0..4 {
            let mut all: Vec<_> = (0..8)
                .map(|n| experience(fortune, draws(&[n % 2, n / 2])))
                .collect();
            all.sort_unstable();
            let expected = [3, 4, 4, 5, 5, 6, 6, 7].map(|points| points + fortune);
            assert_eq!(all, expected);
        }
    }

    #[test]
    fn a_stone_has_the_colour_of_its_item() {
        let root = env!("CARGO_MANIFEST_DIR");
        for kind in Kind::ALL {
            let name = kind.block().strip_prefix("thaumrust_3:").unwrap();
            let path = format!("{root}/content/assets/thaumrust_3/items/{name}.json");
            let item: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let tint = item["model"]["tints"][0]["value"].as_i64().unwrap();
            assert_eq!(tint as u32, kind.color(), "{name}");
            assert_eq!(Kind::of_block(kind.block()), Some(kind));
        }
        assert_eq!(Kind::of_block("minecraft:stone"), None);
    }

    #[test]
    fn only_dull_stone_does_not_sparkle() {
        let sparkles = Kind::ALL.map(Kind::sparkle);
        let expected = [Some(1), Some(4), Some(2), Some(3), Some(0), None];
        assert_eq!(sparkles, expected);
    }
}
