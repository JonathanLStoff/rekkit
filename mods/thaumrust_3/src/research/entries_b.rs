//! Research entries, part b: `Config#initResearch` from the Wand of Excavation
//! to the Infernal Furnace, in the order the original registers them.

use super::entry::{Entry, Icon};
use crate::aspects::aspect::Aspect::{
    Armor, Control, Craft, Crop, Destruction, Earth, Exchange, Fire, Flesh, Flight, Knowledge,
    Life, Magic, Metal as Metallum, Motion, Plant, Power, Rock, Spirit, Tool, Trap, Vision, Water,
    Weapon, Wind, Wood,
};
use Icon::{Index, Item};

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        "WANDEXCAVATE",
        &[(Metallum, 8), (Magic, 8), (Tool, 8), (Rock, 8)],
        -1,
        5,
        Item("thaumrust_3:wand_of_excavation"),
    )
    .parents(&["UTFT"]),
    Entry::new(
        "WANDEXCHANGE",
        &[(Exchange, 16), (Magic, 8), (Tool, 8)],
        -1,
        6,
        Item("thaumrust_3:wand_of_equal_trade"),
    )
    .parents(&["UTFT"]),
    Entry::new(
        "BOOTSTRAVELLER",
        &[
            (Motion, 24),
            (Flight, 24),
            (Armor, 16),
            (Earth, 16),
            (Water, 16),
        ],
        2,
        10,
        Item("thaumrust_3:boots_of_the_traveller"),
    )
    .parents(&["UTFT"])
    .hidden(),
    // The elemental tools, each behind a wand.
    Entry::new(
        "ELEMENTALAXE",
        &[(Water, 24), (Tool, 24), (Wood, 24), (Motion, 8)],
        3,
        5,
        Item("thaumrust_3:axe_of_the_stream"),
    )
    .parents(&["WANDFROST"])
    .hidden(),
    Entry::new(
        "ELEMENTALSWORD",
        &[(Wind, 24), (Weapon, 24), (Motion, 16), (Destruction, 16)],
        3,
        6,
        Item("thaumrust_3:sword_of_the_zephyr"),
    )
    .parents(&["WANDLIGHTNING"])
    .hidden(),
    Entry::new(
        "ELEMENTALPICKAXE",
        &[(Fire, 24), (Tool, 24), (Metallum, 24), (Vision, 8)],
        3,
        4,
        Item("thaumrust_3:pickaxe_of_the_core"),
    )
    .parents(&["WANDFIRE"])
    .hidden(),
    Entry::new(
        "ELEMENTALSHOVEL",
        &[(Earth, 24), (Tool, 24), (Craft, 16), (Destruction, 16)],
        -3,
        5,
        Item("thaumrust_3:shovel_of_the_earthmover"),
    )
    .parents(&["WANDEXCAVATE"])
    .hidden(),
    Entry::new(
        "ELEMENTALHOE",
        &[(Plant, 24), (Tool, 24), (Crop, 16), (Life, 16)],
        -3,
        6,
        Item("thaumrust_3:hoe_of_growth"),
    )
    .parents(&["WANDEXCHANGE"])
    .hidden(),
    // Golems.
    Entry::new(
        "GOLEMANCY",
        &[(Control, 16), (Motion, 16), (Spirit, 8), (Life, 8)],
        3,
        17,
        Item("thaumrust_3:wood_golem_worker"),
    )
    .parents(&["UTFT"])
    .special(),
    Entry::new(
        "GOLEMFAST",
        &[(Control, 8), (Exchange, 8), (Motion, 16)],
        4,
        19,
        Item("thaumrust_3:golem_animation_core_speed"),
    )
    .parents(&["GOLEMANCY"]),
    Entry::new(
        "GOLEMSMART",
        &[(Control, 8), (Exchange, 8), (Knowledge, 16)],
        4,
        20,
        Item("thaumrust_3:golem_animation_core_intelligence"),
    )
    .parents(&["GOLEMANCY"]),
    Entry::new(
        "GOLEMSIGHT",
        &[(Control, 8), (Exchange, 8), (Vision, 16)],
        2,
        19,
        Item("thaumrust_3:golem_animation_core_perception"),
    )
    .parents(&["GOLEMANCY"]),
    Entry::new(
        "GOLEMSTRONG",
        &[(Control, 8), (Exchange, 8), (Power, 16)],
        2,
        20,
        Item("thaumrust_3:golem_animation_core_strength"),
    )
    .parents(&["GOLEMANCY"]),
    Entry::new(
        "GOLEMSTONE",
        &[(Rock, 16), (Control, 4), (Exchange, 8), (Motion, 4)],
        3,
        15,
        Item("thaumrust_3:stone_golem_worker"),
    )
    .parents(&["GOLEMANCY"]),
    Entry::new(
        "GOLEMCLAY",
        &[(Earth, 16), (Control, 4), (Exchange, 8), (Motion, 4)],
        5,
        15,
        Item("thaumrust_3:clay_golem_worker"),
    )
    .parents(&["GOLEMSTONE"]),
    Entry::new(
        "GOLEMTALLOW",
        &[
            (Flesh, 8),
            (Craft, 8),
            (Control, 4),
            (Exchange, 8),
            (Motion, 4),
        ],
        7,
        15,
        Item("thaumrust_3:tallow_golem_worker"),
    )
    .parents(&["GOLEMCLAY", "TALLOW"])
    .hidden(),
    Entry::new(
        "GOLEMSTRAW",
        &[
            (Crop, 8),
            (Plant, 8),
            (Tool, 4),
            (Control, 4),
            (Exchange, 4),
            (Motion, 4),
        ],
        5,
        17,
        Item("thaumrust_3:straw_golem_worker"),
    )
    .parents(&["GOLEMANCY"]),
    Entry::new(
        "INFERNALFURNACE",
        &[
            (Fire, 16),
            (Rock, 16),
            (Control, 8),
            (Trap, 8),
            (Magic, 8),
            (Spirit, 8),
        ],
        -2,
        8,
        Index(2),
    )
    .parents(&["UTFT"])
    .hidden(),
];

