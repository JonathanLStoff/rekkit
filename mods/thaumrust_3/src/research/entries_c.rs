//! Research entries, part c: `Config#initResearch` from the Arcane Bellows to
//! the tiny Top Hat, in the order the original registers them.

use super::entry::{Entry, Icon};
use crate::aspects::aspect::Aspect::{
    Armor, Cloth, Control, Crystal, Earth, Eldritch, Evil, Exchange, Flight, Flux, Knowledge,
    Magic, Mechanism, Motion, Power, Pure, Sound, Spirit, Tool, Trap, Valuable, Vision, Void, Wind,
};
use Icon::{Index, Item};

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        "ARCANEBELLOWS",
        &[(Wind, 16), (Control, 4), (Motion, 16), (Tool, 8)],
        -4,
        8,
        Item("thaumrust_3:arcane_bellows"),
    )
    .parents(&["INFERNALFURNACE"])
    .hidden(),
    Entry::new(
        "HUNGRYCHEST",
        &[(Void, 12), (Motion, 8), (Spirit, 8), (Exchange, 4)],
        1,
        8,
        Item("thaumrust_3:hungry_chest"),
    )
    .parents(&["UTFT"])
    .hidden(),
    Entry::new(
        "PORTABLEHOLE",
        &[(Void, 20), (Motion, 8), (Eldritch, 8), (Exchange, 8)],
        3,
        8,
        Item("thaumrust_3:portable_hole"),
    )
    .parents(&["HUNGRYCHEST"])
    .hidden(),
    Entry::new(
        "MIRROR",
        &[
            (Void, 24),
            (Motion, 24),
            (Eldritch, 24),
            (Exchange, 24),
            (Crystal, 16),
            (Vision, 16),
        ],
        5,
        8,
        Item("thaumrust_3:magic_mirror"),
    )
    .parents(&["PORTABLEHOLE"])
    .hidden(),
    Entry::new(
        "HANDMIRROR",
        &[
            (Void, 12),
            (Motion, 12),
            (Eldritch, 12),
            (Exchange, 12),
            (Tool, 12),
            (Vision, 12),
        ],
        5,
        7,
        Item("thaumrust_3:magic_hand_mirror"),
    )
    .parents(&["MIRROR"])
    .hidden(),
    // Jars and flux.
    Entry::new(
        "JAR",
        &[(Crystal, 16), (Trap, 16), (Void, 16), (Armor, 8)],
        -2,
        16,
        Item("thaumrust_3:warded_jar"),
    )
    .parents(&["UTFT"]),
    Entry::new(
        "JARBRAIN",
        &[(Evil, 16), (Spirit, 16), (Knowledge, 16), (Exchange, 16)],
        -2,
        14,
        Item("thaumrust_3:brain_in_a_jar"),
    )
    .parents(&["JAR"])
    .hidden(),
    Entry::new(
        "BASICFLUX",
        &[
            (Flux, 20),
            (Control, 8),
            (Exchange, 8),
            (Pure, 8),
            (Mechanism, 4),
        ],
        -2,
        18,
        Index(3),
    )
    .parents(&["JAR"]),
    // Arcane devices.
    Entry::new(
        "ARCANEDOOR",
        &[
            (Motion, 8),
            (Control, 8),
            (Mechanism, 8),
            (Knowledge, 8),
            (Armor, 8),
        ],
        2,
        12,
        Item("thaumrust_3:arcane_door"),
    )
    .parents(&["UTFT"])
    .hidden(),
    Entry::new(
        "ARCANEPLATE",
        &[
            (Power, 8),
            (Control, 8),
            (Mechanism, 16),
            (Knowledge, 8),
            (Armor, 8),
        ],
        4,
        12,
        Item("thaumrust_3:arcane_pressure_plate"),
    )
    .parents(&["ARCANEDOOR"])
    .hidden(),
    Entry::new(
        "LEVITATOR",
        &[
            (Motion, 12),
            (Flight, 16),
            (Mechanism, 16),
            (Earth, 12),
            (Wind, 12),
        ],
        -2,
        10,
        Item("thaumrust_3:arcane_levitator"),
    )
    .parents(&["UTFT"])
    .hidden(),
    Entry::new(
        "ARCANEEAR",
        &[
            (Sound, 24),
            (Wind, 12),
            (Mechanism, 12),
            (Vision, 8),
            (Control, 12),
        ],
        -2,
        12,
        Item("thaumrust_3:arcane_ear"),
    )
    .parents(&["UTFT"])
    .hidden(),
    Entry::new(
        "CRYSTALCLUSTER",
        &[(Crystal, 24), (Magic, 32), (Exchange, 24)],
        -4,
        18,
        Item("thaumrust_3:mixed_crystal_cluster"),
    )
    .parents(&["BASICFLUX"]),
    // Golems again: the advanced ones and the first thing they wear.
    Entry::new(
        "GOLEMSTONEADV",
        &[
            (Knowledge, 24),
            (Control, 16),
            (Exchange, 16),
            (Pure, 8),
            (Spirit, 8),
        ],
        3,
        14,
        Item("thaumrust_3:advanced_stone_golem_worker"),
    )
    .parents(&["GOLEMSTONE", "JARBRAIN"])
    .hidden(),
    Entry::new(
        "GOLEMCLAYADV",
        &[
            (Knowledge, 24),
            (Control, 16),
            (Exchange, 16),
            (Pure, 8),
            (Spirit, 8),
        ],
        5,
        14,
        Item("thaumrust_3:advanced_clay_golem_worker"),
    )
    .parents(&["GOLEMCLAY", "JARBRAIN"])
    .hidden(),
    Entry::new(
        "TINYHAT",
        &[(Cloth, 24), (Valuable, 24), (Power, 24), (Knowledge, 24)],
        6,
        19,
        Item("thaumrust_3:golem_top_hat"),
    )
    .hidden()
    .lost(),
];

