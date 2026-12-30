//! The Thaumonomicon's data: the pages of each entry, the recipes they show and
//! the structures.
//!
//! # `assets/thaumrust_3/research_book/pages.json`
//!
//! Every entry by its research key, with its pages in the book's order. A page
//! has one member, named as the page's type in the original's `research.xml`:
//! `text` holds a lang key, any other kind a recipe key.
//!
//! ```json
//! {
//!   "SCRIBE": [
//!     { "text": "research.thaumrust_3.scribe.page.0" },
//!     { "crafting": "SCRIBE1" },
//!     { "crafting": "SCRIBE2" }
//!   ]
//! }
//! ```
//!
//! The kinds are `text`, `crucible`, `crafting`, `arcanecrafting`,
//! `infusioncrafting` and `compoundcrafting`. The number in a text's lang key is
//! the page's place in the entry, from 0 ([`page_lang_key`]). Recipe keys are
//! the original's, with `C_` where it has that. `TALLOW` is a crucible recipe
//! and an arcane one, so a key means something only together with its kind.
//!
//! An entry's other texts have the lang keys `research.thaumrust_3.scribe.name`,
//! `.popup` and `.long` ([`lang_key`]); an entry without a long text has no
//! `.long`.
//!
//! # Recipe keys
//!
//! [`recipe_ids`] turns a kind and a key into recipe ids, which are the recipe's
//! file under `data/thaumrust_3/recipe/`. The file is named after the result,
//! except where two recipes have the same one. More than one id is a list of
//! alternatives: the page shows the next one each second ([`shown`]).
//!
//! # `assets/thaumrust_3/research_book/structures.json`
//!
//! What a `compoundcrafting` page draws, by recipe key:
//!
//! ```json
//! { "RESTABLE": { "size": [1, 2, 2], "vis": 0, "layers": [
//!     [[null], ["thaumrust_3:scribing_tools"]],
//!     [["thaumrust_3:table"], ["thaumrust_3:table"]]
//! ] } }
//! ```
//!
//! `size` is x, y, z. `layers` go from the top one down, the rows of a layer
//! from the last z to the first, the blocks of a row from the last x to the
//! first: the order they are drawn in. `null` is an empty place.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// What a recipe page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Crucible,
    Crafting,
    Arcane,
    Infusion,
    Compound,
}

impl Kind {
    /// The line at the top of the page.
    pub const fn title(self) -> &'static str {
        match self {
            Kind::Crucible => "Crucible",
            Kind::Crafting => "Workbench",
            Kind::Arcane => "Arcane Worktable",
            Kind::Infusion => "Infusion Altar",
            Kind::Compound => "Mystical Construct",
        }
    }
}

/// A page, as `pages.json` writes it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Text(String),
    Crucible(String),
    Crafting(String),
    ArcaneCrafting(String),
    InfusionCrafting(String),
    CompoundCrafting(String),
}

impl Page {
    /// The kind and recipe key of a page that is not text.
    pub fn recipe(&self) -> Option<(Kind, &str)> {
        match self {
            Page::Text(_) => None,
            Page::Crucible(key) => Some((Kind::Crucible, key)),
            Page::Crafting(key) => Some((Kind::Crafting, key)),
            Page::ArcaneCrafting(key) => Some((Kind::Arcane, key)),
            Page::InfusionCrafting(key) => Some((Kind::Infusion, key)),
            Page::CompoundCrafting(key) => Some((Kind::Compound, key)),
        }
    }
}

/// Every entry's pages, by research key.
pub type Pages = BTreeMap<String, Vec<Page>>;

/// Reads `pages.json`.
pub fn parse_pages(json: &str) -> Result<Pages, serde_json::Error> {
    serde_json::from_str(json)
}

/// The lang key of one of an entry's texts: `name`, `popup` or `long`.
pub fn lang_key(research: &str, text: &str) -> String {
    format!("research.thaumrust_3.{}.{text}", research.to_lowercase())
}

