//! Research entries, part a: `Config#initResearch` from the start to the Wand
//! of Lightning, in the order the original registers them.

use super::entry::{Entry, Icon, Metal};
use crate::aspects::aspect::Aspect::{
    Armor, Cloth, Cold, Craft, Crystal, Destruction, Earth, Exchange, Fire, Flesh, Flux, Knowledge,
    Life, Light, Magic, Mechanism, Metal as Metallum, Power, Rock, Time, Valuable, Vision, Void,
    Water, Weapon, Wind, Wood,
};
use Icon::{Index, Item};

pub const ENTRIES: &[Entry] = &[
    // Known from the start.
    Entry::new("ASPECT", &[], -6, -8, Index(9)).auto_unlock(),
    Entry::new("AURA", &[], -6, -7, Index(7)).auto_unlock(),
    Entry::new(
        "INFUSEDORE",
        &[],
        -6,
        -5,
        Item("thaumrust_3:vis_infused_stone"),
    )
    .auto_unlock(),
    Entry::new("FLUX", &[], -6, -6, Index(8)).auto_unlock(),
    Entry::new(
        "GREATWOOD",
        &[],
        -7,
        -8,
        Item("thaumrust_3:greatwood_sapling"),
    )
    .auto_unlock(),
    Entry::new(
        "SILVERWOOD",
        &[],
        -7,
        -7,
        Item("thaumrust_3:silverwood_sapling"),
    )
    .auto_unlock(),
    Entry::new("SHIMMERLEAF", &[], -7, -6, Item("thaumrust_3:shimmerleaf")).auto_unlock(),
    Entry::new("CINDERPEARL", &[], -7, -5, Item("thaumrust_3:cinderpearl")).auto_unlock(),
    Entry::new(
        "WAND",
        &[],
        -3,
        -5,
        Item("thaumrust_3:wand_of_the_apprentice"),
    )
    .auto_unlock(),
    Entry::new("ACTABLE", &[], -3, -7, Item("thaumrust_3:arcane_worktable")).auto_unlock(),
    Entry::new("TABLE", &[], -3, -6, Item("thaumrust_3:table")).auto_unlock(),
    Entry::new("RESTABLE", &[], -3, -8, Index(6)).auto_unlock(),
    Entry::new(
        "KNOWLEDGE",
        &[],
        -3,
        -9,
        Item("thaumrust_3:knowledge_fragment"),
    )
    .auto_unlock(),
    Entry::new("CRUCIBLE", &[], -2, -6, Item("thaumrust_3:crucible")).auto_unlock(),
    Entry::new("PHIAL", &[], -2, -7, Item("thaumrust_3:glass_phial")).auto_unlock(),
    Entry::new(
        "THAUMONOMICON",
        &[],
        -4,
        -6,
        Item("thaumrust_3:thaumonomicon"),
    )
    .auto_unlock(),
    Entry::new("SCRIBE", &[], -4, -7, Item("thaumrust_3:scribing_tools")).auto_unlock(),
    Entry::new("ENCHANTS", &[], -4, -8, Item("minecraft:enchanted_book")).auto_unlock(),
    // Alchemy.
    Entry::new(
        "BASTRANS",
        &[(Metallum, 16), (Valuable, 8), (Exchange, 5)],
        3,
        -2,
        Item("minecraft:gold_nugget"),
    )
    .siblings(&["BALC"]),
    Entry::new(
        "TRANSIRON",
        &[(Metallum, 20), (Exchange, 9)],
        3,
        -6,
        Item("minecraft:iron_nugget"),
    )
    .parents(&["BASTRANS"])
    .hidden(),
    Entry::new(
        "TRANSCOPPER",
        &[(Metallum, 16), (Life, 8), (Exchange, 5)],
        2,
        -5,
        Item("minecraft:copper_nugget"),
    )
    .parents(&["BASTRANS"])
    .hidden()
    .needs(Metal::Copper),
    Entry::new(
        "TRANSTIN",
        &[(Metallum, 16), (Crystal, 8), (Exchange, 5)],
        4,
        -5,
        Item("rustpower_2:tin_nugget"),
    )
    .parents(&["BASTRANS"])
    .hidden()
    .needs(Metal::Tin),
    Entry::new(
        "TRANSSILVER",
        &[(Metallum, 16), (Exchange, 13)],
        1,
        -4,
        Item("rustpower_2:silver_nugget"),
    )
    .parents(&["BASTRANS"])
    .hidden()
    .needs(Metal::Silver),
    Entry::new(
        "TRANSLEAD",
        &[(Metallum, 16), (Void, 5), (Exchange, 5)],
        5,
        -4,
        Item("thermal_expansion:lead_nugget"),
    )
    .parents(&["BASTRANS"])
    .hidden()
    .needs(Metal::Lead),
    Entry::new(
        "ALUMENTUM",
        &[(Power, 8), (Fire, 8), (Destruction, 4)],
        4,
        0,
        Item("thaumrust_3:alumentum"),
    )
    .siblings(&["BALC"]),
    Entry::new(
        "GUNPOWDER",
        &[(Exchange, 8), (Fire, 16), (Destruction, 16)],
        6,
        0,
        Item("minecraft:gunpowder"),
    )
    .parents(&["ALUMENTUM"])
    .hidden(),
    Entry::new(
        "NITOR",
        &[(Power, 8), (Light, 8), (Fire, 4)],
        3,
        2,
        Item("thaumrust_3:nitor"),
    )
    .siblings(&["BALC"]),
    Entry::new("BALC", &[], 1, 0, Index(5))
        .parents(&["NITOR", "ALUMENTUM", "BASTRANS"])
        .stub(),
    Entry::new(
        "TALLOW",
        &[(Flesh, 5), (Fire, 2)],
        7,
        3,
        Item("thaumrust_3:magic_tallow"),
    )
    .hidden(),
    Entry::new(
        "THAUMIUM",
        &[(Metallum, 16), (Magic, 8), (Exchange, 4)],
        0,
        -2,
        Item("thaumrust_3:thaumium_ingot"),
    )
    .parents(&["BASTRANS"]),
    // Artifice.
    Entry::new(
        "MAGBLOCK",
        &[(Metallum, 4), (Magic, 4), (Craft, 4), (Rock, 8), (Wood, 8)],
        -3,
        -2,
        Item("thaumrust_3:arcane_stone_block"),
    )
    .parents(&["THAUMIUM"])
    .siblings(&["BART"]),
    Entry::new(
        "THAUMOMETER",
        &[(Magic, 8), (Knowledge, 8), (Mechanism, 4)],
        -3,
        2,
        Item("thaumrust_3:thaumometer"),
    )
    .siblings(&["BART"]),
    Entry::new(
        "ENCHFABRIC",
        &[(Cloth, 8), (Craft, 4), (Magic, 4)],
        -4,
        0,
        Item("thaumrust_3:enchanted_fabric"),
    )
    .siblings(&["BART"]),
    Entry::new(
        "ROBES",
        &[(Cloth, 16), (Armor, 8), (Magic, 8)],
        -6,
        0,
        Item("thaumrust_3:thaumaturges_robe"),
    )
    .parents(&["ENCHFABRIC"])
    .hidden(),
    Entry::new("BART", &[], -1, 0, Index(4))
        .parents(&["MAGBLOCK", "THAUMOMETER", "ENCHFABRIC"])
        .stub(),
    // UTFT needs both branches; the goggles and wands follow from it.
    Entry::new(
        "UTFT",
        &[
            (Knowledge, 8),
            (Flux, 8),
            (Magic, 8),
            (Fire, 8),
            (Wind, 8),
            (Earth, 8),
            (Water, 8),
            (Time, 4),
        ],
        0,
        2,
        Index(0),
    )
    .parents(&["BART", "BALC"])
    .special(),
    Entry::new(
        "GOGGLES",
        &[
            (Vision, 16),
            (Magic, 16),
            (Flux, 8),
            (Knowledge, 12),
            (Armor, 4),
        ],
        -3,
        3,
        Item("thaumrust_3:goggles_of_revealing"),
    )
    .parents(&["UTFT"])
    .hidden(),
    Entry::new(
        "WANDFIRE",
        &[(Destruction, 8), (Magic, 8), (Weapon, 8), (Fire, 8)],
        1,
        4,
        Item("thaumrust_3:wand_of_fire"),
    )
    .parents(&["UTFT"]),
    Entry::new(
        "WANDFROST",
        &[(Destruction, 8), (Magic, 8), (Weapon, 8), (Cold, 8)],
        1,
        5,
        Item("thaumrust_3:wand_of_frost"),
    )
    .parents(&["UTFT"]),
    Entry::new(
        "WANDLIGHTNING",
        &[(Destruction, 8), (Magic, 8), (Weapon, 8), (Power, 8)],
        1,
        6,
        Item("thaumrust_3:wand_of_lightning"),
    )
    .parents(&["UTFT"]),
];

