//! The switches for single blocks and items (`ConfigurableFeatureManager`): the categories `blocks`
//! and `items` of the settings, one line a thing, by the name the original registers it with.
//! `generic` and `genericUnstackable` have none (`isConfigurable = false`): the parts (beam, line,
//! pointer, ...) are always there.
//!
//! The original registers nothing for a name that is off, and asks `Blocks.x != null` or
//! `Items.x != null` wherever something hangs on it. Here the thing stays registered, so that a world
//! keeps what stands in it: what is placed or carried works on. What the original asks is
//! `settings().switches.has(id)`:
//!
//! | asked in | goes with the thing |
//! |---|---|
//! | `Config#register` | its recipes and those that take it (the hooks' `base::switches`), its loot, the trophies mobs leave, the filling of a bucket with XP juice |
//! | `PlayerDeathHandler` | the graves of the dead |
//! | `EntityEventHandler` | the info book for a new player |
//! | `PageBuilder`, the creative tab | its page and its place, as they list what is registered |
//!
//! Not followed, for what stands or is carried works on: the renderers of `ClientProxy`, and the
//! handlers of elevators, cursor, luggage, `/dev/null`, tank and scaffolding.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switch {
    pub category: &'static str,
    /// As the original's file writes it.
    pub name: &'static str,
    /// What it switches here.
    pub id: &'static str,
}

const fn block(name: &'static str, id: &'static str) -> Switch {
    let category = "blocks";
    Switch { category, name, id }
}

const fn item(name: &'static str, id: &'static str) -> Switch {
    let category = "items";
    Switch { category, name, id }
}

/// In the order the original registers them.
pub const SWITCHES: [Switch; 67] = [
    block("ladder", "openblocks:ladder"),
    block("guide", "openblocks:guide"),
    block("builder_guide", "openblocks:builder_guide"),
    block("elevator", "openblocks:elevator"),
    block("elevator_rotating", "openblocks:elevator_rotating"),
    block("heal", "openblocks:heal"),
    block("target", "openblocks:target"),
    block("grave", "openblocks:grave"),
    block("flag", "openblocks:flag"),
    block("tank", "openblocks:tank"),
    block("trophy", "openblocks:trophy"),
    block("beartrap", "openblocks:bear_trap"),
    block("sprinkler", "openblocks:sprinkler"),
    block("cannon", "openblocks:cannon"),
    block("vacuumhopper", "openblocks:vacuumhopper"),
    block("sponge", "openblocks:sponge"),
    block("bigbutton", "openblocks:bigbutton"),
    block("imaginary", "openblocks:imaginary"),
    block("fan", "openblocks:fan"),
    block("xpbottler", "openblocks:xpbottler"),
    block("village_highlighter", "openblocks:village_highlighter"),
    block("path", "openblocks:path"),
    block("autoanvil", "openblocks:autoanvil"),
    block("autoenchantmenttable", "openblocks:autoenchantmenttable"),
    block("xpdrain", "openblocks:xpdrain"),
    block("blockbreaker", "openblocks:blockbreaker"),
    block("blockPlacer", "openblocks:block_placer"),
    block("itemDropper", "openblocks:item_dropper"),
    block("ropeladder", "openblocks:ropeladder"),
    block("donationStation", "openblocks:donation_station"),
    block("paintmixer", "openblocks:paintmixer"),
    block("canvas", "openblocks:canvas"),
    block("paintcan", "openblocks:paintcan"),
    block("canvasglass", "openblocks:canvasglass"),
    block("projector", "openblocks:projector"),
    block("drawingtable", "openblocks:drawingtable"),
    block("sky", "openblocks:sky"),
    block("xpshower", "openblocks:xpshower"),
    block("goldenegg", "openblocks:goldenegg"),
    block("scaffolding", "openblocks:scaffolding"),
    item("hangglider", "openblocks:hangglider"),
    item("luggage", "openblocks:luggage"),
    item("sonicglasses", "openblocks:sonicglasses"),
    item("pencilGlasses", "openblocks:pencil_glasses"),
    item("crayonGlasses", "openblocks:crayon_glasses"),
    item("technicolorGlasses", "openblocks:technicolor_glasses"),
    item("seriousGlasses", "openblocks:serious_glasses"),
    item("craneControl", "openblocks:crane_control"),
    item("craneBackpack", "openblocks:crane_backpack"),
    item("slimalyzer", "openblocks:slimalyzer"),
    item("filledbucket", "openblocks:filledbucket"),
    item("sleepingBag", "openblocks:sleeping_bag"),
    item("paintBrush", "openblocks:paint_brush"),
    item("stencil", "openblocks:stencil"),
    item("squeegee", "openblocks:squeegee"),
    item("heightMap", "openblocks:height_map"),
    item("emptyMap", "openblocks:empty_map"),
    item("cartographer", "openblocks:cartographer"),
    item("tastyClay", "openblocks:tasty_clay"),
    item("goldenEye", "openblocks:golden_eye"),
    item("cursor", "openblocks:cursor"),
    item("infoBook", "openblocks:info_book"),
    item("devnull", "openblocks:devnull"),
    item("spongeonastick", "openblocks:spongeonastick"),
    item("pedometer", "openblocks:pedometer"),
    item("epicEraser", "openblocks:epic_eraser"),
    item("wrench", "openblocks:wrench"),
];

