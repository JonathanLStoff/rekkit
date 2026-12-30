use std::collections::BTreeMap;

use serde::Deserialize;

use crate::demon::road::{CELL, DIRS};
use crate::demon::village::Placement;
use crate::world::{Pos, View};

const MAX_BOX: i64 = 32_768;

const DOOR_REACH: i32 = 128;

pub(super) const HOUSE_TYPE: i32 = 0;
pub(super) const PORTAL_TYPE: i32 = 1;

pub(super) const OPPOSITE: [usize; 4] = [1, 0, 3, 2];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schematic {
    #[serde(default)]
    pub door_x: i32,
    #[serde(default)]
    pub door_y: i32,
    #[serde(default)]
    pub door_z: i32,
    #[serde(default)]
    pub building_tier: i32,
    #[serde(default)]
    pub building_type: i32,
    pub block_list: Vec<BlockSet>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlockSet {
    pub blockid: String,
    #[serde(default)]
    pub metadata: Vec<i32>,
    pub positions: Vec<Offset>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offset {
    pub x_coord: i32,
    pub y_coord: i32,
    pub z_coord: i32,
}

pub(super) fn turn(dir: usize, x: i32, z: i32) -> (i32, i32) {
    match dir {
        1 => (-x, -z),
        2 => (z, -x),
        3 => (-z, x),
        _ => (x, z),
    }
}

pub(super) fn grid_of(offset: i32) -> i32 {
    (offset + CELL / 2).div_euclid(CELL)
}

impl Schematic {
    pub fn fits(&self) -> bool {
        let mut low = [0_i64; 3];
        let mut high = [0_i64; 3];
        let mut any = false;
        for p in self.block_list.iter().flat_map(|set| &set.positions) {
            any = true;
            for (axis, at) in [p.x_coord, p.y_coord, p.z_coord].into_iter().enumerate() {
                low[axis] = low[axis].min(i64::from(at));
                high[axis] = high[axis].max(i64::from(at));
            }
        }
        let sides = [0, 1, 2].map(|axis| high[axis] - low[axis] + 1);
        let door = [self.door_x, self.door_y, self.door_z];
        any && sides.iter().all(|&side| side <= MAX_BOX)
            && sides.iter().product::<i64>() <= MAX_BOX
            && door
                .iter()
                .all(|at| (-DOOR_REACH..=DOOR_REACH).contains(at))
    }

    pub fn footprint(&self, dir: usize, x: i32, z: i32) -> Vec<(i32, i32)> {
        let mut cells: Vec<(i32, i32)> = self
            .block_list
            .iter()
            .flat_map(|set| &set.positions)
            .map(|p| {
                let (dx, dz) = turn(dir, p.x_coord, p.z_coord);
                (x + grid_of(dx), z + grid_of(dz))
            })
            .collect();
        cells.sort_unstable();
        cells.dedup();
        cells
    }

    pub fn build(&self, view: &dyn View, keep: Pos, dir: usize, at: Pos) -> Option<Vec<Placement>> {
        let mut blocks: BTreeMap<Pos, String> = BTreeMap::new();
        for set in &self.block_list {
            let meta = set.metadata.get(dir).copied().unwrap_or(0);
            let state =
                block_state(&set.blockid, meta).unwrap_or_else(|| turned(&set.blockid, dir));
            for p in &set.positions {
                let (dx, dz) = turn(dir, p.x_coord, p.z_coord);
                blocks.insert([at[0] + dx, at[1] + p.y_coord, at[2] + dz], state.clone());
            }
        }

        let uppers: Vec<(Pos, String)> = blocks
            .iter()
            .filter(|(_, state)| state.contains("half=upper") && !state.contains("facing="))
            .filter_map(|(pos, state)| {
                let lower = blocks.get(&[pos[0], pos[1] - 1, pos[2]])?;
                let facing = lower.split_once("facing=")?.1.split(',').next()?;
                Some((*pos, state.replace(']', &format!(",facing={facing}]"))))
            })
            .collect();
        blocks.extend(uppers);
        let low = blocks.keys().map(|p| p[1]).min()?;
        let high = blocks.keys().map(|p| p[1]).max()?;
        let mut columns: Vec<(i32, i32)> = blocks.keys().map(|p| (p[0], p[2])).collect();
        columns.sort_unstable();
        columns.dedup();
        let mut out = Vec::new();
        for y in low..=high {
            for &(x, z) in &columns {
                let pos = [x, y, z];
                let cell = view.block(pos)?;
                let id: &str = &cell.id;
                if !blocks.contains_key(&pos) && !id.ends_with("air") && pos != keep {
                    out.push(Placement {
                        pos,
                        state: "minecraft:air".to_string(),
                    });
                }
            }
        }
        blocks.remove(&keep);
        let mut blocks: Vec<Placement> = blocks
            .into_iter()
            .map(|(pos, state)| Placement { pos, state })
            .collect();

        blocks.sort_by_key(|p| (needs_support(&p.state), p.pos[1]));
        out.extend(blocks);
        Some(out)
    }
}

fn turned(state: &str, dir: usize) -> String {
    const NAMES: [&str; 4] = ["north", "south", "west", "east"];
    let side = |name: &str| {
        let from = NAMES.iter().position(|&n| n == name)?;
        let (x, z) = turn(dir, DIRS[from].0, DIRS[from].1);
        DIRS.iter().position(|&d| d == (x, z)).map(|to| NAMES[to])
    };
    let Some((id, properties)) = state.strip_suffix(']').and_then(|s| s.split_once('[')) else {
        return state.to_string();
    };
    let properties: Vec<String> = properties
        .split(',')
        .map(|property| {
            let (key, value) = property.split_once('=').unwrap_or((property, ""));

            let value = match (key, value) {
                ("axis", "x") if dir > 1 => "z",
                ("axis", "z") if dir > 1 => "x",
                _ => side(value).unwrap_or(value),
            };
            format!("{}={value}", side(key).unwrap_or(key))
        })
        .collect();
    format!("{id}[{}]", properties.join(","))
}

fn needs_support(state: &str) -> bool {
    [
        "torch",
        "ladder",
        "door",
        "redstone_wire",
        "stem",
        "fire",
        "water",
        "lava",
    ]
    .iter()
    .any(|name| state.contains(name))
}

fn chest_facing(meta: i32) -> &'static str {
    match meta {
        3 => "south",
        4 => "west",
        5 => "east",
        _ => "north",
    }
}

pub fn block_state(id: &str, meta: i32) -> Option<String> {
    let pick = |list: &[&str], i: i32| list[i.rem_euclid(list.len() as i32) as usize].to_string();
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    let state = match name {
        "AWWayofTime:blockDemonChest" => {
            let facing = chest_facing(meta);
            return Some(format!("blood_magic:demon_chest[facing={facing}]"));
        }
        "AWWayofTime:AlchemicalWizardrybloodRune" => return Some("blood_magic:blood_rune".into()),
        "anvil" => {
            let kind = pick(
                &["anvil", "chipped_anvil", "damaged_anvil"],
                (meta >> 2).min(2),
            );
            let facing = if meta & 1 == 0 { "south" } else { "east" };
            format!("{kind}[facing={facing}]")
        }
        "chest" | "ladder" => {
            format!("{name}[facing={}]", chest_facing(meta))
        }
        "torch" | "redstone_torch" => match meta {
            1..=4 => {
                let facing = pick(&["east", "west", "south", "north"], meta - 1);
                format!("{}wall_torch[facing={facing}]", name.strip_suffix("torch")?)
            }
            _ => name.to_string(),
        },
        "stone_stairs" | "stone_brick_stairs" | "nether_brick_stairs" => {
            let kind = if name == "stone_stairs" {
                "cobblestone_stairs"
            } else {
                name
            };
            let facing = pick(&["east", "west", "south", "north"], meta & 3);
            let half = if meta & 4 == 0 { "bottom" } else { "top" };
            format!("{kind}[facing={facing},half={half}]")
        }
        "stone_slab" | "double_stone_slab" => {
            let kind = pick(
                &[
                    "smooth_stone_slab",
                    "sandstone_slab",
                    "petrified_oak_slab",
                    "cobblestone_slab",
                    "brick_slab",
                    "stone_brick_slab",
                    "nether_brick_slab",
                    "quartz_slab",
                ],
                meta & 7,
            );
            let half = match (name, meta & 8) {
                ("double_stone_slab", _) => "double",
                (_, 0) => "bottom",
                _ => "top",
            };
            format!("{kind}[type={half}]")
        }
        "wooden_door" if meta & 8 != 0 => {
            let hinge = if meta & 1 == 0 { "left" } else { "right" };
            format!("oak_door[half=upper,hinge={hinge}]")
        }
        "wooden_door" => {
            let facing = pick(&["east", "south", "west", "north"], meta & 3);
            format!(
                "oak_door[facing={facing},half=lower,open={}]",
                meta & 4 != 0
            )
        }
        "trapdoor" => {
            let facing = pick(&["north", "south", "west", "east"], meta & 3);
            let half = if meta & 8 == 0 { "bottom" } else { "top" };
            format!(
                "oak_trapdoor[facing={facing},half={half},open={}]",
                meta & 4 != 0
            )
        }
        "stonebrick" => pick(
            &[
                "stone_bricks",
                "mossy_stone_bricks",
                "cracked_stone_bricks",
                "chiseled_stone_bricks",
            ],
            meta,
        ),
        "stained_glass" => {
            let colour = pick(
                &[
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
                ],
                meta,
            );
            format!("{colour}_stained_glass")
        }
        "cobblestone_wall" if meta == 1 => "mossy_cobblestone_wall".into(),
        "dirt" if meta == 1 => "coarse_dirt".into(),
        "grass" => "grass_block".into(),
        "nether_brick" => "nether_bricks".into(),
        "farmland" => format!("farmland[moisture={}]", meta.clamp(0, 7)),
        "melon_stem" | "pumpkin_stem" => format!("{name}[age={}]", meta.clamp(0, 7)),
        "cobblestone" | "cobblestone_wall" | "dirt" | "fire" | "glass" | "glowstone"
        | "gold_block" | "gravel" | "iron_bars" | "mossy_cobblestone" | "netherrack"
        | "redstone_wire" => name.to_string(),
        "lava" | "water" => format!("{name}[level={}]", meta.clamp(0, 15)),
        _ => return None,
    };
    Some(format!("minecraft:{state}"))
}
