use crate::trees::Pos;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Material {
    #[default]
    Straw,
    Wood,
    Tallow,
    Clay,
    Flesh,
    Stone,
    Iron,
    Thaumium,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub health: i32,
    pub armour: i32,
    pub speed: f64,
    pub fire_resistant: bool,
    pub upgrade_slots: i32,
    pub carry: i32,
    pub regen: i32,
    pub strength: i32,
}

impl Material {
    pub const ALL: [Material; 8] = [
        Material::Straw,
        Material::Wood,
        Material::Tallow,
        Material::Clay,
        Material::Flesh,
        Material::Stone,
        Material::Iron,
        Material::Thaumium,
    ];

    pub fn from_ordinal(n: u8) -> Option<Material> {
        Self::ALL.get(usize::from(n)).copied()
    }

    pub fn ordinal(self) -> u8 {
        self as u8
    }

    pub fn stats(self) -> Stats {
        let (health, armour, speed, fire_resistant, upgrade_slots, carry, regen, strength) =
            match self {
                Material::Straw => (10, 0, 0.38, false, 1, 1, 75, 0),
                Material::Wood => (20, 6, 0.35, false, 1, 4, 75, 1),
                Material::Tallow => (20, 9, 0.33, false, 2, 8, 75, 2),
                Material::Clay => (25, 9, 0.33, true, 1, 8, 100, 2),
                Material::Flesh => (15, 6, 0.35, false, 2, 4, 40, 1),
                Material::Stone => (30, 12, 0.32, true, 1, 16, 100, 3),
                Material::Iron => (35, 15, 0.31, true, 1, 32, 125, 4),
                Material::Thaumium => (40, 15, 0.32, true, 2, 32, 100, 4),
            };
        Stats {
            health,
            armour,
            speed,
            fire_resistant,
            upgrade_slots,
            carry,
            regen,
            strength,
        }
    }