/// The lang key of the text on page `index` of an entry.
pub fn page_lang_key(research: &str, index: usize) -> String {
    lang_key(research, &format!("page.{index}"))
}

/// A research text in English, "" for a key that is none. `data/` has this crate's own copies of content
/// files: a build from the packed bundle has no `content/`. A test keeps them the same.
pub fn english(lang_key: &str) -> &'static str {
    static ALL: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str(include_str!("data/en_us.json"))
            .expect("en_us.json is checked by a test")
    })
    .get(lang_key)
    .map_or("", String::as_str)
}

/// A structure of a compound page. Read it with [`parse_structures`], which
/// checks that the layers have the size.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Structure {
    /// x, y, z.
    pub size: [usize; 3],
    pub vis: u32,
    pub layers: Vec<Vec<Vec<Option<String>>>>,
}

/// A block of a structure, where the page draws its 16 x 16 icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed<'a> {
    pub block: &'a str,
    /// From the page's left and top edge.
    pub x: i32,
    pub y: i32,
    /// 0 is the top layer. A higher layer covers the ones under it.
    pub layer: usize,
}

impl Structure {
    /// The line under the structure; none when it costs nothing.
    pub fn vis_line(&self) -> Option<String> {
        (self.vis > 0).then(|| format!("{} vis", self.vis))
    }

    /// The blocks in the order they are drawn.
    pub fn placed(&self) -> Vec<Placed<'_>> {
        let [dx, dy, dz] = self.size.map(|n| n as i32);
        let left = 64 - (dx * 16 + dz * 16) / 2;
        let top = 116 - dy * 25;
        let mut out = Vec::new();
        for (layer, rows) in self.layers.iter().enumerate() {
            for (row, blocks) in rows.iter().enumerate() {
                let k = dz - 1 - row as i32;
                for (column, block) in blocks.iter().enumerate() {
                    let i = dx - 1 - column as i32;
                    if let Some(block) = block {
                        out.push(Placed {
                            block,
                            x: left + (i + k) * 16,
                            y: top + (k - i) * 8 + layer as i32 * 50,
                            layer,
                        });
                    }
                }
            }
        }
        out
    }

    fn fits(&self) -> bool {
        let [dx, dy, dz] = self.size;
        self.layers.len() == dy
            && self
                .layers
                .iter()
                .all(|rows| rows.len() == dz && rows.iter().all(|row| row.len() == dx))
    }
}

pub type Structures = BTreeMap<String, Structure>;

/// Reads `structures.json`; the error says what is wrong with it.
pub fn parse_structures(json: &str) -> Result<Structures, String> {
    let all: Structures = serde_json::from_str(json).map_err(|e| e.to_string())?;
    match all.iter().find(|(_, structure)| !structure.fits()) {
        Some((key, _)) => Err(format!("{key}: the layers do not have the size")),
        None => Ok(all),
    }
}

/// The mod's own structures.
pub fn structures() -> &'static Structures {
    static ALL: OnceLock<Structures> = OnceLock::new();
    ALL.get_or_init(|| {
        parse_structures(include_str!("data/structures.json"))
            .expect("structures.json is checked by a test")
    })
}

/// One recipe id for each wool colour, in the order of wool's old metas.
macro_rules! each_colour {
    ($before:literal, $after:literal) => {
        &[
            concat!($before, "white", $after),
            concat!($before, "orange", $after),
            concat!($before, "magenta", $after),
            concat!($before, "light_blue", $after),
            concat!($before, "yellow", $after),
            concat!($before, "lime", $after),
            concat!($before, "pink", $after),
            concat!($before, "gray", $after),
            concat!($before, "light_gray", $after),
            concat!($before, "cyan", $after),
            concat!($before, "purple", $after),
            concat!($before, "blue", $after),
            concat!($before, "brown", $after),
            concat!($before, "green", $after),
            concat!($before, "red", $after),
            concat!($before, "black", $after),
        ]
    };
}

