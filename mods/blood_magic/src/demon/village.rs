use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::demon::building::{grid_of, turn, Schematic, HOUSE_TYPE, OPPOSITE, PORTAL_TYPE};
use crate::demon::hoard;
use crate::demon::road::{below, Grid, Works, CELL, DIRS, HOUSE, PORTAL, ROAD};
use crate::demon::summon::KNOWN_ENTITIES;
use crate::world::{Owner, Pos, View};

const START_DELAY: i32 = 200;

const TIER_COSTS: [i32; 1] = [1500];

pub const PLACE_PER_TICK: usize = 64;

const DEMON_TYPES: [&str; 5] = ["", "_fire", "_ice", "_earth", "_wind"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub pos: Pos,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Village {
    delay: i32,

    #[serde(skip)]
    pub grid: Grid,
    tier: i32,
    road_cooldown: i32,
    house_cooldown: i32,
    hoard_cooldown: i32,
    portal_points: i32,
    point_pool: f32,
    pub queue: VecDeque<Placement>,
    pub built: Option<usize>,
    demon_type: usize,

    pub owner: Option<Owner>,

    #[serde(skip)]
    pub blasts: Vec<([f64; 3], f32)>,

    #[serde(skip)]
    pub move_to: Option<Pos>,

    #[serde(skip)]
    pub horde: Option<(&'static str, Pos)>,
}

impl Default for Village {
    fn default() -> Self {
        Self {
            delay: START_DELAY,
            grid: Grid::default(),
            tier: 0,
            road_cooldown: 0,
            house_cooldown: 0,
            hoard_cooldown: 0,
            portal_points: 0,
            point_pool: 0.0,
            queue: VecDeque::new(),
            built: None,
            demon_type: 0,
            owner: None,
            blasts: Vec::new(),
            move_to: None,
            horde: None,
        }
    }
}

impl Village {
    pub fn opened_by(owner: Owner) -> Self {
        Self {
            owner: Some(owner),
            ..Self::default()
        }
    }

    pub fn tick(
        &mut self,
        view: &mut dyn View,
        config: &Config,
        schematics: &[Schematic],
        portal: Pos,
    ) {
        if self.delay > 0 {
            self.delay -= 1;
            let at = portal.map(f64::from);

            if view.random() < 0.05 {
                let x = f64::from(below(view, 10) - below(view, 10));
                let z = f64::from(below(view, 10) - below(view, 10));
                let radius = 5.0 * view.random() as f32;
                self.blasts.push(([at[0] + x, at[1], at[2] + z], radius));
            }
            if self.delay == 0 {
                self.blasts.push((at, 15.0));
                self.start(view, config, schematics, portal);
            }
            return;
        }
        self.point_pool += config.portal_tick_rate;
        let points = self.point_pool as i32;
        if points > 0 && self.assign(view, config, points) {
            self.point_pool -= points as f32;
        }
        if self.hoard_cooldown <= 0 {
            self.send_horde(view, config, portal);
        }

        if !self.queue.is_empty() {
            return;
        }
        if self.road_cooldown <= 0 {
            let made = self.random_road(view, config, portal);
            self.road_cooldown = config.road_grid_delay * made;
        }
        if self.house_cooldown <= 0 && self.queue.is_empty() {
            let used = self.random_house(view, config, schematics, portal);
            self.house_cooldown = config.building_grid_delay * used;
        }
        let cost = TIER_COSTS.get(self.tier as usize);
        if self.queue.is_empty() && cost.is_some_and(|&cost| self.portal_points > cost) {
            self.tier += 1;
            self.portal_building(view, schematics, portal);
        }
    }

    fn send_horde(&mut self, view: &mut dyn View, config: &Config, portal: Pos) {
        let [x, y, z] = portal.map(f64::from);
        let grunts = view
            .bodies(
                [x - 64.0, y - 64.0, z - 64.0],
                [x + 64.0, y + 64.0, z + 64.0],
            )
            .iter()
            .filter(|b| b.kind.starts_with("blood_magic:minor_demon_grunt"))
            .count();
        if grunts > hoard::LIMIT {
            return;
        }
        let (name, cost) = hoard::summon(self.demon_type % DEMON_TYPES.len(), false);
        let Some(&kind) = KNOWN_ENTITIES.iter().find(|&&known| known == name) else {
            return;
        };
        if let Some(site) = self.horde_site(view, portal) {
            self.horde = Some((kind, site));
            self.hoard_cooldown += config.demon_hoard_delay * cost;
        }
    }

    fn start(&mut self, view: &mut dyn View, config: &Config, all: &[Schematic], portal: Pos) {
        self.demon_type = below(view, DEMON_TYPES.len() as i32) as usize;
        for x in -1..=1 {
            for z in -1..=1 {
                let kind = if x == 0 && z == 0 { PORTAL } else { ROAD };
                self.grid.mark(x, z, kind, portal[1]);
            }
        }
        self.road_cooldown = config.road_grid_delay;
        self.house_cooldown = config.building_grid_delay;
        self.hoard_cooldown = config.demon_hoard_delay;
        self.random_road(view, config, portal);
        self.portal_building(view, all, portal);
    }

    fn assign(&mut self, view: &mut dyn View, config: &Config, points: i32) -> bool {
        let chances = [
            config.demon_road_chance,
            config.demon_house_chance,
            config.demon_portal_chance,
            config.demon_hoard_chance,
        ];
        let mut pointer = view.random() as f32 * chances.iter().sum::<f32>();
        let mut pick = 0;
        while pick < 3 && pointer > chances[pick] {
            pointer -= chances[pick];
            pick += 1;
        }
        let cooldown = match pick {
            0 => &mut self.road_cooldown,
            1 => &mut self.house_cooldown,
            2 => {
                self.portal_points = self.portal_points.saturating_add(points);
                return true;
            }
            _ => &mut self.hoard_cooldown,
        };
        if *cooldown <= 0 {
            return false;
        }
        *cooldown -= points;
        true
    }

    pub fn horde_site(&self, view: &mut dyn View, portal: Pos) -> Option<Pos> {
        let dir = below(view, 4) as usize;
        let road = self.grid.road_from(view, dir)?;
        Some([
            portal[0] + road.x * CELL,
            road.y + 1,
            portal[2] + road.z * CELL,
        ])
    }

    fn works<'a>(&self, config: &'a Config, portal: Pos) -> Works<'a> {
        Works {
            config,
            tier: self.tier,
            portal,
        }
    }

    fn random_road(&mut self, view: &mut dyn View, config: &Config, portal: Pos) -> i32 {
        let works = self.works(config, portal);
        self.grid.random_road(view, works, &mut self.queue)
    }

    fn portal_building(&mut self, view: &mut dyn View, all: &[Schematic], portal: Pos) {
        let fitting: Vec<&Schematic> = all
            .iter()
            .filter(|s| s.building_type == PORTAL_TYPE && s.building_tier == self.tier)
            .collect();
        if fitting.is_empty() {
            return;
        }
        let dir = below(view, 4) as usize;
        let schematic = fitting[below(view, fitting.len() as i32) as usize];
        let y = self.grid.plot(0, 0).map_or(portal[1], |p| p.y);
        let door = [portal[0], y + schematic.door_y, portal[2]];
        let at = [portal[0], y, portal[2]];
        if let Some(blocks) = schematic.build(view, door, OPPOSITE[dir], at) {
            self.queue.extend(blocks);
            self.move_to = (door != portal).then_some(door);
            for (x, z) in schematic.footprint(OPPOSITE[dir], 0, 0) {
                self.grid.mark(x, z, PORTAL, y);
            }
        }
    }

    fn random_house(
        &mut self,
        view: &mut dyn View,
        config: &Config,
        all: &[Schematic],
        portal: Pos,
    ) -> i32 {
        let side = below(view, 4) as usize;
        let Some(road) = self.grid.road_from(view, side) else {
            return 0;
        };
        let mut choices = Vec::new();
        for (dir, step) in DIRS.iter().enumerate() {
            if !self.grid.free(road.x + step.0, road.z + step.1, config) {
                continue;
            }
            let mut fitting = Vec::new();
            for schematic in all {
                if schematic.building_type != HOUSE_TYPE || schematic.building_tier != self.tier {
                    continue;
                }
                let door = turn(dir, grid_of(schematic.door_x), grid_of(schematic.door_z));
                let (x, z) = (road.x + door.0 + step.0, road.z + door.1 + step.1);
                let cells = schematic.footprint(OPPOSITE[dir], x, z);
                if cells.iter().all(|&(x, z)| self.grid.free(x, z, config)) {
                    fitting.push((schematic, dir, x, z, cells));
                }
            }
            if !fitting.is_empty() {
                choices.push(fitting);
            }
        }
        if choices.is_empty() {
            return 0;
        }
        let pick = below(view, choices.len() as i32) as usize;

        let mut fitting = choices.swap_remove(pick);
        let pick = below(view, fitting.len() as i32) as usize;
        let (schematic, dir, x, z, cells) = fitting.swap_remove(pick);
        let at = [portal[0] + x * CELL, road.y, portal[2] + z * CELL];
        let Some(blocks) = schematic.build(view, portal, OPPOSITE[dir], at) else {
            return 0;
        };
        self.queue.extend(blocks);
        for &(x, z) in &cells {
            self.grid.mark(x, z, HOUSE, road.y);
        }
        self.works(config, portal).full_path(
            view,
            road.centre(portal),
            DIRS[dir],
            2,
            &mut self.queue,
        );
        cells.len() as i32
    }
}
