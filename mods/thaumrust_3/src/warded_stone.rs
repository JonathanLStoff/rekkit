//! The 16 warded stones (`BlockWarded`, `BlockWardedItem`): their colours' names and the creative tab. Owner,
//! breaking, coming back and the wand are the rules of all warded blocks, in [`crate::warding`].

/// The stones without the namespace, each with its tooltip line, in the original's order (black is 0).
pub const STONES: [(&str, &str); 16] = [
    ("black_warded_stone", "Black"),
    ("red_warded_stone", "Red"),
    ("green_warded_stone", "Green"),
    ("brown_warded_stone", "Brown"),
    ("blue_warded_stone", "Blue"),
    ("purple_warded_stone", "Purple"),
    ("cyan_warded_stone", "Cyan"),
    ("light_gray_warded_stone", "Light Gray"),
    ("gray_warded_stone", "Gray"),
    ("pink_warded_stone", "Pink"),
    ("lime_warded_stone", "Lime"),
    ("yellow_warded_stone", "Yellow"),
    ("light_blue_warded_stone", "Light Blue"),
    ("magenta_warded_stone", "Magenta"),
    ("orange_warded_stone", "Orange"),
    ("white_warded_stone", "White"),
];

/// Whether the stones are taken out of that creative tab: they are only in it while wards are enforced.
pub fn hidden_in(tab: &str, enforced: bool) -> bool {
    !enforced && ["thaumrust_3:thaumrust_3", "minecraft:search"].contains(&tab)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_tints::FIXED;
    use crate::warding::{Access, BLOCKS, Guest, Kind, Person, Ward, comes_back, dig};
    use serde_json::Value;

    fn json(path: &str) -> Value {
        let path = format!("{}/content/{path}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_slice(&std::fs::read(&path).expect(&path)).expect(&path)
    }

    #[test]
    fn every_warded_stone_is_here_once() {
        let mut ours = STONES.map(|(name, _)| name);
        let mut warded: Vec<_> = BLOCKS
            .into_iter()
            .filter(|name| Kind::of(&format!("thaumrust_3:{name}")) == Some(Kind::Stone))
            .collect();
        ours.sort_unstable();
        warded.sort_unstable();
        assert_eq!(ours[..], warded);
    }

    /// `BlockWardedItem.colors`, in the order of the stones.
    #[test]
    fn stones_have_the_originals_colours() {
        let colours = [
            1973019, 11743532, 3887386, 5320730, 2437522, 8073150, 2651799, 10526880, 4408131,
            14188952, 4312372, 14602026, 6719955, 12801229, 15435844, 15790320,
        ];
        for ((name, _), colour) in STONES.into_iter().zip(colours) {
            let id = format!("thaumrust_3:{name}");
            let tint = FIXED.iter().find(|(block, _)| *block == id);
            assert_eq!(tint.expect(&id).1, [0xFF00_0000 | colour], "{name}");
        }
    }

    /// `setResistance(999)`, times 3 when set and through 5 when asked for in 1.4.7.
    #[test]
    fn stones_resist_explosions_like_the_original() {
        let resistance = 999.0 * 3.0 / 5.0;
        for (name, _) in STONES {
            let block = json(&format!("data/thaumrust_3/horizon/block/{name}.json"));
            let properties = &block["properties"];
            assert_eq!(properties["hardness"], -1, "{name}");
            let ours = properties["explosion_resistance"].as_f64().unwrap();
            assert!((ours - resistance).abs() < 0.01, "{name}: {ours}");
        }
    }

    #[test]
    fn a_stone_drops_itself_in_its_colour() {
        for (name, _) in STONES {
            let loot = json(&format!("data/thaumrust_3/loot_table/blocks/{name}.json"));
            let entries = &loot["pools"][0]["entries"];
            assert_eq!(entries[0]["name"], format!("thaumrust_3:{name}"));
        }
    }

    fn person(name: &str, id: u128) -> Person {
        let name = name.to_string();
        Person { name, id: Some(id) }
    }

    #[test]
    fn only_the_owners_wand_takes_a_stone() {
        let (ann, bob, cid) = (person("Ann", 1), person("Bob", 2), person("Cid", 3));
        let ward = Ward {
            owner: Some(ann.clone()),
            guests: vec![Guest {
                person: cid.clone(),
                access: Access::Share,
            }],
        };
        assert!(ward.wand_takes(&ann, true));
        assert!(!ward.wand_takes(&bob, true));
        assert!(!ward.wand_takes(&cid, true), "access is not ownership");
        assert!(!Ward::default().wand_takes(&ann, true));
    }

    #[test]
    fn without_wards_a_stone_is_an_ordinary_block() {
        let bob = person("Bob", 2);
        let ward = Ward {
            owner: Some(person("Ann", 1)),
            guests: Vec::new(),
        };
        assert!(ward.wand_takes(&bob, false) && Ward::default().wand_takes(&bob, false));
        assert!(!comes_back(false, false));
        assert_eq!(Kind::Stone.hardness(), 10.0);
        assert_eq!(dig(Kind::Stone, true, 0.5, 1.0), 0.0);
        assert_eq!(dig(Kind::Stone, false, 0.5, 1.0), 0.05);
    }

    #[test]
    fn stones_leave_our_tab_and_the_search_without_wards() {
        for tab in ["thaumrust_3:thaumrust_3", "minecraft:search"] {
            assert!(hidden_in(tab, false) && !hidden_in(tab, true), "{tab}");
        }
        assert!(!hidden_in("minecraft:building_blocks", false));
    }
}