/// The same for things whose metas were a dye's: wool's order backwards.
macro_rules! each_dye {
    ($before:literal, $after:literal) => {
        &[
            concat!($before, "black", $after),
            concat!($before, "red", $after),
            concat!($before, "green", $after),
            concat!($before, "brown", $after),
            concat!($before, "blue", $after),
            concat!($before, "purple", $after),
            concat!($before, "cyan", $after),
            concat!($before, "light_gray", $after),
            concat!($before, "gray", $after),
            concat!($before, "pink", $after),
            concat!($before, "lime", $after),
            concat!($before, "yellow", $after),
            concat!($before, "light_blue", $after),
            concat!($before, "magenta", $after),
            concat!($before, "orange", $after),
            concat!($before, "white", $after),
        ]
    };
}

/// A golem's recipes, one for each core it takes.
macro_rules! golem {
    ($golem:literal: $($core:literal)+) => {
        &[$(concat!("thaumrust_3:infusion/golems/", $golem, "_", $core)),+]
    };
}

/// The recipe ids behind a page's key: one, or the alternatives in the order
/// they take turns. None for a key the book does not know, and for a compound
/// page, which has a structure instead.
pub fn recipe_ids(kind: Kind, key: &str) -> Option<&'static [&'static str]> {
    match kind {
        Kind::Crafting => crafting(key),
        Kind::Arcane => arcane(key),
        Kind::Infusion => infusion(key),
        Kind::Crucible => crucible(key),
        Kind::Compound => None,
    }
}

fn crafting(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "MARKERBLOCK" => each_colour!("thaumrust_3:crafting/blocks/", "_marker"),
        // One recipe: its planks and slabs, which are tags, take turns.
        "TABLE" => &["thaumrust_3:crafting/blocks/table"],
        "KNOWLEDGE" => &["thaumrust_3:crafting/research_notes"],
        "PHIAL" => &["thaumrust_3:crafting/glass_phial"],
        "WAND" => &["thaumrust_3:crafting/wand_of_the_apprentice"],
        "SCRIBE1" => &["thaumrust_3:crafting/scribing_tools_from_glass_bottle"],
        "SCRIBE2" => &["thaumrust_3:crafting/scribing_tools_from_glass_phial"],
        "THAUMIUM_HELM" => &["thaumrust_3:crafting/thaumium_helmet"],
        "THAUMIUM_CHEST" => &["thaumrust_3:crafting/thaumium_chestplate"],
        "THAUMIUM_LEGS" => &["thaumrust_3:crafting/thaumium_leggings"],
        "THAUMIUM_FEET" => &["thaumrust_3:crafting/thaumium_boots"],
        "THAUMIUM_SHOVEL" => &["thaumrust_3:crafting/thaumium_shovel"],
        "THAUMIUM_PICKAXE" => &["thaumrust_3:crafting/thaumium_pickaxe"],
        "THAUMIUM_AXE" => &["thaumrust_3:crafting/thaumium_axe"],
        "THAUMIUM_HOE" => &["thaumrust_3:crafting/thaumium_hoe"],
        "THAUMIUM_SWORD" => &["thaumrust_3:crafting/thaumium_sword"],
        _ => return None,
    })
}