#[cfg(test)]
mod tests {
    use super::super::list::ResearchList;
    use super::super::{entries_a, entries_b};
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
    fn keys_are_unique_and_links_exist_together_with_parts_a_and_b() {
        let before = ResearchList::build(&[entries_a::ENTRIES, entries_b::ENTRIES], &[]).unwrap();
        let all = ResearchList::build(&[entries_a::ENTRIES, entries_b::ENTRIES, ENTRIES], &[]);
        assert_eq!(ENTRIES.len(), 16);
        assert_eq!(all.unwrap().len(), before.len() + 16);
    }

    #[test]
    fn no_two_entries_share_a_place_on_the_map() {
        let mut places = HashSet::new();
        for e in entries_a::ENTRIES
            .iter()
            .chain(entries_b::ENTRIES)
            .chain(ENTRIES)
        {
            assert!(places.insert((e.column, e.row)), "{}", e.key);
        }
    }

    #[test]
    fn flags_are_on_the_entries_the_original_marks() {
        assert_eq!(keys(|e| !e.hidden), ["JAR", "BASICFLUX", "CRYSTALCLUSTER"]);
        assert_eq!(keys(|e| e.lost), ["TINYHAT"]);
        assert_eq!(keys(|e| e.parents.is_empty()), ["TINYHAT"]);
        assert!(keys(|e| e.stub || e.auto_unlock || e.special || e.alternate).is_empty());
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
                ("ARCANEBELLOWS", Wind),
                ("HUNGRYCHEST", Void),
                ("PORTABLEHOLE", Void),
                ("MIRROR", Void),
                ("HANDMIRROR", Void),
                ("JAR", Crystal),
                ("JARBRAIN", Evil),
                ("BASICFLUX", Flux),
                ("ARCANEDOOR", Motion),
                ("ARCANEPLATE", Mechanism),
                ("LEVITATOR", Flight),
                ("ARCANEEAR", Sound),
                ("CRYSTALCLUSTER", Magic),
                ("GOLEMSTONEADV", Knowledge),
                ("GOLEMCLAYADV", Knowledge),
                ("TINYHAT", Cloth)
            ]
        );
    }
}