#[cfg(test)]
mod tests {
    use super::super::entries_a;
    use super::super::list::ResearchList;
    use super::*;
    use std::collections::HashSet;

    fn keys(wanted: impl Fn(&Entry) -> bool) -> Vec<&'static str> {
        ENTRIES
            .iter()
            .filter(|e| wanted(e))
            .map(|e| e.key)
            .collect()
    }

    /// `build` rejects a repeated key or aspect and a link to a missing entry.
    /// No metal is given: nothing here may hang on a metal's entry.
    #[test]
    fn keys_are_unique_and_links_exist_together_with_part_a() {
        let a = ResearchList::build(&[entries_a::ENTRIES], &[]).unwrap();
        let both = ResearchList::build(&[entries_a::ENTRIES, ENTRIES], &[]).unwrap();
        assert_eq!(ENTRIES.len(), 18);
        assert_eq!(both.len(), a.len() + 18);
    }

    #[test]
    fn no_two_entries_share_a_place_on_the_map() {
        let mut places = HashSet::new();
        for e in entries_a::ENTRIES.iter().chain(ENTRIES) {
            assert!(places.insert((e.column, e.row)), "{}", e.key);
        }
    }

    #[test]
    fn flags_are_on_the_entries_the_original_marks() {
        assert_eq!(keys(|e| e.special), ["GOLEMANCY"]);
        assert_eq!(
            keys(|e| e.hidden),
            [
                "BOOTSTRAVELLER",
                "ELEMENTALAXE",
                "ELEMENTALSWORD",
                "ELEMENTALPICKAXE",
                "ELEMENTALSHOVEL",
                "ELEMENTALHOE",
                "GOLEMTALLOW",
                "INFERNALFURNACE"
            ]
        );
        assert!(keys(|e| e.stub || e.auto_unlock || e.lost || e.alternate).is_empty());
        assert!(keys(|e| e.needs.is_some()).is_empty());
        assert!(keys(|e| !e.siblings.is_empty() || !e.hidden_parents.is_empty()).is_empty());
    }

    #[test]
    fn main_aspect_of_every_entry() {
        let main: Vec<_> = ENTRIES
            .iter()
            .filter_map(|e| Some((e.key, e.main_aspect()?)))
            .collect();
        assert_eq!(
            main,
            [
                ("WANDEXCAVATE", Metallum),
                ("WANDEXCHANGE", Exchange),
                ("BOOTSTRAVELLER", Motion),
                ("ELEMENTALAXE", Water),
                ("ELEMENTALSWORD", Wind),
                ("ELEMENTALPICKAXE", Fire),
                ("ELEMENTALSHOVEL", Earth),
                ("ELEMENTALHOE", Plant),
                ("GOLEMANCY", Control),
                ("GOLEMFAST", Motion),
                ("GOLEMSMART", Knowledge),
                ("GOLEMSIGHT", Vision),
                ("GOLEMSTRONG", Power),
                ("GOLEMSTONE", Rock),
                ("GOLEMCLAY", Earth),
                ("GOLEMTALLOW", Flesh),
                ("GOLEMSTRAW", Crop),
                ("INFERNALFURNACE", Fire)
            ]
        );
    }
}
