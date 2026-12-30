//! Research entries, part d: `Config#initResearch` from the tiny Fez to the
//! end, in the order the original registers them.

use super::entry::{Entry, Icon};
use crate::aspects::aspect::Aspect::{
    Armor, Beast, Cloth, Control, Crop, Crystal, Death, Earth, Exchange, Flesh, Flower, Flux,
    Fungus, Insect, Knowledge, Life, Magic, Mechanism, Metal, Motion, Plant, Poison, Power, Rock,
    Sound, Spirit, Tool, Valuable, Vision, Void, Weapon, Wind, Wood,
};
use Icon::{Index, Item};

pub const ENTRIES: &[Entry] = &[
    // What golems wear. Only found by chance, so nothing links to these.
    Entry::new(
        "TINYFEZ",
        &[(Cloth, 24), (Valuable, 24), (Life, 24), (Knowledge, 24)],
        7,
        20,
        Item("thaumrust_3:golem_fez"),
    )
    .hidden()
    .lost(),
    Entry::new(
        "TINYGLASSES",
        &[(Crystal, 24), (Valuable, 24), (Vision, 24), (Knowledge, 24)],
        7,
        19,
        Item("thaumrust_3:golem_spectacles"),
    )
    .hidden()
    .lost(),
    Entry::new(
        "TINYBOWTIE",
        &[(Cloth, 24), (Valuable, 24), (Motion, 24), (Knowledge, 24)],
        6,
        20,
        Item("thaumrust_3:golem_bowtie"),
    )
    .hidden()
    .lost(),
    Entry::new(
        "TINYDART",
        &[(Weapon, 24), (Wind, 24), (Mechanism, 24), (Knowledge, 24)],
        6,
        22,
        Item("thaumrust_3:golem_dart_launcher"),
    )
    .hidden()
    .lost(),
    Entry::new(
        "TINYVISOR",
        &[(Armor, 24), (Death, 24), (Vision, 24), (Knowledge, 24)],
        7,
        22,
        Item("thaumrust_3:golem_visor"),
    )
    .hidden()
    .lost(),
    Entry::new(
        "TINYARMOR",
        &[(Armor, 36), (Metal, 36), (Knowledge, 24)],
        8,
        22,
        Item("thaumrust_3:golem_iron_plating"),
    )
    .hidden()
    .lost(),
    // The second theory and what it leads to.
    Entry::new(
        "TTOE",
        &[
            (Knowledge, 24),
            (Armor, 8),
            (Insect, 8),
            (Plant, 8),
            (Weapon, 8),
            (Beast, 8),
            (Flesh, 8),
            (Life, 8),
            (Poison, 8),
            (Wood, 8),
            (Crop, 8),
            (Flower, 8),
            (Mechanism, 8),
            (Sound, 8),
            (Crystal, 8),
            (Fungus, 8),
            (Metal, 8),
            (Tool, 8),
        ],
        0,
        22,
        Index(1),
    )
    .special()
    .parents(&["UTFT", "GOLEMANCY", "BASICFLUX"]),
    Entry::new(
        "CRYSTALCORE",
        &[
            (Magic, 32),
            (Control, 32),
            (Exchange, 24),
            (Flux, 16),
            (Motion, 32),
            (Void, 16),
        ],
        -4,
        23,
        Item("thaumrust_3:crystal_core"),
    )
    .parents(&["TTOE", "CRYSTALCLUSTER"]),
    Entry::new(
        "CRYSTALCAPACITOR",
        &[(Crystal, 24), (Magic, 32), (Exchange, 24)],
        -6,
        23,
        Item("thaumrust_3:crystal_capacitor"),
    )
    .parents(&["CRYSTALCORE"])
    .hidden(),
    Entry::new(
        "ARCANEBORE",
        &[
            (Metal, 32),
            (Earth, 32),
            (Rock, 32),
            (Mechanism, 32),
            (Motion, 24),
            (Tool, 32),
            (Power, 24),
            (Void, 24),
        ],
        -2,
        25,
        Item("thaumrust_3:arcane_bore"),
    )
    .parents(&["TTOE"])
    .hidden_parents(&["ELEMENTALPICKAXE", "WANDEXCAVATE", "PORTABLEHOLE"]),
    Entry::new(
        "GOLEMANCYADV",
        &[
            (Control, 16),
            (Motion, 16),
            (Spirit, 16),
            (Life, 16),
            (Armor, 16),
            (Weapon, 16),
        ],
        2,
        24,
        Item("thaumrust_3:iron_golem_guardian"),
    )
    .parents(&["TTOE"])
    .special(),
];

#[cfg(test)]
mod tests {
    use super::super::TABLES;
    use super::super::entry::Metal as Ore;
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
    /// The whole table has the 85 projects of `research.xml`; without the
    /// other mods' metals four are left out and no link breaks.
    #[test]
    fn keys_are_unique_and_links_exist_in_the_whole_table() {
        assert_eq!(ENTRIES.len(), 11);
        assert_eq!(ResearchList::build(&TABLES, &Ore::ALL).unwrap().len(), 85);
        assert_eq!(ResearchList::build(&TABLES, &[]).unwrap().len(), 81);
    }

    #[test]
    fn no_two_entries_share_a_place_on_the_map() {
        let mut places = HashSet::new();
        for e in TABLES.into_iter().flatten() {
            assert!(places.insert((e.column, e.row)), "{}", e.key);
        }
    }

    #[test]
    fn map_bounds_of_the_whole_table() {
        let b = ResearchList::build(&TABLES, &[]).unwrap().bounds();
        assert_eq!((b.min_column, b.max_column), (-7, 8));
        assert_eq!((b.min_row, b.max_row), (-9, 25));
    }

    #[test]
    fn flags_are_on_the_entries_the_original_marks() {
        let worn = [
            "TINYFEZ",
            "TINYGLASSES",
            "TINYBOWTIE",
            "TINYDART",
            "TINYVISOR",
            "TINYARMOR",
        ];
        assert_eq!(keys(|e| e.lost), worn);
        assert_eq!(keys(|e| e.parents.is_empty()), worn);
        assert_eq!(keys(|e| e.hidden && !e.lost), ["CRYSTALCAPACITOR"]);
        assert_eq!(keys(|e| e.special), ["TTOE", "GOLEMANCYADV"]);
        assert_eq!(keys(|e| !e.hidden_parents.is_empty()), ["ARCANEBORE"]);
        assert!(keys(|e| e.stub || e.auto_unlock || e.alternate).is_empty());
        assert!(keys(|e| e.needs.is_some() || !e.siblings.is_empty()).is_empty());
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
                ("TINYFEZ", Cloth),
                ("TINYGLASSES", Crystal),
                ("TINYBOWTIE", Cloth),
                ("TINYDART", Weapon),
                ("TINYVISOR", Armor),
                ("TINYARMOR", Armor),
                ("TTOE", Knowledge),
                ("CRYSTALCORE", Magic),
                ("CRYSTALCAPACITOR", Magic),
                ("ARCANEBORE", Metal),
                ("GOLEMANCYADV", Control)
            ]
        );
    }
}
