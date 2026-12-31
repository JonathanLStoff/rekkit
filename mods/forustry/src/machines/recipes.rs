use super::{World, fits, placed, shaped, wanted};
use crate::machines::crates::CRATES;
use rekkit_core::fluid::FluidStack;
use rekkit_core::inventory::ItemStack;

const WATER: &str = "minecraft:water";
const SEED_OIL: &str = "forustry:fluid_seed_oil";
const HONEY: &str = "forustry:fluid_honey";
const JUICE: &str = "forustry:fluid_juice";
const CARTON: &str = "forustry:carton";
const CRATE: &str = "forustry:crate";

type Key = &'static [(char, &'static str)];

struct Shaped {
    time: i32,
    fluid: Option<(&'static str, u32)>,
    crate_box: &'static str,
    out: (&'static str, u32),
    rows: &'static [&'static str],
    key: Key,
}

const fn wet(
    time: i32,
    fluid: (&'static str, u32),
    out: (&'static str, u32),
    rows: &'static [&'static str],
    key: Key,
) -> Shaped {
    Shaped {
        time,
        fluid: Some(fluid),
        crate_box: "",
        out,
        rows,
        key,
    }
}

const fn boxed(
    out: &'static str,
    crate_box: &'static str,
    rows: &'static [&'static str],
    key: Key,
) -> Shaped {
    Shaped {
        time: if crate_box.is_empty() { 5 } else { 20 },
        fluid: None,
        crate_box,
        out: (out, 1),
        rows,
        key,
    }
}

const fn stamps(out: &'static str, key: Key) -> Shaped {
    wet(10, (SEED_OIL, 300), (out, 9), &["XXX", "###"], key)
}

macro_rules! woven {
    ($kind:literal) => {
        wet(
            200,
            (WATER, 1000),
            (concat!("forustry:", $kind, "_bag_t2"), 1),
            &["WXW", "WTW", "WWW"],
            &[
                ('X', DIAMOND),
                ('W', "forustry:woven_silk"),
                ('T', concat!("forustry:", $kind, "_bag")),
            ],
        )
    };
}

const PAPER: &str = "minecraft:paper";
const LOG: &str = "#minecraft:logs";
const PLANK: &str = "#minecraft:planks";
const STICK: &str = "#c:rods/wooden";
const DIRT: &str = "minecraft:dirt";
const SAND: &str = "#minecraft:sand";
const RED: &str = "#c:dusts/redstone";
const PULP: &str = "forustry:wood_pulp";
const TIN: &str = "#c:ingots/tin";
const BRONZE: &str = "#c:ingots/bronze";
const COPPER: &str = "#c:ingots/copper";
const IRON: &str = "#c:ingots/iron";
const GOLD: &str = "#c:ingots/gold";
const DIAMOND: &str = "#c:gems/diamond";
const PANE: &str = "#c:glass_panes";
const WAX: &str = "forustry:beeswax";
const MULCH: &str = "forustry:mulch";

const RING: &[&str] = &["###", "# #", "###"];
const TOOL: &[&str] = &["X#X", "X#X", "RDR"];
const BOARD: &[&str] = &["R#R", "R#R", "R#R"];
const CHARGE: &[&str] = &["Z#Z", "#Y#", "X#X"];

const CARPENTER: &[Shaped] = &[
    wet(
        50,
        (SEED_OIL, 250),
        ("forustry:impregnated_casing", 1),
        RING,
        &[('#', LOG)],
    ),
    wet(
        50,
        (SEED_OIL, 500),
        ("forustry:escritoire", 1),
        &["#  ", "###", "# #"],
        &[('#', PLANK)],
    ),
    wet(
        10,
        (SEED_OIL, 100),
        ("forustry:impregnated_stick", 2),
        &["#", "#"],
        &[('#', LOG)],
    ),
    wet(5, (WATER, 250), (PULP, 4), &["#"], &[('#', LOG)]),
    wet(
        5,
        (WATER, 250),
        ("minecraft:paper", 1),
        &["#", "#"],
        &[('#', PULP)],
    ),
    wet(
        5,
        (WATER, 1000),
        ("forustry:soil_humus", 9),
        &["###", "#X#", "###"],
        &[('#', DIRT), ('X', MULCH)],
    ),
    wet(
        5,
        (WATER, 1000),
        ("forustry:soil_bog_earth", 8),
        &["#X#", "XYX", "#X#"],
        &[('#', DIRT), ('X', SAND), ('Y', MULCH)],
    ),
    wet(
        75,
        (WATER, 5000),
        ("forustry:hardened_casing", 1),
        &["# #", " Y ", "# #"],
        &[('#', DIAMOND), ('Y', "forustry:sturdy_casing")],
    ),
    wet(
        20,
        (WATER, 1000),
        ("forustry:circuit_board_basic", 1),
        &["R R", "R#R", "R R"],
        &[('#', TIN), ('R', RED)],
    ),
    wet(
        40,
        (WATER, 1000),
        ("forustry:circuit_board_enhanced", 1),
        BOARD,
        &[('#', BRONZE), ('R', RED)],
    ),
    wet(
        80,
        (WATER, 1000),
        ("forustry:circuit_board_refined", 1),
        BOARD,
        &[('#', IRON), ('R', RED)],
    ),
    wet(
        80,
        (WATER, 1000),
        ("forustry:circuit_board_intricate", 1),
        BOARD,
        &[('#', GOLD), ('R', RED)],
    ),
    wet(
        40,
        (WATER, 1000),
        ("forustry:soldering_iron", 1),
        &[" # ", "# #", "  B"],
        &[('#', IRON), ('B', BRONZE)],
    ),
    wet(
        5,
        (WATER, 1000),
        ("forustry:iodine_capsule", 1),
        CHARGE,
        &[
            ('#', "forustry:pollen_cluster"),
            ('X', "minecraft:gunpowder"),
            ('Y', "forustry:can_empty"),
            ('Z', "forustry:honey_drop"),
        ],
    ),
    wet(
        5,
        (WATER, 1000),
        ("forustry:dissipation_charge", 1),
        CHARGE,
        &[
            ('#', "forustry:royal_jelly"),
            ('X', "minecraft:gunpowder"),
            ('Y', "forustry:can_empty"),
            ('Z', "forustry:honeydew"),
        ],
    ),
    wet(
        5,
        (WATER, 1000),
        (CARTON, 2),
        &[" # ", "# #", " # "],
        &[('#', PULP)],
    ),
    wet(
        10,
        (WATER, 500),
        ("forustry:woven_silk", 1),
        &["###", "###", "###"],
        &[('#', "forustry:silk_wisp")],
    ),
    wet(
        20,
        (WATER, 1000),
        (CRATE, 24),
        &[" # ", "# #", " # "],
        &[('#', LOG)],
    ),
    wet(
        100,
        (WATER, 2000),
        ("forustry:beealyzer", 1),
        TOOL,
        &[('#', PANE), ('X', TIN), ('R', RED), ('D', DIAMOND)],
    ),
    wet(
        100,
        (WATER, 2000),
        ("forustry:treealyzer", 1),
        TOOL,
        &[('#', PANE), ('X', COPPER), ('R', RED), ('D', DIAMOND)],
    ),
    wet(
        100,
        (WATER, 2000),
        ("forustry:flutterlyzer", 1),
        TOOL,
        &[('#', PANE), ('X', BRONZE), ('R', RED), ('D', DIAMOND)],
    ),
    wet(
        50,
        (HONEY, 500),
        ("forustry:scented_paneling", 1),
        &[" J ", "###", "WPW"],
        &[
            ('#', PLANK),
            ('J', "forustry:royal_jelly"),
            ('W', WAX),
            ('P', "forustry:pollen_cluster"),
        ],
    ),
    wet(
        30,
        (WATER, 600),
        ("forustry:candle", 24),
        &[" X ", "###", "###"],
        &[('#', WAX), ('X', "minecraft:string")],
    ),
    wet(
        10,
        (WATER, 200),
        ("forustry:candle", 6),
        &["#X#"],
        &[('#', WAX), ('X', "forustry:silk_wisp")],
    ),
    woven!("miner"),
    woven!("digger"),
    woven!("forester"),
    woven!("hunter"),
    woven!("adventurer"),
    woven!("builder"),
    stamps(
        "forustry:stamps_1n",
        &[('X', "#c:gems/apatite"), ('#', PAPER)],
    ),
    stamps(
        "forustry:stamps_2n",
        &[('X', "#c:ingots/copper"), ('#', PAPER)],
    ),
    stamps(
        "forustry:stamps_5n",
        &[('X', "#c:ingots/tin"), ('#', PAPER)],
    ),
    stamps(
        "forustry:stamps_10n",
        &[('X', "#c:ingots/gold"), ('#', PAPER)],
    ),
    wet(
        10,
        (WATER, 250),
        ("forustry:letters", 1),
        &["###", "###"],
        &[('#', PULP)],
    ),
    boxed(
        "forustry:kit_pickaxe",
        CARTON,
        &["###", " X ", " X "],
        &[('#', BRONZE), ('X', STICK)],
    ),
    boxed(
        "forustry:kit_shovel",
        CARTON,
        &[" # ", " X ", " X "],
        &[('#', BRONZE), ('X', STICK)],
    ),
    Shaped {
        out: (BRONZE, 2),
        ..boxed("", "", &["#"], &[('#', "forustry:broken_bronze_pickaxe")])
    },
    boxed(
        BRONZE,
        "",
        &["#"],
        &[('#', "forustry:broken_bronze_shovel")],
    ),
    Shaped {
        time: 100,
        ..boxed(
            "minecraft:ender_pearl",
            "",
            &[" # ", "###", " # "],
            &[('#', "forustry:pulsating_mesh")],
        )
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Carpenter {
    pub time: i32,
    pub fluid: Option<(&'static str, u32)>,
    pub crate_box: &'static str,
    pub product: String,
    pub count: u32,
    pub cells: Vec<&'static str>,
}

impl Carpenter {
    pub fn id(&self) -> String {
        format!("{} {}", self.product, self.cells.join(" "))
    }

    pub fn wants(&self) -> Vec<&str> {
        self.cells.clone()
    }

    pub fn find(
        world: &dyn World,
        grid: &[String],
        in_box: &str,
        fluid: Option<&str>,
    ) -> Option<Self> {
        if grid.iter().all(String::is_empty) {
            return None;
        }
        let right = |r: &&Shaped| {
            r.fluid.is_none_or(|(id, _)| Some(id) == fluid)
                && (r.crate_box.is_empty() || r.crate_box == in_box)
                && shaped(world, r.rows, r.key, grid)
        };
        if let Some(r) = CARPENTER.iter().find(right) {
            return Some(Self {
                time: r.time,
                fluid: r.fluid,
                crate_box: r.crate_box,
                product: product(r.out.0),
                count: r.out.1,
                cells: cells(r.rows, r.key),
            });
        }
        Self::crating(world, grid, in_box, fluid)
    }

    fn crating(
        world: &dyn World,
        grid: &[String],
        in_box: &str,
        fluid: Option<&str>,
    ) -> Option<Self> {
        let set: Vec<&str> = grid
            .iter()
            .map(String::as_str)
            .filter(|c| !c.is_empty())
            .collect();
        if let [one] = set[..] {
            let (full, content) = CRATES.iter().find(|(id, _)| *id == one)?;
            return Some(Self {
                time: 5,
                fluid: None,
                crate_box: "",
                product: product(content),
                count: 9,
                cells: vec![full],
            });
        }
        if set.len() != 9 || in_box != CRATE || fluid != Some(WATER) {
            return None;
        }
        let holds = |content: &str| set.iter().all(|item| fits(world, content, item));
        let (full, content) = CRATES.iter().find(|(_, content)| holds(content))?;
        Some(Self {
            time: 5,
            fluid: Some((WATER, 100)),
            crate_box: CRATE,
            product: full.to_string(),
            count: 1,
            cells: vec![content; 9],
        })
    }
}

fn product(id: &str) -> String {
    match id.strip_prefix("#c:ingots/") {
        Some(metal) => format!("forustry:ingot_{metal}"),
        None => id.to_string(),
    }
}

fn cells(rows: &[&str], key: Key) -> Vec<&'static str> {
    let first = placed(rows).next().unwrap_or([' '; 9]);
    let signs = first.into_iter().filter(|sign| *sign != ' ');
    signs.map(|sign| wanted(key, sign)).collect()
}

pub fn is_box(item: &str) -> bool {
    item == CARTON || item == CRATE
}

pub struct Centrifuge {
    pub input: &'static str,
    pub time: i32,
    pub products: &'static [(&'static str, u32, u32)],
}

const DROP: &str = "forustry:honey_drop";
const PROPOLIS: &str = "forustry:propolis";
const REFRACTORY: &str = "forustry:refractory_wax";

const fn comb(input: &'static str, products: &'static [(&'static str, u32, u32)]) -> Centrifuge {
    Centrifuge {
        input,
        time: 20,
        products,
    }
}

const CENTRIFUGE: &[Centrifuge] = &[
    comb("forustry:honey_comb", &[(WAX, 1, 100), (DROP, 1, 90)]),
    comb(
        "forustry:cocoa_comb",
        &[(WAX, 1, 100), ("minecraft:cocoa_beans", 1, 50)],
    ),
    comb(
        "forustry:simmering_comb",
        &[(REFRACTORY, 1, 100), ("forustry:phosphor", 2, 70)],
    ),
    comb(
        "forustry:stringy_comb",
        &[(PROPOLIS, 1, 100), (DROP, 1, 40)],
    ),
    comb(
        "forustry:frozen_comb",
        &[
            (WAX, 1, 80),
            (DROP, 1, 70),
            ("minecraft:snowball", 1, 40),
            ("forustry:crystalline_pollen_cluster", 1, 20),
        ],
    ),
    comb(
        "forustry:dripping_comb",
        &[("forustry:honeydew", 1, 100), (DROP, 1, 40)],
    ),
    comb(
        "forustry:silky_comb",
        &[(DROP, 1, 100), ("forustry:silky_propolis", 1, 80)],
    ),
    comb("forustry:parched_comb", &[(WAX, 1, 100), (DROP, 1, 90)]),
    comb(
        "forustry:mysterious_comb",
        &[("forustry:pulsating_propolis", 1, 100), (DROP, 1, 40)],
    ),
    comb("forustry:irradiated_comb", &[]),
    comb(
        "forustry:powdery_comb",
        &[(DROP, 1, 20), (WAX, 1, 20), ("minecraft:gunpowder", 1, 90)],
    ),
    comb(
        "forustry:wheaten_comb",
        &[(DROP, 1, 20), (WAX, 1, 20), ("minecraft:wheat", 1, 80)],
    ),
    comb("forustry:mossy_comb", &[(WAX, 1, 100), (DROP, 1, 90)]),
    comb(
        "forustry:mellow_comb",
        &[
            ("forustry:honeydew", 1, 60),
            (WAX, 1, 20),
            ("minecraft:quartz", 1, 30),
        ],
    ),
    Centrifuge {
        input: "forustry:silky_propolis",
        time: 5,
        products: &[("forustry:silk_wisp", 1, 60), (PROPOLIS, 1, 10)],
    },
];

impl Centrifuge {
    pub fn find(item: &str) -> Option<&'static Self> {
        CENTRIFUGE.iter().find(|r| r.input == item)
    }
}

struct Press {
    inputs: &'static [(&'static str, usize)],
    fluid: (&'static str, u32),

    remnant: Option<(&'static str, u32, u32)>,
    time: i32,
}

const fn press(
    inputs: &'static [(&'static str, usize)],
    fluid: &'static str,
    mb: u32,
    remnant: Option<(&'static str, u32, u32)>,
) -> Press {
    Press {
        inputs,
        fluid: (fluid, mb),
        remnant,
        time: 10,
    }
}

const fn fruit(
    item: &'static [(&'static str, usize)],
    time: i32,
    fluid: &'static str,
    mb: u32,
    mulch: u32,
) -> Press {
    Press {
        time,
        ..press(item, fluid, mb, Some((MULCH, 1, mulch)))
    }
}

