use std::collections::BTreeMap;

use crate::config::Config;
use crate::demon::village::Placement;
use crate::world::{Cell, Pos, View};

pub const CELL: i32 = 5;

const CLEARANCE: i32 = 10;

const RADIUS: i32 = 1;

const LONGEST: i32 = 5;

const MAX_CELLS: usize = 4096;

pub const DIRS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

const TRIED: [usize; 4] = [3, 2, 1, 0];

pub const PORTAL: i32 = 1;
pub const ROAD: i32 = 3;
pub const CROSSROAD: i32 = 4;
pub const HOUSE: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plot {
    pub x: i32,
    pub z: i32,
    pub kind: i32,

    pub y: i32,
}

impl Plot {
    fn is_road(&self) -> bool {
        self.kind == ROAD || self.kind == CROSSROAD
    }

    pub fn centre(&self, portal: Pos) -> Pos {
        [portal[0] + self.x * CELL, self.y, portal[2] + self.z * CELL]
    }
}

#[derive(Debug, Clone, Default)]
pub struct Grid(BTreeMap<(i32, i32), Plot>);

impl Grid {
    pub fn plot(&self, x: i32, z: i32) -> Option<Plot> {
        self.0.get(&(x, z)).copied()
    }

    pub fn is_road(&self, x: i32, z: i32) -> bool {
        self.plot(x, z).is_some_and(|p| p.is_road())
    }

    pub fn free(&self, x: i32, z: i32, config: &Config) -> bool {
        let limit = config.demon_grid_space_limit;
        (-limit..=limit).contains(&x)
            && (-limit..=limit).contains(&z)
            && self.0.len() < MAX_CELLS
            && !self.0.contains_key(&(x, z))
    }

    pub fn mark(&mut self, x: i32, z: i32, kind: i32, y: i32) {
        self.0.insert((x, z), Plot { x, z, kind, y });
    }

    pub fn to_ints(&self) -> Vec<i32> {
        self.0
            .values()
            .flat_map(|p| [p.x, p.z, p.kind, p.y])
            .collect()
    }

    pub fn from_ints(ints: &[i32]) -> Self {
        let mut grid = Self::default();
        for &[x, z, kind, y] in ints.as_chunks::<4>().0 {
            grid.mark(x, z, kind, y);
        }
        grid
    }

    pub fn road_from(&self, view: &mut dyn View, dir: usize) -> Option<Plot> {
        let mut roads: Vec<Plot> = self.0.values().filter(|p| p.is_road()).copied().collect();
        roads.sort_by_key(|p| match dir {
            0 => (p.z, p.x),
            1 => (-p.z, p.x),
            2 => (p.x, p.z),
            _ => (-p.x, p.z),
        });
        let xs = self.0.values().map(|p| p.x);
        let zs = self.0.values().map(|p| p.z);
        let span = xs.clone().max()? - xs.min()? + zs.clone().max()? - zs.min()?;
        roads.get(below(view, span) as usize).copied()
    }

    fn length(&self, config: &Config, x: i32, z: i32, (dx, dz): (i32, i32)) -> i32 {
        for i in 1..=LONGEST {
            let (cx, cz) = (x + i * dx, z + i * dz);
            if self.is_road(cx, cz) {
                return i;
            }
            if !self.free(cx, cz, config)
                || self.is_road(cx + dz, cz + dx)
                || self.is_road(cx - dz, cz - dx)
            {
                return i - 1;
            }
        }
        LONGEST
    }

    pub fn random_road(
        &mut self,
        view: &mut dyn View,
        works: Works<'_>,
        out: &mut impl Extend<Placement>,
    ) -> i32 {
        let side = below(view, 4) as usize;
        let Some(from) = self.road_from(view, side) else {
            return 0;
        };
        let mut best = (0, None);
        for dir in TRIED.map(|i| DIRS[i]) {
            if !self.free(from.x + dir.0, from.z + dir.1, works.config) {
                continue;
            }
            let length = self.length(works.config, from.x, from.z, dir);
            if length > best.0 || (length > 0 && length == best.0 && view.random() < 0.5) {
                best = (length, Some(dir));
            }
        }
        let (length, Some(dir)) = best else {
            return 0;
        };
        self.mark(from.x, from.z, CROSSROAD, from.y);
        let mut at = from;
        for _ in 0..length {
            let (y, whole) =
                works.full_path(view, at.centre(works.portal), dir, CELL + RADIUS, out);
            if !whole {
                break;
            }
            at = Plot {
                x: at.x + dir.0,
                z: at.z + dir.1,
                kind: ROAD,
                y,
            };
            if !self.is_road(at.x, at.z) {
                self.mark(at.x, at.z, ROAD, y);
            }
        }
        length
    }
}

