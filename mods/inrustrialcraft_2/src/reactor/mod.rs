//! The IC2 nuclear reactor: the grid, the 20-tick cycle, the hull heat effects and the meltdown
//! power. Pure logic: the hooks place blocks, drop items and draw the world's random numbers.

pub mod component;

use serde::{Deserialize, Serialize};

pub use component::{Kind, Slot};

/// Rows of the grid (y 0..6).
pub const ROWS: usize = 6;
/// Most columns (x 0..9); the columns in use are 3 + chambers.
pub const MAX_COLUMNS: usize = 9;
/// Heat ceiling before Plating (maxHeat default, reset each cycle).
pub const MAX_HEAT: i32 = 10000;
/// Heat from which the hull effects are checked (calculateHeatEffects).
pub const EFFECT_HEAT: i32 = 4000;
/// Largest blast power (explosionPowerReactorMax).
pub const EXPLOSION_POWER_MAX: f32 = 45.0;
/// Heat from which the reactor is active (setActive).
const ACTIVE_HEAT: i32 = 1000;
/// Heat-effect modifier before Plating (reset each cycle).
const DEFAULT_HEM: f32 = 1.0;

/// The reactor's grid: `cells[x][y]`, with `columns` columns in use (reactor size).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub columns: usize,
    pub cells: [[Option<Slot>; ROWS]; MAX_COLUMNS],
}

/// Columns of a reactor with `chambers` adjacent reactor chambers (getReactorSize).
pub fn columns_for(chambers: usize) -> usize {
    (3 + chambers).min(MAX_COLUMNS)
}

/// The four cells next to (x, y), in the order x-1, x+1, y-1, y+1.
pub fn neighbours(x: i32, y: i32) -> [(i32, i32); 4] {
    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
}

fn index(x: i32, y: i32) -> Option<(usize, usize)> {
    if (0..MAX_COLUMNS as i32).contains(&x) && (0..ROWS as i32).contains(&y) {
        Some((x as usize, y as usize))
    } else {
        None
    }
}

impl Grid {
    /// An empty grid with `columns` columns in use.
    pub fn new(columns: usize) -> Grid {
        Grid {
            columns,
            cells: [[None; ROWS]; MAX_COLUMNS],
        }
    }

    /// The stack at (x, y); None outside the grid.
    pub fn get(&self, x: i32, y: i32) -> Option<Slot> {
        let (x, y) = index(x, y)?;
        self.cells[x][y]
    }

    /// Puts a stack at (x, y); a no-op outside the grid.
    pub fn set(&mut self, x: i32, y: i32, slot: Option<Slot>) {
        if let Some((x, y)) = index(x, y) {
            self.cells[x][y] = slot;
        }
    }

    /// dropAllUnfittingStuff() [98-114]: removes empty stacks and returns the stacks in
    /// columns past `columns`, for the hook to eject.
    fn drop_unfitting(&mut self) -> Vec<Slot> {
        let columns = self.columns;
        let mut ejected = Vec::new();
        for (x, column) in self.cells.iter_mut().enumerate() {
            for cell in column.iter_mut() {
                if let Some(slot) = *cell {
                    if slot.count <= 0 {
                        *cell = None;
                    } else if x >= columns {
                        ejected.push(slot);
                        *cell = None;
                    }
                }
            }
        }
        ejected
    }
}

/// The reactor's own state. Heat and output are saved; the cap and the modifier reset each cycle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reactor {
    pub heat: i32,
    #[serde(default = "max_heat_default")]
    pub max_heat: i32,
    #[serde(default = "hem_default")]
    pub heat_effect_modifier: f32,
    /// Pulses counted this cycle, offered as energy every tick until the next cycle.
    pub output: i32,
}

fn max_heat_default() -> i32 {
    MAX_HEAT
}

fn hem_default() -> f32 {
    DEFAULT_HEM
}

impl Reactor {
    /// A cold reactor with no output.
    pub fn new() -> Reactor {
        Reactor {
            heat: 0,
            max_heat: MAX_HEAT,
            heat_effect_modifier: DEFAULT_HEM,
            output: 0,
        }
    }

    /// setActive(heat >= 1000 OR output > 0), read at the end of a cycle.
    pub fn active(&self) -> bool {
        self.heat >= ACTIVE_HEAT || self.output > 0
    }

    /// One 20-tick cycle (TileEntityNuclearReactor#g [77-96]). `running` is the redstone:
    /// without it the uranium rests and the other parts go on. Returns the stacks to eject.
    /// `rng` gives a number under n (the uranium wear roll).
    pub fn cycle(
        &mut self,
        grid: &mut Grid,
        running: bool,
        rng: &mut dyn FnMut(u32) -> u32,
    ) -> Vec<Slot> {
        let ejected = grid.drop_unfitting();
        self.output = 0;
        self.max_heat = MAX_HEAT;
        self.heat_effect_modifier = DEFAULT_HEM;
        for y in 0..ROWS as i32 {
            for x in 0..grid.columns as i32 {
                component::process_chamber(grid, self, x, y, running, rng);
            }
        }
        ejected
    }

    /// calculateHeatEffects() [141-202] as data, in the order the hook runs them. Empty below
    /// heat 4000. Call after every `cycle`; the hook checks the server side.
    pub fn hull_effects(&self) -> Vec<HullEffect> {
        let mut out = Vec::new();
        if self.heat < EFFECT_HEAT {
            return out;
        }
        let power = self.heat as f32 / self.max_heat as f32;
        if power >= 1.0 {
            out.push(HullEffect::Explode);
            return out;
        }
        let hem = self.heat_effect_modifier;
        if power >= 0.85 {
            out.push(HullEffect::Melt {
                chance: 0.2 * hem,
                radius: 2,
            });
        }
        if power >= 0.7 {
            out.push(HullEffect::Radiate { hem, radius: 3 });
        }
        if power >= 0.5 {
            out.push(HullEffect::ClearAir {
                chance: hem,
                radius: 2,
            });
        }
        if power >= 0.4 {
            out.push(HullEffect::ClearBlocks {
                chance: hem,
                radius: 2,
            });
        }
        out
    }

    /// explode() [421-458]: the blast power for the grid as it stands, capped at 45. The
    /// hook clears the grid and the reactor cells after using it.
    pub fn explosion_power(&self, grid: &Grid) -> f32 {
        let mut boom = 10.0_f32;
        let mut boom_mod = 1.0_f32;
        for slot in grid.cells.iter().flatten().flatten() {
            let f = component::influence(slot);
            if f > 0.0 && f < 1.0 {
                boom_mod *= f;
            } else {
                boom += f;
            }
        }
        boom *= self.heat_effect_modifier * boom_mod;
        boom.min(EXPLOSION_POWER_MAX)
    }
}

impl Default for Reactor {
    fn default() -> Self {
        Reactor::new()
    }
}

/// One hull heat effect of a cycle. Chances are the probability (0 to 1) that the random
/// draw passes; `radius` is the cube around the reactor the random cell comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HullEffect {
    /// Heat reached the ceiling: the reactor explodes and no other effect runs.
    Explode,
    /// Air becomes amq.au; unbreakable blocks are replaced (material rules as written).
    Melt { chance: f32, radius: i32 },
    /// Every entity in the box of `radius` takes radiation of truncate(nextInt(4) * hem).
    Radiate { hem: f32, radius: i32 },
    /// A block of material h is set to air.
    ClearAir { chance: f32, radius: i32 },
    /// A block of material d, j or n is set to amq.au.
    ClearBlocks { chance: f32, radius: i32 },
}