#[cfg(test)]
mod tests {
    use super::super::list::ResearchList;
    use super::*;
    use std::collections::HashSet;

    const METALS: &[Metal] = &[Metal::Copper, Metal::Tin, Metal::Silver, Metal::Lead];

    fn keys(wanted: impl Fn(&Entry) -> bool) -> Vec<&'static str> {
        ENTRIES
            .iter()
            .filter(|e| wanted(e))
            .map(|e| e.key)
            .collect()
    }

    /// `build` rejects a repeated key or aspect and a link to a missing entry.
    #[test]
    fn keys_are_unique_and_links_exist_with_and_without_the_metals() {
        assert_eq!(ResearchList::build(&[ENTRIES], METALS).unwrap().len(), 40);
        assert_eq!(ResearchList::build(&[ENTRIES], &[]).unwrap().len(), 36);
    }

    #[test]
    fn no_two_entries_share_a_place_on_the_map() {
        let mut places = HashSet::new();
        for e in ENTRIES {
            assert!(places.insert((e.column, e.row)), "{}", e.key);
        }
    }

    #[test]
    fn the_first_eighteen_are_known_from_the_start_and_have_no_aspects() {
        for (i, e) in ENTRIES.iter().enumerate() {
            assert_eq!(e.auto_unlock, i < 18, "{}", e.key);
            assert_eq!(e.aspects.is_empty(), e.auto_unlock || e.stub, "{}", e.key);
        }
    }

    #[test]
    fn flags_are_on_the_entries_the_original_marks() {
        assert_eq!(keys(|e| e.stub), ["BALC", "BART"]);
        assert_eq!(keys(|e| e.special), ["UTFT"]);
        assert_eq!(
            keys(|e| e.hidden),
            [
                "TRANSIRON",
                "TRANSCOPPER",
                "TRANSTIN",
                "TRANSSILVER",
                "TRANSLEAD",
                "GUNPOWDER",
                "TALLOW",
                "ROBES",
                "GOGGLES"
            ]
        );
        assert!(keys(|e| e.lost || e.alternate || !e.hidden_parents.is_empty()).is_empty());
    }

    #[test]
    fn only_the_four_metals_of_other_mods_are_needed() {
        let needs: Vec<_> = ENTRIES
            .iter()
            .filter_map(|e| Some((e.key, e.needs?)))
            .collect();
        assert_eq!(
            needs,
            [
                ("TRANSCOPPER", Metal::Copper),
                ("TRANSTIN", Metal::Tin),
                ("TRANSSILVER", Metal::Silver),
                ("TRANSLEAD", Metal::Lead)
            ]
        );
    }

    #[test]
    fn main_aspect_of_every_entry_with_aspects() {
        let main: Vec<_> = ENTRIES
            .iter()
            .filter_map(|e| Some((e.key, e.main_aspect()?)))
            .collect();
        assert_eq!(
            main,
            [
                ("BASTRANS", Metallum),
                ("TRANSIRON", Metallum),
                ("TRANSCOPPER", Metallum),
                ("TRANSTIN", Metallum),
                ("TRANSSILVER", Metallum),
                ("TRANSLEAD", Metallum),
                ("ALUMENTUM", Power),
                ("GUNPOWDER", Fire),
                ("NITOR", Power),
                ("TALLOW", Flesh),
                ("THAUMIUM", Metallum),
                ("MAGBLOCK", Rock),
                ("THAUMOMETER", Magic),
                ("ENCHFABRIC", Cloth),
                ("ROBES", Cloth),
                ("UTFT", Knowledge),
                ("GOGGLES", Vision),
                ("WANDFIRE", Destruction),
                ("WANDFROST", Destruction),
                ("WANDLIGHTNING", Destruction)
            ]
        );
    }
}