    pub fn water_fast(self) -> bool {
        matches!(self, Material::Stone | Material::Iron | Material::Thaumium)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Core {
    Fill,
    Empty,
    Gather,
    Harvest,
    Guard,
    Liquid,
    Essentia,
    Lumber,
    Use,
    Butcher,
    Sorting,
    Fish,
}

impl Core {
    pub const ALL: [Core; 12] = [
        Core::Fill,
        Core::Empty,
        Core::Gather,
        Core::Harvest,
        Core::Guard,
        Core::Liquid,
        Core::Essentia,
        Core::Lumber,
        Core::Use,
        Core::Butcher,
        Core::Sorting,
        Core::Fish,
    ];

    pub fn from_meta(m: u8) -> Option<Core> {
        Self::ALL.get(usize::from(m)).copied()
    }

    pub fn meta(self) -> u8 {
        self as u8
    }

    pub fn has_gui(self) -> bool {
        matches!(
            self,
            Core::Fill
                | Core::Empty
                | Core::Gather
                | Core::Guard
                | Core::Liquid
                | Core::Use
                | Core::Sorting
        )
    }

    pub fn can_sort(self) -> bool {
        matches!(
            self,
            Core::Fill | Core::Empty | Core::Gather | Core::Use | Core::Sorting
        )
    }

    pub fn has_inventory(self) -> bool {
        matches!(
            self,
            Core::Fill | Core::Empty | Core::Gather | Core::Liquid | Core::Use
        )
    }

    pub fn needs_markers(self) -> bool {
        matches!(
            self,
            Core::Fill | Core::Empty | Core::Liquid | Core::Essentia | Core::Use | Core::Sorting
        )
    }

    pub fn toggle_count(self) -> u8 {
        if self.has_gui() {
            8
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Upgrade {
    Air,
    Earth,
    Fire,
    Water,
    Order,
    Entropy,
}

impl Upgrade {
    pub fn from_meta(m: u8) -> Option<Upgrade> {
        [
            Upgrade::Air,
            Upgrade::Earth,
            Upgrade::Fire,
            Upgrade::Water,
            Upgrade::Order,
            Upgrade::Entropy,
        ]
        .get(usize::from(m))
        .copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accessory {
    TopHat,
    Glasses,
    BowTie,
    Fez,
    DartLauncher,
    Visor,
    Armour,
    Mace,
}

impl Accessory {
    pub fn from_meta(m: u8) -> Option<Accessory> {
        [
            Accessory::TopHat,
            Accessory::Glasses,
            Accessory::BowTie,
            Accessory::Fez,
            Accessory::DartLauncher,
            Accessory::Visor,
            Accessory::Armour,
            Accessory::Mace,
        ]
        .get(usize::from(m))
        .copied()
    }

    pub fn letter(self) -> char {
        match self {
            Accessory::TopHat => 'H',
            Accessory::Glasses => 'G',
            Accessory::BowTie => 'B',
            Accessory::Fez => 'F',
            Accessory::DartLauncher => 'R',
            Accessory::Visor => 'V',
            Accessory::Armour => 'P',
            Accessory::Mace => 'M',
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    #[default]
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Side {
    pub fn offset(self) -> Pos {
        match self {
            Side::Down => [0, -1, 0],
            Side::Up => [0, 1, 0],
            Side::North => [0, 0, -1],
            Side::South => [0, 0, 1],
            Side::West => [-1, 0, 0],
            Side::East => [1, 0, 0],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    pub id: String,
    pub count: i32,
    #[serde(default)]
    pub damage: u32,
    pub extra: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Amount {
    pub id: String,
    pub amount: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marker {
    pub pos: Pos,
    pub side: Side,
    pub colour: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dropped {
    pub pos: Pos,
    pub age: i32,
    pub stack: Stack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    pub pos: Pos,
    pub slots: Vec<Option<Stack>>,
}

impl Container {
    pub fn accepts(&self, id: &str) -> bool {
        self.slots
            .iter()
            .any(|s| s.as_ref().is_none_or(|x| x.id == id))
    }

    pub fn holds(&self, id: &str) -> bool {
        self.slots.iter().flatten().any(|s| s.id == id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Jar {
    pub pos: Pos,
    pub aspect: Option<String>,
    pub amount: i32,
    pub cap: i32,
}

pub trait World {
    fn here(&self) -> Pos;
    fn dropped_items(&self, centre: Pos, radius: i32) -> Vec<Dropped>;
    fn containers(&self, centre: Pos, radius: i32) -> Vec<Container>;
    fn ripe_crops(&self, centre: Pos, radius: i32) -> Vec<Pos>;
    fn logs(&self, centre: Pos, radius: i32) -> Vec<Pos>;
    fn monsters(&self, centre: Pos, radius: i32) -> Vec<Pos>;
    fn animals(&self, centre: Pos, radius: i32) -> Vec<Pos>;
    fn fluid_sources(&self, centre: Pos, radius: i32) -> Vec<Pos>;
    fn fish(&self, centre: Pos, radius: i32) -> Vec<Pos>;
    fn jars(&self, centre: Pos, radius: i32) -> Vec<Jar>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Idle,
    GoHome,
    Walk(Pos),
    PickUp(Pos),
    PutInto(Pos),
    TakeFrom(Pos, String),
    Harvest(Pos),
    Fell(Pos),
    Fish(Pos),
    Attack(Pos),
    Use(Pos),
    Drain(Pos),
}

type Task = fn(&Golem, &dyn World) -> Option<Job>;

fn dist2(a: Pos, b: Pos) -> i64 {
    (0..3)
        .map(|i| {
            let d = i64::from(a[i]) - i64::from(b[i]);
            d * d
        })
        .sum()
}

fn reach(here: Pos, at: Pos, job: Job) -> Job {
    if dist2(here, at) <= 2 {
        job
    } else {
        Job::Walk(at)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Golem {
    pub material: Material,
    pub core: Option<Core>,
    pub advanced: bool,
    pub upgrades: Vec<Option<Upgrade>>,
    pub accessories: Vec<Accessory>,
    pub home: Pos,
    pub facing: Side,
    pub markers: Vec<Marker>,
    pub inventory: Vec<Option<Stack>>,
    pub colours: Vec<Option<u8>>,
    pub carried: Option<Stack>,
    pub tank: Option<Amount>,
    pub essentia: Option<Amount>,
    pub toggles: u8,
    pub owner: Option<String>,
    pub colour_filter: Option<u8>,
    pub paused: bool,
}

impl Golem {
    fn count(&self, u: Upgrade) -> i32 {
        self.upgrades.iter().flatten().filter(|x| **x == u).count() as i32
    }

    fn has(&self, a: Accessory) -> bool {
        self.accessories.contains(&a)
    }

    pub fn upgrade_slots(&self) -> i32 {
        self.material.stats().upgrade_slots + i32::from(self.advanced)
    }

    pub fn max_health(&self) -> i32 {
        self.material.stats().health + if self.has(Accessory::TopHat) { 5 } else { 0 }
    }

    pub fn attack_damage(&self) -> i32 {
        let s = self.material.stats();
        2 + s.strength + self.count(Upgrade::Earth) + if self.has(Accessory::Mace) { 2 } else { 0 }
    }

    pub fn speed(&self, in_water: bool) -> f64 {
        let mut v = self.material.stats().speed;
        if self.has(Accessory::BowTie) {
            v *= 1.1;
        }
        if self.has(Accessory::Armour) {
            v *= 0.88;
        }
        v *= 1.0 + 0.15 * f64::from(self.count(Upgrade::Air));
        if self.advanced {
            v *= 1.1;
        }
        if in_water && self.material.water_fast() {
            v *= 2.0;
        }
        v
    }

    pub fn range(&self) -> i32 {
        let mut r = 16 + 4 * self.count(Upgrade::Water);
        if self.has(Accessory::Glasses) {
            r += (r / 10).max(1);
        }
        if self.advanced {
            r += (r / 5).max(2);
        }
        r
    }

    pub fn carry_limit(&self) -> i32 {
        let base = self.material.stats().carry;
        base + base.clamp(4, 16) * self.count(Upgrade::Earth)
    }

    pub fn fluid_limit(&self) -> i32 {
        (f64::from(self.carry_limit()).sqrt().floor() as i32) * 1000
    }

    pub fn regen_delay(&self) -> i32 {
        let r = self.material.stats().regen;
        if self.has(Accessory::Fez) {
            r * 66 / 100
        } else {
            r
        }
    }

    pub fn slot_count(&self) -> i32 {
        let Some(core) = self.core else {
            return 0;
        };
        let fire = self.count(Upgrade::Fire);
        match core {
            Core::Liquid => 1 + fire,
            c if c.has_inventory() => 6 + 6 * fire,
            _ => 0,
        }
    }

    pub fn screen_slots(&self) -> i32 {
        self.slot_count()
    }

    pub fn home_chest(&self) -> Pos {
        let o = self.facing.offset();
        std::array::from_fn(|i| self.home[i] - o[i])
    }

    fn in_range(&self, p: Pos) -> bool {
        let r = i64::from(self.range());
        dist2(p, self.home) < r * r
    }

    fn colour_ok(&self, c: Option<u8>) -> bool {
        self.colour_filter.is_none() || c.is_none() || c == self.colour_filter
    }

    fn marked_containers(&self, view: &dyn World) -> Vec<Container> {
        let chest = self.home_chest();
        view.containers(self.home, self.range())
            .into_iter()
            .filter(|c| {
                c.pos != chest
                    && self.in_range(c.pos)
                    && self
                        .markers
                        .iter()
                        .any(|m| m.pos == c.pos && self.colour_ok(m.colour))
            })
            .collect()
    }

    fn can_take(&self, id: &str) -> bool {
        match &self.carried {
            None => true,
            Some(s) => s.id == id && s.count < self.carry_limit(),
        }
    }

    fn stores(&self, id: &str) -> bool {
        self.inventory
            .iter()
            .any(|s| s.as_ref().is_none_or(|x| x.id == id))
    }

    fn nearest(&self, view: &dyn World, cands: Vec<Pos>, act: fn(Pos) -> Job) -> Option<Job> {
        let here = view.here();
        let at = cands.into_iter().min_by_key(|p| dist2(here, *p))?;
        Some(reach(here, at, act(at)))
    }

    fn deposit_home(&self, view: &dyn World) -> Option<Job> {
        self.carried.as_ref()?;
        (dist2(view.here(), self.home) <= 25).then(|| Job::PutInto(self.home_chest()))
    }

    fn fill(&self, view: &dyn World) -> Option<Job> {
        if self.carried.is_some() {
            return None;
        }
        let have: Vec<&str> = self
            .inventory
            .iter()
            .flatten()
            .map(|s| s.id.as_str())
            .collect();
        let mut found: Vec<(Pos, String)> = Vec::new();
        for c in self.marked_containers(view) {
            for s in c.slots.iter().flatten() {
                if !have.contains(&s.id.as_str()) && self.stores(&s.id) {
                    found.push((c.pos, s.id.clone()));
                }
            }
        }
        let here = view.here();
        let (at, id) = found.into_iter().min_by_key(|(p, _)| dist2(here, *p))?;
        Some(reach(here, at, Job::TakeFrom(at, id)))
    }

    fn empty_put(&self, view: &dyn World) -> Option<Job> {
        let carried = self.carried.as_ref()?;
        let cands = self
            .marked_containers(view)
            .into_iter()
            .filter(|c| c.accepts(&carried.id))
            .map(|c| c.pos)
            .collect();
        self.nearest(view, cands, Job::PutInto)
    }

    fn sort_put(&self, view: &dyn World) -> Option<Job> {
        let carried = self.carried.as_ref()?;
        let cands = self
            .marked_containers(view)
            .into_iter()
            .filter(|c| c.accepts(&carried.id) && c.holds(&carried.id))
            .map(|c| c.pos)
            .collect();
        self.nearest(view, cands, Job::PutInto)
    }

    fn gather(&self, view: &dyn World) -> Option<Job> {
        let here = view.here();
        let (at, _) = view
            .dropped_items(self.home, self.range())
            .into_iter()
            .filter(|d| d.age >= 5 && self.in_range(d.pos) && self.can_take(&d.stack.id))
            .map(|d| (d.pos, d.stack.id))
            .min_by_key(|(p, _)| dist2(here, *p))?;
        Some(reach(here, at, Job::PickUp(at)))
    }

    fn harvest(&self, view: &dyn World) -> Option<Job> {
        let cands = view
            .ripe_crops(self.home, self.range())
            .into_iter()
            .filter(|p| self.in_range(*p))
            .collect();
        self.nearest(view, cands, Job::Harvest)
    }

    fn lumber(&self, view: &dyn World) -> Option<Job> {
        let cands = view
            .logs(self.home, self.range())
            .into_iter()
            .filter(|p| self.in_range(*p))
            .collect();
        self.nearest(view, cands, Job::Fell)
    }

    fn fish(&self, view: &dyn World) -> Option<Job> {
        let cands = view
            .fish(self.home, self.range())
            .into_iter()
            .filter(|p| self.in_range(*p))
            .collect();
        self.nearest(view, cands, Job::Fish)
    }

    fn attack_monsters(&self, view: &dyn World) -> Option<Job> {
        let cands = view.monsters(self.home, self.range());
        self.nearest(view, cands, Job::Attack)
    }

    fn attack_animals(&self, view: &dyn World) -> Option<Job> {
        let cands = view.animals(self.home, self.range());
        self.nearest(view, cands, Job::Attack)
    }

    fn liquid_empty(&self, view: &dyn World) -> Option<Job> {
        let tank = self.tank.as_ref()?;
        (tank.amount > 0 && dist2(view.here(), self.home) <= 25)
            .then(|| Job::PutInto(self.home_chest()))
    }

    fn liquid_gather(&self, view: &dyn World) -> Option<Job> {
        if self
            .tank
            .as_ref()
            .is_some_and(|t| t.amount >= self.fluid_limit())
        {
            return None;
        }
        let cands = view
            .fluid_sources(self.home, self.range())
            .into_iter()
            .filter(|p| self.in_range(*p))
            .collect();
        self.nearest(view, cands, Job::Drain)
    }

    fn essentia_empty(&self, view: &dyn World) -> Option<Job> {
        let held = self.essentia.as_ref()?;
        let here = view.here();
        let at = view
            .jars(self.home, self.range())
            .into_iter()
            .filter(|j| {
                self.in_range(j.pos)
                    && j.amount < j.cap
                    && j.aspect.as_deref().is_none_or(|a| a == held.id)
            })
            .map(|j| j.pos)
            .min_by_key(|p| dist2(here, *p))?;
        Some(reach(here, at, Job::PutInto(at)))
    }

    fn essentia_gather(&self, view: &dyn World) -> Option<Job> {
        if self
            .essentia
            .as_ref()
            .is_some_and(|e| e.amount >= self.carry_limit())
        {
            return None;
        }
        let here = view.here();
        let at = view
            .jars(self.home, self.range())
            .into_iter()
            .filter(|j| {
                self.in_range(j.pos)
                    && j.amount > 0
                    && j.aspect
                        .as_deref()
                        .is_some_and(|a| self.essentia.as_ref().is_none_or(|h| h.id == a))
            })
            .map(|j| j.pos)
            .min_by_key(|p| dist2(here, *p))?;
        Some(reach(here, at, Job::Drain(at)))
    }

    fn use_item(&self, view: &dyn World) -> Option<Job> {
        self.carried.as_ref()?;
        let limit = i64::from((self.range() / 3).max(1));
        let here = view.here();
        let at = self
            .markers
            .iter()
            .map(|m| m.pos)
            .filter(|p| dist2(*p, self.home) <= limit * limit)
            .min_by_key(|p| dist2(here, *p))?;
        Some(reach(here, at, Job::Use(at)))
    }

    fn tasks(core: Core) -> Vec<Task> {
        match core {
            Core::Fill => vec![Golem::deposit_home, Golem::fill],
            Core::Empty => vec![Golem::empty_put, Golem::deposit_home],
            Core::Gather => vec![Golem::deposit_home, Golem::gather],
            Core::Harvest => vec![Golem::harvest],
            Core::Guard => vec![Golem::attack_monsters],
            Core::Liquid => vec![Golem::liquid_empty, Golem::liquid_gather],
            Core::Essentia => vec![Golem::essentia_empty, Golem::essentia_gather],
            Core::Lumber => vec![Golem::lumber],
            Core::Use => vec![Golem::deposit_home, Golem::use_item],
            Core::Butcher => vec![Golem::attack_animals],
            Core::Sorting => vec![Golem::deposit_home, Golem::sort_put],
            Core::Fish => vec![Golem::fish],
        }
    }

    pub fn next(&self, view: &dyn World) -> Job {
        if self.paused {
            return Job::Idle;
        }
        let Some(core) = self.core else {
            return Job::Idle;
        };
        Self::tasks(core)
            .into_iter()
            .find_map(|t| t(self, view))
            .unwrap_or_else(|| {
                if dist2(view.here(), self.home) > 16 {
                    Job::GoHome
                } else {
                    Job::Idle
                }
            })
    }
}