fn arcane(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "WARDEDSTONE" => each_dye!("thaumrust_3:arcane/blocks/", "_warded_stone"),
        "WARDEDGLASS" => &["thaumrust_3:arcane/blocks/warded_glass"],
        "TALLOW" => &["thaumrust_3:arcane/blocks/tallow_candle"],
        "MAGBLOCK" => &["thaumrust_3:arcane/blocks/arcane_stone_block"],
        "ARCWOOD1" => &["thaumrust_3:arcane/blocks/arcane_wood_block_from_logs"],
        "ARCWOOD2" => &["thaumrust_3:arcane/blocks/arcane_wood_block_from_greatwood_log"],
        "JAR" => &["thaumrust_3:arcane/blocks/warded_jar"],
        "ARCANEBOREBASE" => &["thaumrust_3:arcane/blocks/arcane_bore_base"],
        "ENCHFABRIC" => &["thaumrust_3:arcane/enchanted_fabric"],
        "ROBE_CHEST" => &["thaumrust_3:arcane/thaumaturges_robe"],
        "ROBE_LEGS" => &["thaumrust_3:arcane/thaumaturges_leggings"],
        "ROBE_FEET" => &["thaumrust_3:arcane/thaumaturges_boots"],
        "THAUMOMETER" => &["thaumrust_3:arcane/thaumometer"],
        "IRONKEY" => &["thaumrust_3:arcane/iron_arcane_key"],
        "GOLDKEY" => &["thaumrust_3:arcane/gold_arcane_key"],
        _ => return None,
    })
}

