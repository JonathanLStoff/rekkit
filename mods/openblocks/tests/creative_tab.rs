//! The creative tab (OpenBlocks.java:245-266) is a file of the content folder that the engine reads;
//! here it is only checked.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;

const TAB: &str = include_str!("../content/data/openblocks/horizon/creative_tab/openblocks.json");
const WORDS: &str = include_str!("../content/assets/openblocks/lang/en_us.json");

/// ColorUtils.ColorMeta, black to white.
const COLOURS: [u32; 16] = [
    1973019, 11743532, 3887386, 5320730, 2437522, 8073150, 2651799, 11250603, 4408131, 14188952,
    4312372, 14602026, 6719955, 12801229, 15435844, 15790320,
];

/// Each entry's id and its components.
fn entries() -> Vec<(String, Value)> {
    let tab: Value = serde_json::from_str(TAB).unwrap();
    let entries = tab["items"].as_array().unwrap().iter();
    let entry = |entry: &Value| match entry.as_str() {
        Some(id) => (id.to_owned(), Value::Null),
        None => (
            entry["id"].as_str().unwrap().to_owned(),
            entry["components"].clone(),
        ),
    };
    entries.map(entry).collect()
}

/// The components of every entry of the item, in order.
fn of(id: &str) -> Vec<Value> {
    let entries = entries().into_iter();
    let same = entries.filter(|(other, _)| other == id);
    same.map(|(_, components)| components).collect()
}

/// The entries that keep the values of the original's NBT. Never as a text (`"{Scale:2b}"`): the
/// game keeps that a text, and the item finds nothing in it.
fn with_data(values: impl IntoIterator<Item = Value>) -> Vec<Value> {
    let values = values.into_iter();
    values
        .map(|value| json!({ "minecraft:custom_data": value }))
        .collect()
}

/// The plain entry and those of the kinds 1 and up.
fn kinds(count: u8) -> Vec<Value> {
    let kind = |kind| json!({ "minecraft:custom_model_data": { "floats": [f32::from(kind)] } });
    let others = (1..count).map(kind);
    std::iter::once(Value::Null).chain(others).collect()
}

#[test]
fn it_has_its_name_and_the_flag() {
    let tab: Value = serde_json::from_str(TAB).unwrap();
    let words: Value = serde_json::from_str(WORDS).unwrap();
    assert_eq!(tab["icon"], "openblocks:flag");
    assert_eq!(words[tab["title"].as_str().unwrap()], "OpenBlocks");
}

/// A tab of 1.7.10 is sorted by number: the blocks, then the items, each as their fields stand in
/// OpenBlocks.Blocks and OpenBlocks.Items (OpenBlocks.java:454-612); the books come after them.
#[test]
fn it_is_in_the_order_of_the_original() {
    let blocks = "ladder guide builder_guide elevator elevator_rotating heal target grave flag \
        tank trophy bear_trap sprinkler cannon vacuumhopper sponge bigbutton imaginary fan \
        xpbottler village_highlighter path autoanvil autoenchantmenttable xpdrain blockbreaker \
        block_placer item_dropper ropeladder donation_station paintmixer canvas paintcan projector \
        drawingtable sky xpshower goldenegg scaffolding";
    // The materials are the kinds of ItemOBGeneric (MetasGeneric), the pointer the only one of
    // ItemOBGenericUnstackable.
    let items = "hangglider \
        gliderwing beam crane_engine crane_magnet line map_controller map_memory assistant_base \
        unprepared_stencil sketching_pencil \
        luggage sonicglasses pencil_glasses crayon_glasses technicolor_glasses serious_glasses \
        crane_control crane_backpack slimalyzer filledbucket sleeping_bag paint_brush stencil \
        squeegee empty_map cartographer tasty_clay golden_eye pointer cursor info_book devnull \
        spongeonastick pedometer epic_eraser wrench";
    let names = blocks.split_whitespace().chain(items.split_whitespace());
    let mut wanted: Vec<String> = names.map(|name| format!("openblocks:{name}")).collect();
    wanted.push("minecraft:enchanted_book".to_owned());

    let mut order: Vec<String> = entries().into_iter().map(|(id, _)| id).collect();
    order.dedup();
    assert_eq!(order, wanted);
}

