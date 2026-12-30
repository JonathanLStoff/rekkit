use super::{Ctx, Ritual, Rune};
use crate::world::{Act, Pos};

const PLINTH: &str = "blood_magic:arcane_plinth";

const WALLS: [&str; 2] = [
    "blood_magic:bloodstone_brick",
    "blood_magic:large_bloodstone_brick",
];

const RANGE: i32 = 10;

const WOOL: [&str; 16] = [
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

const BIOMES: [(&str, f32, f32); 40] = [
    ("minecraft:ocean", 0.5, 0.5),
    ("minecraft:plains", 0.8, 0.4),
    ("minecraft:desert", 2.0, 0.0),
    ("minecraft:windswept_hills", 0.2, 0.3),
    ("minecraft:forest", 0.7, 0.8),
    ("minecraft:taiga", 0.25, 0.8),
    ("minecraft:swamp", 0.8, 0.9),
    ("minecraft:river", 0.5, 0.5),
    ("minecraft:nether_wastes", 2.0, 0.0),
    ("minecraft:the_end", 0.5, 0.5),
    ("minecraft:frozen_ocean", 0.0, 0.5),
    ("minecraft:frozen_river", 0.0, 0.5),
    ("minecraft:snowy_plains", 0.0, 0.5),
    ("minecraft:snowy_plains", 0.0, 0.5),
    ("minecraft:mushroom_fields", 0.9, 1.0),
    ("minecraft:mushroom_fields", 0.9, 1.0),
    ("minecraft:beach", 0.8, 0.4),
    ("minecraft:desert", 2.0, 0.0),
    ("minecraft:forest", 0.7, 0.8),
    ("minecraft:taiga", 0.25, 0.8),
    ("minecraft:windswept_hills", 0.2, 0.3),
    ("minecraft:jungle", 0.95, 0.9),
    ("minecraft:jungle", 0.95, 0.9),
    ("minecraft:sparse_jungle", 0.95, 0.8),
    ("minecraft:deep_ocean", 0.5, 0.5),
    ("minecraft:stony_shore", 0.2, 0.3),
    ("minecraft:snowy_beach", 0.05, 0.3),
    ("minecraft:birch_forest", 0.6, 0.6),
    ("minecraft:birch_forest", 0.6, 0.6),
    ("minecraft:dark_forest", 0.7, 0.8),
    ("minecraft:snowy_taiga", -0.5, 0.4),
    ("minecraft:snowy_taiga", -0.5, 0.4),
    ("minecraft:old_growth_pine_taiga", 0.3, 0.8),
    ("minecraft:old_growth_pine_taiga", 0.3, 0.8),
    ("minecraft:windswept_forest", 0.2, 0.3),
    ("minecraft:savanna", 1.2, 0.0),
    ("minecraft:savanna_plateau", 1.0, 0.0),
    ("minecraft:badlands", 2.0, 0.0),
    ("minecraft:wooded_badlands", 2.0, 0.0),
    ("minecraft:badlands", 2.0, 0.0),
];

const LAYOUT: &[Rune] = runes![
    (1, 0, -2, Air),
    (1, 0, -3, Air),
    (2, 0, -1, Air),
    (3, 0, -1, Air),
    (1, 0, 2, Air),
    (1, 0, 3, Air),
    (2, 0, 1, Air),
    (3, 0, 1, Air),
    (-1, 0, -2, Air),
    (-1, 0, -3, Air),
    (-2, 0, -1, Air),
    (-3, 0, -1, Air),
    (-1, 0, 2, Air),
    (-1, 0, 3, Air),
    (-2, 0, 1, Air),
    (-3, 0, 1, Air),
    (3, 0, -3, Earth),
    (3, 0, -4, Earth),
    (4, 0, -3, Earth),
    (4, 0, -5, Fire),
    (5, 0, -4, Fire),
    (3, 0, 3, Earth),
    (3, 0, 4, Earth),
    (4, 0, 3, Earth),
    (4, 0, 5, Fire),
    (5, 0, 4, Fire),
    (-3, 0, 3, Earth),
    (-3, 0, 4, Earth),
    (-4, 0, 3, Earth),
    (-4, 0, 5, Fire),
    (-5, 0, 4, Fire),
    (-3, 0, -3, Earth),
    (-3, 0, -4, Earth),
    (-4, 0, -3, Earth),
    (-4, 0, -5, Fire),
    (-5, 0, -4, Fire),
    (0, 0, -5, Water),
    (-1, 0, -6, Water),
    (1, 0, -6, Water),
    (-1, 0, -8, Blank),
    (0, 0, -8, Blank),
    (1, 0, -8, Blank),
    (-1, 0, -10, Dusk),
    (0, 0, -10, Dusk),
    (1, 0, -10, Dusk),
    (0, 0, 5, Water),
    (-1, 0, 6, Water),
    (1, 0, 6, Water),
    (-1, 0, 8, Blank),
    (0, 0, 8, Blank),
    (1, 0, 8, Blank),
    (-1, 0, 10, Dusk),
    (0, 0, 10, Dusk),
    (1, 0, 10, Dusk),
    (-5, 0, 0, Water),
    (-6, 0, -1, Water),
    (-6, 0, 1, Water),
    (-8, 0, -1, Blank),
    (-8, 0, 0, Blank),
    (-8, 0, 1, Blank),
    (-10, 0, -1, Dusk),
    (-10, 0, 0, Dusk),
    (-10, 0, 1, Dusk),
    (5, 0, 0, Water),
    (6, 0, -1, Water),
    (6, 0, 1, Water),
    (8, 0, -1, Blank),
    (8, 0, 0, Blank),
    (8, 0, 1, Blank),
    (10, 0, -1, Dusk),
    (10, 0, 0, Dusk),
    (10, 0, 1, Dusk),
    (6, 0, -6, Air),
    (6, 0, -7, Air),
    (7, 0, -6, Air),
    (7, 0, -5, Earth),
    (5, 0, -7, Earth),
    (8, 0, -5, Dusk),
    (8, 0, -4, Earth),
    (9, 0, -4, Earth),
    (5, 0, -8, Dusk),
    (4, 0, -8, Earth),
    (4, 0, -9, Earth),
    (-6, 0, 6, Air),
    (-6, 0, 7, Air),
    (-7, 0, 6, Air),
    (-7, 0, 5, Earth),
    (-5, 0, 7, Earth),
    (-8, 0, 5, Dusk),
    (-8, 0, 4, Earth),
    (-9, 0, 4, Earth),
    (-5, 0, 8, Dusk),
    (-4, 0, 8, Earth),
    (-4, 0, 9, Earth),
    (6, 0, 6, Fire),
    (6, 0, 7, Fire),
    (7, 0, 6, Fire),
    (7, 0, 5, Water),
    (5, 0, 7, Water),
    (8, 0, 5, Dusk),
    (8, 0, 4, Water),
    (9, 0, 4, Water),
    (5, 0, 8, Dusk),
    (4, 0, 8, Water),
    (4, 0, 9, Water),
    (-6, 0, -6, Fire),
    (-6, 0, -7, Fire),
    (-7, 0, -6, Fire),
    (-7, 0, -5, Water),
    (-5, 0, -7, Water),
    (-8, 0, -5, Dusk),
    (-8, 0, -4, Water),
    (-9, 0, -4, Water),
    (-5, 0, -8, Dusk),
    (-4, 0, -8, Water),
    (-4, 0, -9, Water),
];

pub struct Gaia;

impl Ritual for Gaia {
    fn id(&self) -> &'static str {
        "ritual_gaia"
    }

    fn layout(&self) -> &'static [Rune] {
        LAYOUT
    }

    fn activation_cost(&self) -> i32 {
        1_000_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn initial_cooldown(&self) -> i32 {
        200
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, y, z] = ctx.pos;
        if ctx.stone.cooldown > 0 {
            ctx.stone.cooldown -= 1;
            if ctx.world.view.random() < 1.0 / 15.0 {
                let dx = (ctx.world.view.random() * 3.0) as i32 - 1;
                let dz = (ctx.world.view.random() * 3.0) as i32 - 1;
                let at = [x + dx, y + 1, z + dz].map(f64::from);
                ctx.world.act(Act::Lightning { at });
            }
            return;
        }
        if ctx.essence() < self.refresh_cost() {
            ctx.world.act(Act::OwnerEffect {
                owner: ctx.owner,
                id: "minecraft:nausea",
                ticks: 80,
                amplifier: 0,
            });
            return;
        }

        let Some(area) = enclosed(ctx, ctx.pos) else {
            return;
        };
        let (mut temperature, mut humidity, mut skip) = (0.5_f32, 0.5_f32, 0_u32);
        for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))) {
            let at = [x + i, y, z + j];
            if (i, j) == (0, 0) || ctx.world.view.block(at).is_none_or(|c| c.id != PLINTH) {
                continue;
            }
            let Some(stack) = ctx
                .world
                .view
                .inventory(at)
                .and_then(|slots| slots.into_iter().next().flatten())
            else {
                continue;
            };
            let Some((t, h, s)) = climate(&stack.item_id) else {
                continue;
            };
            temperature += t;
            humidity += h;
            skip += s;
            ctx.world.act(Act::TakeItem {
                pos: at,
                slot: 0,
                count: stack.count,
            });
            ctx.world.act(Act::Lightning {
                at: [x + i, y + 1, z + j].map(f64::from),
            });
        }
        let biome = pick(temperature, humidity, skip);

        let mut cells: Vec<[i32; 2]> = area.iter().map(|p| [p[0] >> 2, p[2] >> 2]).collect();
        cells.sort_unstable();
        cells.dedup();
        let (bottom, top) = ctx.world.view.height();
        for [cx, cz] in cells {
            ctx.world.act(Act::FillBiome {
                min: [cx * 4, bottom, cz * 4],
                max: [cx * 4 + 4, top, cz * 4 + 4],
                biome,
            });
        }
        ctx.syphon(self.refresh_cost());
        ctx.stone.active = false;
    }
}