fn infusion(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "HUNGRYCHEST" => &["thaumrust_3:infusion/blocks/hungry_chest"],
        "LEVITATOR" => &["thaumrust_3:infusion/blocks/arcane_levitator"],
        "ARCANEEAR" => &["thaumrust_3:infusion/blocks/arcane_ear"],
        "MIRROR" => &["thaumrust_3:infusion/blocks/magic_mirror"],
        "ARCANEDOOR" => &["thaumrust_3:infusion/blocks/arcane_door"],
        "ARCANEPLATE" => &["thaumrust_3:infusion/blocks/arcane_pressure_plate"],
        "JARBRAIN" => &["thaumrust_3:infusion/blocks/brain_in_a_jar"],
        "ARCANEALEMBIC" => &["thaumrust_3:infusion/blocks/arcane_alembic"],
        "ARCANEBELLOWS" => &["thaumrust_3:infusion/blocks/arcane_bellows"],
        "ARCANEBORE" => &["thaumrust_3:infusion/blocks/arcane_bore"],
        "CRYSTALCORE" => &["thaumrust_3:infusion/blocks/crystal_core"],
        "CRYSTALCAPACITOR" => &["thaumrust_3:infusion/blocks/crystal_capacitor"],
        "C_CRYSTALCLUSTER" => &[
            "thaumrust_3:infusion/blocks/air_crystal_cluster",
            "thaumrust_3:infusion/blocks/fire_crystal_cluster",
            "thaumrust_3:infusion/blocks/water_crystal_cluster",
            "thaumrust_3:infusion/blocks/earth_crystal_cluster",
            "thaumrust_3:infusion/blocks/vis_crystal_cluster",
            "thaumrust_3:infusion/blocks/mixed_crystal_cluster",
        ],
        "PORTABLEHOLE" => &["thaumrust_3:infusion/misc/portable_hole"],
        "MIRRORGLASS" => &["thaumrust_3:infusion/misc/mirrored_glass"],
        "HANDMIRROR" => &["thaumrust_3:infusion/misc/magic_hand_mirror"],
        "GOGGLES" => &["thaumrust_3:infusion/misc/goggles_of_revealing"],
        "FLUXFILTER" => &["thaumrust_3:infusion/misc/flux_filter"],
        "GOLEMANCY" => &["thaumrust_3:infusion/golem_parts/golem_animation_core_basic"],
        "GOLEMFAST" => &["thaumrust_3:infusion/golem_parts/golem_animation_core_speed"],
        "GOLEMSMART" => &["thaumrust_3:infusion/golem_parts/golem_animation_core_intelligence"],
        "GOLEMSIGHT" => &["thaumrust_3:infusion/golem_parts/golem_animation_core_perception"],
        "GOLEMSTRONG" => &["thaumrust_3:infusion/golem_parts/golem_animation_core_strength"],
        "TINYHAT" => &["thaumrust_3:infusion/golem_parts/golem_top_hat"],
        "TINYGLASSES" => &["thaumrust_3:infusion/golem_parts/golem_spectacles"],
        "TINYBOWTIE" => &["thaumrust_3:infusion/golem_parts/golem_bowtie"],
        "TINYFEZ" => &["thaumrust_3:infusion/golem_parts/golem_fez"],
        "TINYDART" => &["thaumrust_3:infusion/golem_parts/golem_dart_launcher"],
        "TINYVISOR" => &["thaumrust_3:infusion/golem_parts/golem_visor"],
        "TINYARMOR" => &["thaumrust_3:infusion/golem_parts/golem_iron_plating"],
        "C_GOLEMWOOD" => {
            golem!("wood_golem": "basic" "speed" "intelligence" "perception" "strength")
        }
        "C_GOLEMSTONE" => {
            golem!("stone_golem": "basic" "speed" "intelligence" "perception" "strength")
        }
        "C_GOLEMCLAY" => {
            golem!("clay_golem": "basic" "speed" "intelligence" "perception" "strength")
        }
        "C_GOLEMIRON" => {
            golem!("iron_golem_guardian": "basic" "speed" "intelligence" "perception" "strength")
        }
        // Tallow takes no core of intelligence, straw none of strength.
        "C_GOLEMTALLOW" => golem!("tallow_golem": "basic" "speed" "perception" "strength"),
        "C_GOLEMSTRAW" => golem!("straw_golem": "basic" "speed" "intelligence" "perception"),
        "GOLEMSTONEADV" => &["thaumrust_3:infusion/golems/advanced_stone_golem"],
        "GOLEMCLAYADV" => &["thaumrust_3:infusion/golems/advanced_clay_golem"],
        "WANDADEPT" => &["thaumrust_3:infusion/wands/wand_of_the_adept"],
        "WANDMAGE" => &["thaumrust_3:infusion/wands/wand_of_the_thaumaturge"],
        "WANDFIRE" => &["thaumrust_3:infusion/wands/wand_of_fire"],
        "WANDFROST" => &["thaumrust_3:infusion/wands/wand_of_frost"],
        "WANDLIGHTNING" => &["thaumrust_3:infusion/wands/wand_of_lightning"],
        "WANDEXCHANGE" => &["thaumrust_3:infusion/wands/wand_of_equal_trade"],
        "WANDEXCAVATE" => &["thaumrust_3:infusion/wands/wand_of_excavation"],
        "ELEMENTALAXE" => &["thaumrust_3:infusion/gear/axe_of_the_stream"],
        "ELEMENTALPICKAXE" => &["thaumrust_3:infusion/gear/pickaxe_of_the_core"],
        "ELEMENTALSWORD" => &["thaumrust_3:infusion/gear/sword_of_the_zephyr"],
        "ELEMENTALSHOVEL" => &["thaumrust_3:infusion/gear/shovel_of_the_earthmover"],
        "ELEMENTALHOE" => &["thaumrust_3:infusion/gear/hoe_of_growth"],
        "BOOTSTRAVELLER" => &["thaumrust_3:infusion/gear/boots_of_the_traveller"],
        _ => return None,
    })
}

fn crucible(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "ALUMENTUM" => &["thaumrust_3:crucible/alumentum"],
        "GUNPOWDER" => &["thaumrust_3:crucible/gunpowder"],
        "NITOR" => &["thaumrust_3:crucible/nitor"],
        "THAUMIUM" => &["thaumrust_3:crucible/thaumium_ingot"],
        "TALLOW" => &["thaumrust_3:crucible/magic_tallow"],
        "BASTRANS" => &["thaumrust_3:crucible/gold_nugget"],
        "TRANSIRON" => &["thaumrust_3:crucible/iron_nugget"],
        "TRANSCOPPER" => &["thaumrust_3:crucible/copper_nugget"],
        "TRANSTIN" => &["thaumrust_3:crucible/tin_nugget"],
        "TRANSSILVER" => &["thaumrust_3:crucible/silver_nugget"],
        "TRANSLEAD" => &["thaumrust_3:crucible/lead_nugget"],
        _ => return None,
    })
}

