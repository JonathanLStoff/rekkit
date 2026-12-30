use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::world::{Act, Cell, Class, Name, Owner, Pos, View, World};

const MAX_RADIUS: i32 = 32;

const POWER_PER_RADIUS: i32 = 4;

const RAY_GRID: i32 = 16;

const RAY_STEP: f64 = 0.3;
const RAY_LOSS: f64 = 0.225;

const RAY_CELLS: u32 = 1024;

const FLUID_RESISTANCE: f32 = 100.0;

pub const START_Y: f64 = 257.0;

pub const FALL_SPEED: f64 = 1.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reagents {
    pub terrae: bool,
    pub orbis_terrae: bool,
    pub crystallos: bool,
    pub incendium: bool,
    pub tenebrae: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paradigm {
    pub focus: Name,
    pub radius: i32,
    pub ores: Vec<(String, u32)>,
}

pub fn paradigms(config: &Config) -> Vec<Paradigm> {
    let ores = |flat: &[String]| -> Vec<(String, u32)> {
        flat.as_chunks::<2>()
            .0
            .iter()
            .map(|pair| (pair[0].clone(), pair[1].parse().unwrap_or(0)))
            .collect()
    };
    vec![
        Paradigm {
            focus: "minecraft:diamond".into(),
            radius: config.diamond_meteor_radius,
            ores: ores(&config.diamond_meteor),
        },
        Paradigm {
            focus: "minecraft:stone".into(),
            radius: config.stone_meteor_radius,
            ores: ores(&config.stone_block_meteor),
        },
        Paradigm {
            focus: "minecraft:iron_block".into(),
            radius: config.iron_block_meteor_radius,
            ores: ores(&config.iron_block_meteor),
        },
        Paradigm {
            focus: "minecraft:nether_star".into(),
            radius: config.nether_star_meteor_radius,
            ores: ores(&config.nether_star_meteor),
        },
    ]
}

pub fn paradigm_for<'a>(paradigms: &'a [Paradigm], item: &str) -> Option<&'a Paradigm> {
    paradigms.iter().find(|p| p.focus == item)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flight {
    pub pos: [f64; 3],
    pub paradigm: Paradigm,
    pub reagents: Reagents,
    pub owner: Owner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Flying,

    Struck(Pos),

    Lost,
}

impl Flight {
    pub fn new(at: Pos, paradigm: &Paradigm, reagents: Reagents, owner: Owner) -> Self {
        Self {
            pos: [
                at[0] as f64 + 0.5,
                START_Y.max(at[1] as f64 + 2.0),
                at[2] as f64 + 0.5,
            ],
            paradigm: paradigm.clone(),
            reagents,
            owner,
        }
    }

    pub fn step(&mut self, view: &dyn View) -> Step {
        let [x, y, z] = self.pos;
        let from = [x, y, z].map(|v| v.floor() as i32);
        let to = [x, y - FALL_SPEED, z].map(|v| v.floor() as i32);
        let (floor, top) = view.height();
        if to[1] < floor {
            return Step::Lost;
        }
        let cell = view.block(to);
        if cell.is_none() && to[1] < top {
            return Step::Flying;
        }
        let mob = view
            .bodies(
                [x - 0.3, y - FALL_SPEED - 0.3, z - 0.3],
                [x + 0.3, y + 0.3, z + 0.3],
            )
            .iter()
            .any(|b| matches!(b.class, Class::Player | Class::Mob));
        if mob {
            return Step::Struck(from);
        }
        if cell.is_some_and(|c| !is_air(&c)) {
            return Step::Struck(to);
        }
        self.pos[1] -= FALL_SPEED;
        Step::Flying
    }
}