fn enclosed(ctx: &Ctx<'_, '_>, stone: Pos) -> Option<Vec<Pos>> {
    let [x, y, z] = stone;
    let mut seen = vec![[x, y + 1, z]];
    let mut next = 0;
    while let Some(&[cx, cy, cz]) = seen.get(next) {
        next += 1;
        for [nx, nz] in [[cx - 1, cz], [cx + 1, cz], [cx, cz - 1], [cx, cz + 1]] {
            let at = [nx, cy, nz];
            if (nx - x).abs() > RANGE || (nz - z).abs() > RANGE || seen.contains(&at) {
                continue;
            }
            if !WALLS.contains(&ctx.world.view.block(at)?.id.as_str()) {
                seen.push(at);
            }
        }
    }
    Some(seen)
}

fn climate(item: &str) -> Option<(f32, f32, u32)> {
    let name = item.strip_prefix("minecraft:")?;
    if let Some(colour) = name.strip_suffix("_wool") {
        let meta = WOOL.iter().position(|w| *w == colour)?;
        return Some((0.0, 0.0, meta as u32 + 1));
    }
    let (temperature, humidity) = match name {
        "sand" | "red_sand" => (0.0, -0.1),
        "lapis_block" => (0.0, 0.4),
        "sandstone" | "chiseled_sandstone" | "cut_sandstone" => (0.0, -0.2),
        "netherrack" => (0.0, -0.4),
        "coal_block" => (0.2, 0.0),
        "ice" => (-0.4, 0.0),
        "snow_block" => (-0.2, 0.0),
        "lapis_lazuli" => (0.0, 0.1),
        "lava_bucket" => (0.4, 0.0),
        "water_bucket" => (0.0, 0.2),
        "coal" | "charcoal" => (0.1, 0.0),
        "snowball" => (-0.1, 0.0),
        _ => return None,
    };
    Some((temperature, humidity, 0))
}

fn pick(temperature: f32, humidity: f32, skip: u32) -> &'static str {
    let (temperature, humidity) = (temperature.clamp(0.0, 2.0), humidity.clamp(0.0, 2.0));
    let matches: Vec<&str> = BIOMES
        .iter()
        .filter(|(_, t, h)| (h - humidity).abs() < 0.1 && (temperature - t).abs() < 0.1)
        .map(|(name, ..)| *name)
        .collect();
    let skip = skip as usize;
    let found = matches
        .get(skip)
        .or_else(|| matches.last().filter(|_| skip == matches.len()));
    found.copied().unwrap_or("minecraft:plains")
}