/// Which of a list of alternatives is on the page: the next one each second,
/// and the first again after the last. `ticks` is any clock of 20 a second.
pub fn shown<T>(alternatives: &[T], ticks: u64) -> Option<&T> {
    let count = alternatives.len() as u64;
    (count > 0).then(|| &alternatives[(ticks / 20 % count) as usize])
}

/// A recipe page that cannot be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    pub research: String,
    pub kind: Kind,
    pub key: String,
    /// The recipe that is not loaded; none when the book does not know the key.
    pub recipe: Option<&'static str>,
}

/// Every page whose key leads to no recipe or structure. `loaded` says whether
/// a recipe id is there.
pub fn missing(
    pages: &Pages,
    structures: &Structures,
    loaded: impl Fn(&str) -> bool,
) -> Vec<Missing> {
    let mut out = Vec::new();
    for (research, pages) in pages {
        for (kind, key) in pages.iter().filter_map(Page::recipe) {
            let mut report = |recipe| {
                out.push(Missing {
                    research: research.clone(),
                    kind,
                    key: key.to_owned(),
                    recipe,
                });
            };
            match recipe_ids(kind, key) {
                Some(ids) => ids
                    .iter()
                    .filter(|id| !loaded(id))
                    .for_each(|id| report(Some(*id))),
                None if kind == Kind::Compound && structures.contains_key(key) => {}
                None => report(None),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::HashSet;
    use std::path::PathBuf;

    fn in_mod(path: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)
    }

    #[test]
    fn the_embedded_data_is_the_content_files() {
        let read = |path: &str| -> Value {
            let text = std::fs::read_to_string(in_mod(path)).expect(path);
            serde_json::from_str(&text).expect(path)
        };
        let content = "content/assets/thaumrust_3";
        for name in ["pages", "structures"] {
            let ours = read(&format!("src/research/data/{name}.json"));
            let file = read(&format!("{content}/research_book/{name}.json"));
            assert!(ours == file, "copy {name}.json to src/research/data again");
        }
        let mut lang = read(&format!("{content}/lang/en_us.json"));
        let texts = lang.as_object_mut().unwrap();
        texts.retain(|key, _| key.starts_with("research."));
        for (key, text) in texts.iter() {
            assert_eq!(english(key), text.as_str().unwrap(), "{key}");
        }
        let ours = read("src/research/data/en_us.json");
        assert_eq!(ours.as_object().unwrap().len(), texts.len());
    }

    /// The contract's facts, taken from the Java and `research.xml`.
    fn facts(part: &str) -> Value {
        let path = in_mod("../../planning/mods/thaumrust_3.contract/research_book.json");
        let text = std::fs::read_to_string(path).expect("the contract");
        let contract: Value = serde_json::from_str(&text).expect("the contract is JSON");
        contract["facts"][part].clone()
    }

    /// A page as the facts write it: `text`, or `<kind>:<recipe key>`.
    fn fact_form(page: &Page) -> String {
        let (kind, key) = match page {
            Page::Text(_) => return "text".to_owned(),
            Page::Crucible(key) => ("crucible", key),
            Page::Crafting(key) => ("crafting", key),
            Page::ArcaneCrafting(key) => ("arcanecrafting", key),
            Page::InfusionCrafting(key) => ("infusioncrafting", key),
            Page::CompoundCrafting(key) => ("compoundcrafting", key),
        };
        format!("{kind}:{key}")
    }

    /// The original's pages, written in our format and read back.
    fn original_pages() -> Pages {
        let research = facts("b")["research"].clone();
        let mut json = serde_json::Map::new();
        for (key, entry) in research.as_object().unwrap() {
            let pages = entry["pages"].as_array().unwrap().iter().enumerate();
            let pages = pages.map(|(index, page)| {
                let page = page.as_str().unwrap();
                match page.split_once(':') {
                    Some((kind, recipe)) => serde_json::json!({ kind: recipe }),
                    None => serde_json::json!({ "text": page_lang_key(key, index) }),
                }
            });
            json.insert(key.clone(), pages.collect());
        }
        parse_pages(&Value::Object(json).to_string()).unwrap()
    }

    #[test]
    fn pages_are_read_in_order() {
        let pages = parse_pages(
            r#"{"TALLOW": [{"text": "a"}, {"crucible": "TALLOW"}, {"arcanecrafting": "TALLOW"}]}"#,
        )
        .unwrap();
        let recipes: Vec<_> = pages["TALLOW"].iter().map(Page::recipe).collect();
        assert_eq!(
            recipes,
            [
                None,
                Some((Kind::Crucible, "TALLOW")),
                Some((Kind::Arcane, "TALLOW"))
            ]
        );
        assert!(parse_pages(r#"{"A": [{"smelting": "B"}]}"#).is_err());
        assert_eq!(
            page_lang_key("SCRIBE", 0),
            "research.thaumrust_3.scribe.page.0"
        );
    }

    #[test]
    fn structures_are_the_originals() {
        let facts = facts("a")["structures"].clone();
        let expected: Vec<_> = facts
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, value)| value.is_object())
            .collect();
        assert_eq!(expected.len(), 7);
        assert_eq!(structures().len(), 7);
        for (key, fact) in expected {
            let ours = &structures()[key];
            assert_eq!(serde_json::json!(ours.size), fact["size"], "{key}");
            assert_eq!(serde_json::json!(ours.vis), fact["vis"], "{key}");
            if fact["layers"].is_null() {
                let flat: Vec<_> = ours.layers.iter().flatten().flatten().collect();
                assert_eq!(serde_json::json!(flat), fact["blocks"], "{key}");
            } else {
                assert_eq!(serde_json::json!(ours.layers), fact["layers"], "{key}");
            }
        }
    }

    #[test]
    fn a_structure_must_have_its_size() {
        let short = r#"{"A": {"size": [1, 2, 1], "vis": 0, "layers": [[["b"]]]}}"#;
        assert!(parse_structures(short).unwrap_err().starts_with("A:"));
    }

    #[test]
    fn the_furnace_page_says_its_title_and_cost() {
        assert_eq!(Kind::Compound.title(), "Mystical Construct");
        assert_eq!(
            structures()["INFERNALFURNACE"].vis_line().as_deref(),
            Some("100 vis")
        );
        assert_eq!(structures()["RESTABLE"].vis_line(), None);
    }

    #[test]
    fn blocks_stand_where_the_original_draws_them() {
        let furnace = structures()["INFERNALFURNACE"].placed();
        assert_eq!(furnace.len(), 26);
        let at = |block: &str| {
            let found = furnace.iter().find(|placed| placed.block == block).unwrap();
            (found.x, found.y, found.layer)
        };
        // x + 16 + (i + k) * 16 and y + 116 - 75 + (k - i) * 8 + layer * 50.
        assert_eq!(at("minecraft:nether_bricks"), (80, 41, 0));
        assert_eq!(at("minecraft:lava"), (48, 91, 1));
        assert_eq!(at("minecraft:iron_bars"), (32, 99, 1));

        let table = structures()["RESTABLE"].placed();
        let places: Vec<_> = table.iter().map(|p| (p.x, p.y, p.layer)).collect();
        assert_eq!(places, [(40, 66, 0), (56, 124, 1), (40, 116, 1)]);
    }

    #[test]
    fn every_key_of_the_original_resolves() {
        let pages = original_pages();
        assert_eq!(pages.len(), 85);
        assert_eq!(pages.values().map(Vec::len).sum::<usize>(), 213);
        let has_file = |id: &str| {
            let name = id.strip_prefix("thaumrust_3:").expect(id);
            in_mod(&format!("content/data/thaumrust_3/recipe/{name}.json")).is_file()
        };
        assert_eq!(missing(&pages, structures(), has_file), []);
    }

    #[test]
    fn no_recipe_is_shown_for_two_keys() {
        let mut seen = HashSet::new();
        for (kind, key) in original_pages().values().flatten().filter_map(Page::recipe) {
            for id in recipe_ids(kind, key).unwrap_or_default() {
                assert!(seen.insert(*id), "{id} twice");
            }
        }
        // 30 golems and 6 clusters, 16 markers and 16 warded stones among them.
        let golems = seen.iter().filter(|id| id.contains("/golems/")).count();
        assert_eq!(golems, 30);
    }

    #[test]
    fn what_does_not_resolve_is_listed() {
        let pages = parse_pages(
            r#"{"A": [{"crafting": "NOPE"}, {"compoundcrafting": "NOPE"}, {"crucible": "NITOR"},
                {"compoundcrafting": "CRUCIBLE"}, {"text": "NOPE"}]}"#,
        )
        .unwrap();
        let found: Vec<_> = missing(&pages, structures(), |_| false)
            .into_iter()
            .map(|m| (m.kind, m.key, m.recipe))
            .collect();
        assert_eq!(
            found,
            [
                (Kind::Crafting, "NOPE".to_owned(), None),
                (Kind::Compound, "NOPE".to_owned(), None),
                (
                    Kind::Crucible,
                    "NITOR".to_owned(),
                    Some("thaumrust_3:crucible/nitor")
                ),
            ]
        );
    }

    #[test]
    fn alternatives_take_turns_each_second() {
        let markers = recipe_ids(Kind::Crafting, "MARKERBLOCK").unwrap();
        let stones = recipe_ids(Kind::Arcane, "WARDEDSTONE").unwrap();
        assert_eq!((markers.len(), stones.len()), (16, 16));
        assert_eq!(shown(markers, 19), Some(&markers[0]));
        assert_eq!(shown(markers, 20), Some(&markers[1]));
        assert_eq!(shown(markers, 16 * 20), Some(&markers[0]));
        assert!(markers[0].ends_with("/white_marker"));
        assert!(stones[0].ends_with("/black_warded_stone"));
        assert_eq!(shown::<u8>(&[], 5), None);
    }

    #[test]
    fn the_ports_pages_are_the_originals() {
        let path = in_mod("content/assets/thaumrust_3/research_book/pages.json");
        let text = std::fs::read_to_string(path).expect("pages.json");
        let form = |pages: &Pages| -> BTreeMap<String, Vec<String>> {
            let forms = |pages: &Vec<Page>| pages.iter().map(fact_form).collect();
            pages.iter().map(|(k, v)| (k.clone(), forms(v))).collect()
        };
        let ours = parse_pages(&text).unwrap();
        assert_eq!(form(&ours), form(&original_pages()));

        let lang = in_mod("content/assets/thaumrust_3/lang/en_us.json");
        let lang: Value = serde_json::from_str(&std::fs::read_to_string(lang).unwrap()).unwrap();
        let research_facts = facts("b")["research"].clone();
        for (research, pages) in &ours {
            let fact = &research_facts[research];
            assert_eq!(lang[lang_key(research, "name")], fact["name"]);
            assert_eq!(lang[lang_key(research, "popup")], fact["popup"]);
            let long = lang[lang_key(research, "long")].as_str().unwrap_or("");
            assert_eq!(
                long.chars().count() as u64,
                fact["long_text_chars"],
                "{research}"
            );
            for (index, page) in pages.iter().enumerate() {
                if let Page::Text(key) = page {
                    assert_eq!(*key, page_lang_key(research, index));
                    assert!(lang[key].is_string(), "{key} has no text");
                }
            }
        }
    }
}