const PHOSPHOR: &str = "forustry:phosphor";
const LAVA: &str = "minecraft:lava";

const SQUEEZER: &[Press] = &[
    fruit(&[("minecraft:apple", 1)], 10, JUICE, 100, 10),
    fruit(&[("minecraft:carrot", 1)], 10, JUICE, 100, 10),
    press(&[("minecraft:wheat_seeds", 1)], SEED_OIL, 5, None),
    press(&[("minecraft:potato", 1)], SEED_OIL, 5, None),
    press(&[("minecraft:poisonous_potato", 1)], SEED_OIL, 5, None),
    press(
        &[(PHOSPHOR, 2), ("minecraft:cobblestone", 1)],
        LAVA,
        1600,
        None,
    ),
    press(&[(PHOSPHOR, 2), ("minecraft:sand", 1)], LAVA, 2000, None),
    press(
        &[(PHOSPHOR, 2), ("minecraft:red_sand", 1)],
        LAVA,
        2000,
        None,
    ),
    press(&[(PHOSPHOR, 2), (DIRT, 1)], LAVA, 1600, None),
    press(&[("minecraft:cactus", 1)], WATER, 500, None),
    press(
        &[("minecraft:snowball", 1), ("forustry:ice_shard", 4)],
        "forustry:fluid_ice",
        4000,
        None,
    ),
    press(&[(DROP, 1)], HONEY, 100, Some((PROPOLIS, 1, 5))),
    press(&[("forustry:honeydew", 1)], HONEY, 100, None),
    fruit(&[("forustry:fruit_cherry", 1)], 20, SEED_OIL, 25, 5),
    fruit(&[("forustry:fruit_walnut", 1)], 60, SEED_OIL, 90, 5),
    fruit(&[("forustry:fruit_chestnut", 1)], 70, SEED_OIL, 110, 2),
    fruit(&[("forustry:fruit_lemon", 1)], 10, JUICE, 200, 5),
    fruit(&[("forustry:fruit_plum", 1)], 10, JUICE, 50, 30),
    fruit(&[("forustry:fruit_papaya", 1)], 10, JUICE, 300, 5),
    fruit(&[("forustry:fruit_dates", 1)], 10, JUICE, 25, 10),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Squeeze {
    pub id: String,
    pub inputs: Vec<String>,
    pub fluid: FluidStack,
    pub remnant: Option<(String, u32, u32)>,
    pub time: i32,
}

impl Squeeze {
    pub fn uses(world: &dyn World, item: &str) -> bool {
        let part = |r: &Press| r.inputs.iter().any(|(want, _)| fits(world, want, item));
        SQUEEZER.iter().any(part) || Self::crushed(world, item).is_some()
    }

    fn crushed(world: &dyn World, item: &str) -> Option<Self> {
        let (left, chance) = if item.starts_with("forustry:can_") {
            (TIN, 5)
        } else if item.starts_with("forustry:wax_capsule_") {
            (WAX, 10)
        } else if item.starts_with("forustry:refractory_") {
            (REFRACTORY, 10)
        } else {
            return None;
        };
        let (fluid, _) = world.contents(item)?;
        Some(Self {
            id: item.to_string(),
            inputs: vec![item.to_string()],
            fluid,
            remnant: Some((product(left), 1, chance)),
            time: 10,
        })
    }

    pub fn find(world: &dyn World, slots: &[Option<ItemStack>]) -> Option<Self> {
        let held = || slots[..9].iter().flatten();
        if let Some(found) = held().find_map(|s| Self::crushed(world, &s.item_id)) {
            return Some(found);
        }
        let has = |(want, count): &(&str, usize)| {
            let of = held().filter(|s| fits(world, want, &s.item_id));
            of.map(|s| s.count as usize).sum::<usize>() >= *count
        };
        let found = SQUEEZER.iter().find(|r| r.inputs.iter().all(has))?;
        let each = |(want, count): &(&str, usize)| vec![want.to_string(); *count];
        Some(Self {
            id: format!("{:?}", found.inputs),
            inputs: found.inputs.iter().flat_map(each).collect(),
            fluid: FluidStack::new(found.fluid.0, found.fluid.1),
            remnant: found.remnant.map(|(id, n, c)| (id.to_string(), n, c)),
            time: found.time,
        })
    }
}

pub struct Still {
    pub cycles: i32,
    pub input: (&'static str, u32),
    pub output: (&'static str, u32),
}

const STILL: &[Still] = &[
    Still {
        cycles: 100,
        input: ("forustry:fluid_biomass", 10),
        output: ("forustry:fluid_ethanol", 3),
    },
    Still {
        cycles: 100,
        input: ("forustry:fluid_short_mead", 10),
        output: ("forustry:fluid_mead", 5),
    },
];

impl Still {
    pub fn find(fluid: &str) -> Option<&'static Self> {
        STILL.iter().find(|r| r.input.0 == fluid)
    }
}

pub fn fermentable(world: &dyn World, item: &str) -> Option<i32> {
    match item {
        "minecraft:cactus"
        | "minecraft:wheat"
        | "minecraft:sugar_cane"
        | "minecraft:brown_mushroom"
        | "minecraft:red_mushroom" => Some(50),
        "minecraft:potato" => Some(100),
        "forustry:sapling" => Some(250),
        "forustry:honeydew" => Some(500),
        _ => world.tagged(item, "minecraft:saplings").then_some(250),
    }
}

pub fn fermenter_fuel(item: &str) -> Option<(i32, i32)> {
    match item {
        "forustry:fertilizer_compound" => Some((56, 200)),
        "forustry:fertilizer_bio" | "forustry:mulch" => Some((48, 250)),
        _ => None,
    }
}

pub struct Aging {
    pub stage: i32,
    pub time: i32,
    pub product: &'static str,
}

pub fn aging(item: &str) -> Option<Aging> {
    let (stage, time, product) = match item {
        "minecraft:wheat" => (0, 300, "forustry:mouldy_wheat"),
        "forustry:mouldy_wheat" => (1, 600, "forustry:decaying_wheat"),
        "forustry:decaying_wheat" => (2, 900, MULCH),
        _ => return None,
    };
    Some(Aging {
        stage,
        time,
        product,
    })
}

pub fn moistened(item: &str) -> Option<(&'static str, i32)> {
    match item {
        "minecraft:wheat_seeds" => Some(("minecraft:mycelium", 5000)),
        "minecraft:cobblestone" => Some(("minecraft:mossy_cobblestone", 20_000)),
        "minecraft:stone_bricks" => Some(("minecraft:mossy_stone_bricks", 20_000)),
        _ => None,
    }
}

pub fn smelting(_: &dyn World, item: &str) -> Option<(u32, i32)> {
    match item {
        "minecraft:glass" => Some((1000, 1000)),
        "minecraft:glass_pane" => Some((375, 1000)),
        "minecraft:sand" | "minecraft:red_sand" => Some((1000, 3000)),
        "minecraft:sandstone" | "minecraft:chiseled_sandstone" | "minecraft:cut_sandstone" => {
            Some((4000, 4800))
        }
        _ => None,
    }
}

pub struct Fabrication {
    pub glass: u32,
    pub product: String,
    pub count: u32,
    cells: Vec<String>,
}

const TUBE: &[&str] = &[" X ", "#X#", "XXX"];

const TUBES: [(&str, &str, &str); 13] = [
    ("copper", COPPER, RED),
    ("tin", TIN, RED),
    ("bronze", BRONZE, RED),
    ("iron", IRON, RED),
    ("gold", GOLD, RED),
    ("diamond", DIAMOND, RED),
    ("emerald", "#c:gems/emerald", RED),
    ("apatite", "forustry:apatite", RED),
    ("lapis", "minecraft:lapis_lazuli", RED),
    ("obsidian", "minecraft:obsidian", RED),
    ("blaze", "minecraft:blaze_powder", RED),
    ("ender", "minecraft:end_stone", "minecraft:ender_pearl"),
    ("rubber", "inrustrialcraft_2:rubber", RED),
];
const COLOURS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];
const ANY_PROPOLIS: [&str; 4] = [
    "forustry:propolis",
    "forustry:sticky_propolis",
    "forustry:pulsating_propolis",
    "forustry:silky_propolis",
];

impl Fabrication {
    pub fn wants(&self) -> Vec<&str> {
        self.cells.iter().map(String::as_str).collect()
    }

    fn new(glass: u32, product: &str, count: u32, cells: Vec<String>) -> Option<Self> {
        Some(Self {
            glass,
            product: product.to_string(),
            count,
            cells,
        })
    }

    pub fn find(world: &dyn World, grid: &[String], plan: &str) -> Option<Self> {
        let set: Vec<&str> = grid
            .iter()
            .map(String::as_str)
            .filter(|c| !c.is_empty())
            .collect();
        if set.is_empty() {
            return None;
        }
        for (name, x, dust) in TUBES {
            let key = [('X', x), ('#', dust)];
            if shaped(world, TUBE, &key, grid) {
                let cells = vec![x, dust, x, dust, x, x, x];
                return Self::new(
                    500,
                    &format!("forustry:electron_tube_{name}"),
                    4,
                    cells.into_iter().map(String::from).collect(),
                );
            }
        }

        if plan == PLAN {
            let bottom = grid.iter().rposition(|c| !c.is_empty())?;
            let resin = grid[bottom].as_str();
            let own = |n: usize| set.len() == n && ANY_PROPOLIS.contains(&resin);
            if own(1) {
                return Self::new(4000, "minecraft:glass", 4, vec![resin.to_string()]);
            }
            if own(2) && bottom >= 3 {
                let dye = grid[bottom - 3].as_str();
                let colour = COLOURS
                    .iter()
                    .find(|c| world.tagged(dye, &format!("c:dyes/{c}")))?;
                return Self::new(
                    4000,
                    &format!("minecraft:{colour}_stained_glass"),
                    4,
                    vec![dye.to_string(), resin.to_string()],
                );
            }
        }
        Self::fireproof(world, grid, &set)
    }

    fn fireproof(world: &dyn World, grid: &[String], set: &[&str]) -> Option<Self> {
        let wood = set
            .iter()
            .find(|c| c.starts_with("forustry:") && **c != REFRACTORY)?;
        let (rows, count): (&[&str], u32) = if wood.ends_with("_log") {
            (&[" # ", "#X#", " # "], 1)
        } else if wood.ends_with("_planks") {
            (&["X#X", "#X#", "X#X"], 5)
        } else {
            return None;
        };
        let key = [('X', *wood), ('#', REFRACTORY)];
        if !shaped(world, rows, &key, grid) {
            return None;
        }
        Self::new(
            500,
            &format!("{wood}_fireproof"),
            count,
            set.iter().map(|c| c.to_string()).collect(),
        )
    }
}

const PLAN: &str = "forustry:wax_cast";

pub fn is_plan(item: &str) -> bool {
    item == PLAN
}

pub struct Substrate {
    pub speed: f32,
    pub duration: i32,

    pub reverse: bool,
}

pub fn substrate(item: &str) -> Option<Substrate> {
    match item {
        "forustry:iodine_capsule" => Some(Substrate {
            speed: 0.01,
            duration: 10_000,
            reverse: false,
        }),
        "forustry:dissipation_charge" => Some(Substrate {
            speed: 0.075,
            duration: 0,
            reverse: true,
        }),
        _ => None,
    }
}

pub fn viscosity(fluid: &str) -> f32 {
    match fluid {
        "forustry:fluid_biomass" => 6560.0,
        "forustry:fluid_glass" => 10_000.0,
        "forustry:fluid_honey" => 73_600.0,
        "forustry:fluid_seed_oil" => 5000.0,
        "forustry:fluid_mead" | "forustry:fluid_short_mead" => 1200.0,
        "minecraft:lava" => 6000.0,
        "minecraft:milk" => 3000.0,
        _ => 1000.0,
    }
}

pub const FLUIDS: [(&str, &str); 12] = [
    (WATER, "water"),
    (LAVA, "lava"),
    ("forustry:fluid_ethanol", "ethanol"),
    ("forustry:fluid_biomass", "biomass"),
    (HONEY, "honey"),
    ("forustry:fluid_ice", "ice"),
    (JUICE, "juice"),
    (SEED_OIL, "seed_oil"),
    ("forustry:fluid_mead", "mead"),
    ("forustry:fluid_short_mead", "short_mead"),
    ("forustry:fluid_glass", "glass"),
    (MILK, "milk"),
];
const MILK: &str = "forustry:fluid_milk";

pub const EMPTY: [&str; 4] = [
    "minecraft:bucket",
    "forustry:can_empty",
    "forustry:wax_capsule_empty",
    "forustry:refractory_empty",
];

pub fn filled(empty: &str, fluid: &str) -> Option<String> {
    let (_, name) = FLUIDS.iter().find(|(id, _)| *id == fluid)?;
    let kind = match empty {
        "minecraft:bucket" if fluid.starts_with("minecraft:") || fluid == MILK => {
            return Some(format!("minecraft:{name}_bucket"));
        }
        "minecraft:bucket" => "bucket",
        "forustry:can_empty" => "can",
        "forustry:wax_capsule_empty" => "wax_capsule",
        "forustry:refractory_empty" => "refractory",
        _ => return None,
    };
    Some(format!("forustry:{kind}_{name}"))
}

pub fn contents(item: &str) -> Option<(FluidStack, Option<String>)> {
    let bucket = Some("minecraft:bucket".to_string());
    let of = |name: &str| FLUIDS.iter().find(|(_, n)| *n == name).map(|(id, _)| *id);
    if let Some(name) = item
        .strip_prefix("minecraft:")
        .and_then(|n| n.strip_suffix("_bucket"))
    {
        let fluid = of(name).filter(|id| id.starts_with("minecraft:") || *id == MILK)?;
        return Some((FluidStack::new(fluid, 1000), bucket));
    }
    let own = item.strip_prefix("forustry:")?;
    let (name, rest) = match own.strip_prefix("bucket_") {
        Some(name) => (name, bucket),
        None => {
            let name = own
                .strip_prefix("can_")
                .or_else(|| own.strip_prefix("wax_capsule_"))
                .or_else(|| own.strip_prefix("refractory_"))?;
            (name, None)
        }
    };
    Some((FluidStack::new(of(name)?, 1000), rest))
}