/// What the settings file says above the switches of a category.
pub fn heading(category: &str) -> &'static str {
    match category {
        "blocks" => {
            "Each block of the mod. false: no recipe makes or takes it, it is in no creative tab, loot or info book,\n\
             and what hangs on it is off (graves on death, trophies of mobs). What stands in a world stays and works.\n\
             Recipes, loot and the creative tabs follow at the next /reload or when a world is opened."
        }
        "items" => "Each item of the mod, as the blocks above.",
        _ => "",
    }
}

/// What is switched off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Switches {
    off: BTreeSet<&'static str>,
}

impl Switches {
    /// `is_on` answers None where the file has nothing to say: the thing is there then.
    pub fn read(mut is_on: impl FnMut(&Switch) -> Option<bool>) -> Self {
        let off = SWITCHES
            .iter()
            .filter(|switch| is_on(switch) == Some(false));
        Self {
            off: off.map(|switch| switch.id).collect(),
        }
    }

    /// `OpenBlocks.Blocks.x != null` and `Items.x != null`, asked with the thing's id. Whatever has no
    /// switch is there.
    pub fn has(&self, id: &str) -> bool {
        !self.off.contains(id)
    }

    /// The ids of what is off.
    pub fn off(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.off.iter().copied()
    }

    pub fn has_all(&self) -> bool {
        self.off.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The `name` of every `@RegisterBlock` and `@RegisterItem` in `OpenBlocks.java`.
    const BLOCKS: &str = "ladder guide builder_guide elevator elevator_rotating heal target grave \
        flag tank trophy beartrap sprinkler cannon vacuumhopper sponge bigbutton imaginary fan \
        xpbottler village_highlighter path autoanvil autoenchantmenttable xpdrain blockbreaker \
        blockPlacer itemDropper ropeladder donationStation paintmixer canvas paintcan canvasglass \
        projector drawingtable sky xpshower goldenegg scaffolding";
    const ITEMS: &str = "hangglider generic luggage sonicglasses pencilGlasses crayonGlasses \
        technicolorGlasses seriousGlasses craneControl craneBackpack slimalyzer filledbucket \
        sleepingBag paintBrush stencil squeegee heightMap emptyMap cartographer tastyClay goldenEye \
        genericUnstackable cursor infoBook devnull spongeonastick pedometer epicEraser wrench";
    /// What the two without a switch are made of (`MetasGeneric`, `MetasGenericUnstackable`).
    const PARTS: &str = "assistant_base beam crane_engine crane_magnet gliderwing line \
        map_controller map_memory pointer sketching_pencil unprepared_stencil";

    /// The names of the files that say what there is.
    fn things(folder: &str) -> Vec<String> {
        let data =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/data/openblocks/horizon");
        let files = std::fs::read_dir(data.join(folder)).unwrap();
        let name = |path: PathBuf| path.file_stem().unwrap().to_string_lossy().into_owned();
        files.map(|file| name(file.unwrap().path())).collect()
    }

    #[test]
    fn the_names_are_the_original_s_and_two_have_no_switch() {
        let named = |category: &str| -> Vec<&str> {
            let of = SWITCHES.iter().filter(|one| one.category == category);
            of.map(|one| one.name).collect()
        };
        assert_eq!(
            named("blocks"),
            BLOCKS.split_whitespace().collect::<Vec<_>>()
        );
        let items: Vec<_> = ITEMS
            .split_whitespace()
            .filter(|name| !name.starts_with("generic"))
            .collect();
        assert_eq!(named("items"), items);
    }

    #[test]
    fn every_thing_has_its_switch_and_every_switch_its_thing() {
        for (category, folder, others) in [("blocks", "block", ""), ("items", "item", PARTS)] {
            let mut things = things(folder);
            things.retain(|name| !others.split_whitespace().any(|other| other == name));
            things.sort_unstable();
            let switches = SWITCHES.iter().filter(|one| one.category == category);
            let mut switched: Vec<_> = switches
                .map(|one| one.id.strip_prefix("openblocks:").unwrap())
                .collect();
            switched.sort_unstable();
            assert_eq!(switched, things, "{category}");
        }
    }

    #[test]
    fn only_an_off_takes_a_thing_away() {
        let all = Switches::read(|_| None);
        assert!(all.has_all() && all.has("openblocks:grave"));
        assert_eq!(all, Switches::read(|_| Some(true)));
        let some = Switches::read(|switch| Some(switch.name != "beartrap"));
        assert!(!some.has_all());
        assert!(!some.has("openblocks:bear_trap"));
        assert!(some.has("openblocks:grave"));
        assert!(some.has("openblocks:beam"));
    }
}