fn is_air(cell: &Cell) -> bool {
    matches!(
        cell.id.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Impact {
    centre: Pos,
    radius: i32,
    chance: i64,
    ores: Vec<(Name, u32)>,
    reagents: Reagents,
    owner: Owner,

    hurt: bool,

    cleared: bool,

    #[serde(skip)]
    ray: i32,

    #[serde(skip)]
    broken: BTreeSet<Pos>,

    cursor: Option<Pos>,
}

pub fn impact(
    centre: Pos,
    flight: &Flight,
    config: &Config,
    known: &dyn Fn(&str) -> Option<Name>,
) -> Impact {
    let Flight {
        paradigm, reagents, ..
    } = flight;
    let mut radius = paradigm.radius.clamp(0, MAX_RADIUS);
    let mut chance = config.meteor_max_chance as i64;
    if reagents.orbis_terrae {
        radius += 2;
        chance += 200;
    } else if reagents.terrae {
        radius += 1;
        chance += 100;
    }
    let ores = paradigm
        .ores
        .iter()
        .filter_map(|(name, weight)| known(name).map(|id| (id, *weight)))
        .collect();
    Impact {
        centre,
        radius: radius.min(MAX_RADIUS),
        chance,
        ores,
        reagents: *reagents,
        owner: flight.owner,
        hurt: false,
        cleared: !config.do_meteors_destroy_blocks,
        ray: 0,
        broken: BTreeSet::new(),
        cursor: None,
    }
}

impl Impact {
    pub fn step(&mut self, world: &mut World) -> bool {
        if !self.hurt {
            world.act(Act::Explode {
                at: self.centre.map(f64::from),
                power: self.power() as f32,
                breaks: false,
                by: None,
            });
            self.hurt = true;
        }
        if !self.cleared {
            self.cleared = self.cast(world) && self.clear(world);

            return false;
        }
        self.lay(world)
    }

    fn power(&self) -> i32 {
        self.radius * POWER_PER_RADIUS
    }

    fn cast(&mut self, world: &mut World) -> bool {
        while self.ray < RAY_GRID.pow(3) {
            let cell = [
                self.ray / (RAY_GRID * RAY_GRID),
                self.ray / RAY_GRID % RAY_GRID,
                self.ray % RAY_GRID,
            ];
            if cell.iter().any(|&c| c == 0 || c == RAY_GRID - 1) {
                if world.budget.cells < RAY_CELLS {
                    return false;
                }
                self.cast_ray(cell, world);
            }
            self.ray += 1;
        }
        true
    }

    fn cast_ray(&mut self, cell: [i32; 3], world: &mut World) {
        let way = cell.map(|c| f64::from(c) / f64::from(RAY_GRID - 1) * 2.0 - 1.0);
        let length = way.iter().map(|v| v * v).sum::<f64>().sqrt();
        let step = way.map(|v| v / length * RAY_STEP);
        let mut at = self.centre.map(f64::from);
        let mut strength = f64::from(self.power()) * (0.7 + world.view.random() * 0.6);

        let mut inside: Option<(Pos, Option<f64>)> = None;
        while strength > 0.0 {
            let pos = at.map(|v| v.floor() as i32);
            let cost = match inside {
                Some((same, cost)) if same == pos => cost,
                _ => {
                    world.budget.spend_cell();
                    let cost = world.view.block(pos).filter(|c| !is_air(c)).map(|c| {
                        let resistance = if c.fluid {
                            c.resistance.max(FLUID_RESISTANCE)
                        } else {
                            c.resistance
                        };
                        (f64::from(resistance) + 0.3) * RAY_STEP
                    });
                    inside = Some((pos, cost));
                    cost
                }
            };
            if let Some(cost) = cost {
                strength -= cost;
                if strength > 0.0 {
                    self.broken.insert(pos);
                }
            }
            at = [at[0] + step[0], at[1] + step[1], at[2] + step[2]];
            strength -= RAY_LOSS;
        }
    }

    fn clear(&mut self, world: &mut World) -> bool {
        while let Some(&pos) = self.broken.first() {
            if !world.budget.spend_cell() {
                return false;
            }
            if world.view.may_change(self.owner, pos) {
                let drops = world.view.random() * f64::from(self.power()) < 1.0;
                if !world.act(Act::Break { pos, drops }) {
                    return false;
                }
            }
            self.broken.pop_first();
        }
        true
    }

    fn lay(&mut self, world: &mut World) -> bool {
        let r = self.radius;
        let [cx, cy, cz] = self.centre;
        let min = [cx - r, cy - r, cz - r];
        let max = [cx + r, cy + r, cz + r];
        let reach = (r as f64 + 0.5).powi(2);
        let scan = world.cells_in(min, max, self.cursor.unwrap_or(min));
        for (pos, cell) in scan.cells {
            let d = [pos[0] - cx, pos[1] - cy, pos[2] - cz].map(|v| (v * v) as f64);
            if d.iter().sum::<f64>() >= reach
                || !is_air(&cell)
                || !world.view.may_change(self.owner, pos)
            {
                continue;
            }
            let id = self.pick(world);
            if !world.set(pos, id) {
                self.cursor = Some(pos);
                return false;
            }
        }
        self.cursor = scan.next;
        scan.next.is_none()
    }

    fn pick(&self, world: &mut World) -> Name {
        let mut roll = (world.view.random() * self.chance as f64) as i64;
        for (id, weight) in &self.ores {
            roll -= *weight as i64;
            if roll < 0 {
                return id.clone();
            }
        }
        fallback(world.view.random(), self.reagents, world.view.random())
    }
}

fn fallback(a: f64, reagents: Reagents, b: f64) -> Name {
    let ice = if reagents.crystallos { 1.0 } else { 0.0 };
    let soul = if reagents.incendium { 1.0 } else { 0.0 };
    let obsid = if reagents.tenebrae { 1.0 } else { 0.0 };
    let mut x = a * (ice + soul + obsid);
    if x < ice {
        return "minecraft:ice".into();
    }
    x -= ice;
    if x < soul {
        let pick = [
            "minecraft:soul_sand",
            "minecraft:glowstone",
            "minecraft:netherrack",
        ];
        return pick[((b * 3.0) as usize).min(2)].into();
    }
    x -= soul;
    if x < obsid {
        "minecraft:obsidian".into()
    } else {
        "minecraft:stone".into()
    }
}