pub(super) fn below(view: &mut dyn View, n: i32) -> i32 {
    ((view.random() * f64::from(n)) as i32).clamp(0, (n - 1).max(0))
}

fn is_flower(id: &str) -> bool {
    [
        "dandelion",
        "poppy",
        "tulip",
        "_bluet",
        "daisy",
        "orchid",
        "allium",
        "cornflower",
        "lily_of_the_valley",
        "wither_rose",
        "sunflower",
        "lilac",
        "rose_bush",
        "peony",
    ]
    .iter()
    .any(|flower| id.ends_with(flower))
}

fn fits(view: &dyn View, [x, y, z]: Pos) -> bool {
    let Some(block) = view.block([x, y, z]) else {
        return false;
    };
    let id: &str = &block.id;
    block.fluid
        || (!block.replaceable
            && !id.ends_with("_leaves")
            && !id.contains("vine")
            && id != "blood_magic:demon_portal"
            && view
                .block([x, y + 1, z])
                .is_some_and(|above: Cell| above.replaceable || is_flower(&above.id)))
}

fn surface(view: &dyn View, config: &Config, [x, y, z]: Pos) -> Option<(i32, bool)> {
    for offset in 0..=CLEARANCE {
        if fits(view, [x, y + offset, z]) {
            return Some((y + offset, false));
        }
        if config.can_road_go_down && fits(view, [x, y - offset, z]) {
            return Some((y - offset, false));
        }
    }
    view.block([x, y, z])?;
    if config.create_bridge_in_air_if_obstructed {
        Some((y, false))
    } else {
        config.tunnel_if_obstructed.then_some((y, true))
    }
}

#[derive(Clone, Copy)]
pub struct Works<'a> {
    pub config: &'a Config,
    pub tier: i32,
    pub portal: Pos,
}

impl Works<'_> {
    pub fn full_path(
        &self,
        view: &mut dyn View,
        start: Pos,
        (dx, dz): (i32, i32),
        length: i32,
        out: &mut impl Extend<Placement>,
    ) -> (i32, bool) {
        let mut end = start[1];
        for step in -RADIUS..length {
            let column = [start[0] + step * dx, end, start[2] + step * dz];
            match surface(view, self.config, column) {
                Some((y, _)) => end = y,
                None => break,
            }
        }
        let mut whole = false;
        for lane in -RADIUS..=RADIUS {
            let mut y = start[1];
            whole |= (-RADIUS..=length).all(|step| {
                let x = start[0] + step * dx + lane * dz;
                let z = start[2] + step * dz + lane * dx;
                let Some((found, tunnel)) = surface(view, self.config, [x, y, z]) else {
                    return false;
                };
                y = found;
                let state = block(view, self.tier);
                for up in 0..=if tunnel { 3 } else { 0 } {
                    let pos = [x, y + up, z];
                    if pos != self.portal {
                        let state = if up == 0 { state } else { "minecraft:air" };
                        out.extend([Placement {
                            pos,
                            state: state.to_string(),
                        }]);
                    }
                }
                true
            });
        }
        (end, whole)
    }
}

fn block(view: &mut dyn View, tier: i32) -> &'static str {
    match tier {
        0 if view.random() < 0.6 => "minecraft:cobblestone",
        0 => "minecraft:mossy_cobblestone",
        1 if view.random() < 0.6 => "minecraft:mossy_stone_bricks",
        1 => "minecraft:stone_bricks",
        _ => "minecraft:nether_bricks",
    }
}
