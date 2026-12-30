//! Warded glass (`BlockCosmeticOpaque` meta 2, `BlockCosmeticOpaqueRenderer`): which edges have a frame. Owner,
//! breaking, coming back and the wand are the rules of all warded blocks, in [`crate::warding`].

pub use crate::warding::GLASS as BLOCK;

/// The block's six properties with the way to the block they speak of; each side's opposite is beside it. True:
/// that block is warded glass too, and the edges towards it have no strip.
pub const SIDES: [(&str, [i32; 3]); 6] = [
    ("down", [0, -1, 0]),
    ("up", [0, 1, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("west", [-1, 0, 0]),
    ("east", [1, 0, 0]),
];

/// The index of the side that looks back.
pub fn opposite(side: usize) -> usize {
    side ^ 1
}

/// The place beside `pos` on that side.
pub fn beside([x, y, z]: [i32; 3], side: usize) -> [i32; 3] {
    let [dx, dy, dz] = SIDES[side].1;
    [x + dx, y + dy, z + dz]
}

/// The block state of a glass that has warded glass on the sides that are true.
pub fn state(joined: [bool; 6]) -> String {
    let properties: Vec<_> = SIDES
        .iter()
        .zip(joined)
        .map(|((name, _), joined)| format!("{name}={joined}"))
        .collect();
    format!("{BLOCK}[{}]", properties.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warding::{Access, Guest, Kind, Person, Ward, comes_back, dig};
    use serde_json::{Value, json};

    fn content(path: &str) -> Value {
        let path = format!("{}/content/{path}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_slice(&std::fs::read(&path).expect(&path)).expect(&path)
    }

    #[test]
    fn a_side_and_its_opposite_look_at_each_other() {
        for side in 0..SIDES.len() {
            let there = beside([4, -5, 6], side);
            assert_ne!(there, [4, -5, 6]);
            assert_eq!(beside(there, opposite(side)), [4, -5, 6]);
        }
    }

    #[test]
    fn the_state_names_every_property_of_the_block() {
        assert_eq!(
            state([false, true, false, false, false, true]),
            "thaumrust_3:warded_glass[down=false,up=true,north=false,south=false,west=false,east=true]"
        );
        let block = content("data/thaumrust_3/horizon/block/warded_glass.json");
        let properties = block["state_properties"].as_object().unwrap();
        assert_eq!(properties.len(), SIDES.len());
        for (name, _) in SIDES {
            assert_eq!(properties[name]["type"], "boolean", "{name}");
            assert_eq!(block["default_state"][name], "false", "{name}");
        }
    }

    /// The strip towards a side is there while that side is not joined: 3 pixels wide, on the four faces around.
    #[test]
    fn each_unjoined_side_has_its_strip_on_four_faces() {
        let parts = content("assets/thaumrust_3/blockstates/warded_glass.json");
        for (name, way) in SIDES {
            let model = format!("thaumrust_3:block/warded_glass_frame_{name}");
            let part = json!({"when": {name: "false"}, "apply": {"model": model}});
            assert!(parts["multipart"].as_array().unwrap().contains(&part));

            let path = format!("assets/thaumrust_3/models/block/warded_glass_frame_{name}.json");
            let model = content(&path);
            let strips = model["elements"].as_array().unwrap();
            assert_eq!(strips.len(), 4, "{name}");
            let axis = way.iter().position(|step| *step != 0).unwrap();
            let edge = if way[axis] > 0 { [13, 16] } else { [0, 3] };
            for strip in strips {
                assert_eq!(strip["from"][axis], edge[0], "{name}");
                assert_eq!(strip["to"][axis], edge[1], "{name}");
            }
        }
    }

    /// Unlike the stones: `getExplosionResistance` answers 999 itself, and the drop is 0 whatever the option says.
    #[test]
    fn glass_resists_explosions_and_never_drops() {
        let block = content("data/thaumrust_3/horizon/block/warded_glass.json");
        assert_eq!(block["properties"]["hardness"], -1);
        assert_eq!(block["properties"]["explosion_resistance"], 999.0);
        let loot = content("data/thaumrust_3/loot_table/blocks/warded_glass.json");
        assert_eq!(loot["pools"], json!([]));
    }

    #[test]
    fn only_the_owners_wand_takes_it_and_any_without_wards() {
        let person = |name: &str, id| Person {
            name: name.into(),
            id: Some(id),
        };
        let (ann, bob, cid) = (person("Ann", 1), person("Bob", 2), person("Cid", 3));
        let ward = Ward {
            owner: Some(ann.clone()),
            guests: vec![Guest {
                person: cid.clone(),
                access: Access::Share,
            }],
        };
        assert!(ward.wand_takes(&ann, true));
        assert!(!ward.wand_takes(&bob, true) && !ward.wand_takes(&cid, true));
        assert!(!Ward::default().wand_takes(&ann, true));
        assert!(ward.wand_takes(&bob, false));
    }

    #[test]
    fn the_option_decides_about_digging_and_coming_back() {
        let glass = Kind::of(BLOCK).unwrap();
        assert_eq!(glass.hardness(), 5.0);
        assert_eq!(dig(glass, true, 0.5, 1.0), 0.0);
        assert_eq!(dig(glass, false, 0.5, 1.0), 0.1);
        assert!(comes_back(true, false) && !comes_back(true, true));
        assert!(!comes_back(false, false));
    }
}