/// Every block and item file of the mod is in the tab, but for the two the original lists nowhere:
/// BlockCanvasGlass.java:31 and ItemHeightMap.java:33 have empty lists.
#[test]
fn it_leaves_out_only_the_glass_canvas_and_the_height_map() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("content/data/openblocks/horizon");
    let mut missing = Vec::new();
    for folder in ["block", "item"] {
        for file in std::fs::read_dir(content.join(folder)).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            if of(&format!("openblocks:{name}")).is_empty() {
                missing.push(name);
            }
        }
    }
    missing.sort();
    assert_eq!(missing, ["canvasglass", "height_map"]);
}

#[test]
fn it_lists_every_kind_once() {
    let mut seen = HashSet::new();
    for (id, components) in entries() {
        assert!(seen.insert(format!("{id} {components}")), "{id} twice");
    }

    let colours = |key: &'static str| COLOURS.map(|colour| json!({ key: colour }));
    let plain = || std::iter::once(Value::Null);
    let crayons = COLOURS.map(|colour| json!({ "Uses": 10.0, "Color": colour }));
    let trophies = "Wolf Chicken Cow Creeper Skeleton PigZombie Bat Zombie Witch Villager Ozelot \
        Sheep Blaze Silverfish Spider CaveSpider Slime Ghast Enderman LavaSlime Squid MushroomCow \
        VillagerGolem SnowMan Pig";
    let several = HashMap::from([
        ("elevator", kinds(16)),
        ("elevator_rotating", kinds(16)),
        ("stencil", kinds(15)),
        (
            "trophy",
            with_data(
                trophies
                    .split_whitespace()
                    .map(|kind| json!({ "entity": kind })),
            ),
        ),
        (
            "imaginary",
            with_data(std::iter::once(json!({ "Uses": 10.0 })).chain(crayons)),
        ),
        (
            "paintcan",
            with_data(COLOURS.map(|colour| json!({ "color": colour, "amount": 30 }))),
        ),
        (
            "sky",
            plain()
                .chain(with_data([json!({ "inverted": 1 })]))
                .collect(),
        ),
        ("crayon_glasses", with_data(colours("Color"))),
        (
            "paint_brush",
            plain().chain(with_data(colours("color"))).collect(),
        ),
        (
            "empty_map",
            with_data((0..4).map(|scale| json!({ "Scale": scale }))),
        ),
        // A full one and a used up one.
        (
            "golden_eye",
            plain()
                .chain([json!({ "minecraft:damage": 100 })])
                .collect(),
        ),
    ]);
    for (id, _) in entries() {
        let Some(name) = id.strip_prefix("openblocks:") else {
            continue;
        };
        // The flag too: neither BlockFlag nor ItemFlagBlock has a list, a click in the air changes
        // its colour.
        let wanted = several.get(name).cloned();
        assert_eq!(of(&id), wanted.unwrap_or_else(|| vec![Value::Null]), "{id}");
    }
}

#[test]
fn the_books_have_every_level() {
    let mut wanted = Vec::new();
    for (name, levels) in [("explosive", 3), ("last_stand", 2), ("flim_flam", 4)] {
        for level in 1..=levels {
            let enchantment = format!("openblocks:{name}");
            wanted.push(json!({ "minecraft:stored_enchantments": { enchantment: level } }));
        }
    }
    assert_eq!(of("minecraft:enchanted_book"), wanted);
}

/// The texts of en_US.lang in the original's jar.
#[test]
fn names_are_those_of_the_original() {
    let words: Value = serde_json::from_str(WORDS).unwrap();
    for (key, text) in [
        ("entity.openblocks.mounted_block", "Floating Block"),
        ("entity.openblocks.luggage_mob", "Luggage"),
        ("entity.openblocks.cartographer", "Cartographer"),
        ("entity.openblocks.mini_me", "Mini Me"),
        ("item.openblocks.pencil", "Magic Pencil"),
        ("item.openblocks.crayon", "Magic Crayon"),
        ("item.openblocks.wrench", "Big Metal Bar"),
        ("item.openblocks.serious_glasses", "Badass Glasses"),
        ("block.openblocks.tank", "Tank"),
        ("block.openblocks.tank.filled", "%s Tank"),
        ("block.openblocks.trophy.entity", "%s Trophy"),
    ] {
        assert_eq!(words[key], text, "{key}");
    }
    // The engine asks for `item.` before `block.`, so a made-up one would hide the block's name.
    for key in ["item.openblocks.imaginary", "item.openblocks.tank_item"] {
        assert!(words.get(key).is_none(), "{key}");
    }
}
