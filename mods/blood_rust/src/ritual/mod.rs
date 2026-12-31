macro_rules! runes {
    ($(($x:expr, $y:expr, $z:expr, $k:ident)),* $(,)?) => {
        &[$(super::Rune { offset: [$x, $y, $z], kind: super::RuneKind::$k }),*]
    };
}

mod ballad;
mod build;
pub mod diviner;
mod earth;
mod gaia;
pub mod imperfect;
pub mod items;
pub mod late;
pub mod mobs;
pub mod player;
pub mod routing;
mod tasks;
pub mod wards;
pub mod world;

pub use tasks::Flood;

use crate::config::Config;
use crate::network::SoulNetwork;
use crate::world::{Cell, Name, Owner, Pos, View, World};
use serde::{Deserialize, Serialize};

pub const RITUAL_STONE: &str = "blood_rust:ritual_stone";

pub const LAYOUT_PERIOD: u64 = 100;

pub type Facing = u8;

pub const FACINGS: [Facing; 4] = [1, 2, 3, 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuneKind {
    Blank,
    Water,
    Fire,
    Earth,
    Air,
    Dusk,
    Dawn,
}

impl RuneKind {
    pub fn state_name(self) -> &'static str {
        match self {
            Self::Blank => "blank",
            Self::Water => "water",
            Self::Fire => "fire",
            Self::Earth => "earth",
            Self::Air => "air",
            Self::Dusk => "dusk",
            Self::Dawn => "dawn",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rune {
    pub offset: Pos,
    pub kind: RuneKind,
}

pub fn rotate(facing: Facing, offset: Pos) -> Pos {
    let [x, y, z] = offset;
    match facing {
        2 => [-z, y, x],
        3 => [-x, y, -z],
        4 => [z, y, -x],
        _ => [x, y, z],
    }
}

fn add(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Valid(Facing),

    Broken,

    Unknown,
}

fn is_rune(cell: &Cell, kind: RuneKind) -> bool {
    cell.id == RITUAL_STONE
        && cell
            .state
            .get("rune")
            .is_some_and(|s| s.as_str() == kind.state_name())
}

fn facing_matches(view: &dyn View, master: Pos, layout: &[Rune], facing: Facing) -> Option<bool> {
    let mut unloaded = false;
    for rune in layout {
        match view.block(add(master, rotate(facing, rune.offset))) {
            None => unloaded = true,
            Some(cell) if !is_rune(&cell, rune.kind) => return Some(false),
            Some(_) => {}
        }
    }
    (!unloaded).then_some(true)
}

pub fn layout_check(view: &dyn View, master: Pos, layout: &[Rune]) -> Check {
    let mut unknown = false;
    for facing in FACINGS {
        match facing_matches(view, master, layout, facing) {
            Some(true) => return Check::Valid(facing),
            Some(false) => {}
            None => unknown = true,
        }
    }
    if unknown {
        Check::Unknown
    } else {
        Check::Broken
    }
}

pub fn crystal_power(meta: u8) -> u8 {
    match meta {
        0 => 1,
        1 => 2,
        _ => u8::MAX,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakMethod {
    Break,
    Explosion,
}

pub trait Ritual: Sync {
    fn id(&self) -> &'static str;

    fn layout(&self) -> &'static [Rune];

    fn activation_cost(&self) -> i32;

    fn refresh_cost(&self) -> i32;

    fn period(&self) -> u64 {
        1
    }

    fn crystal_level(&self) -> u8;

    fn initial_cooldown(&self) -> i32 {
        0
    }

    fn start(&self, _ctx: &mut Ctx<'_, '_>) -> bool {
        true
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>);

    fn broken(&self, _ctx: &mut Ctx<'_, '_>, _method: BreakMethod) {}
}

pub struct Entry {
    pub id: &'static str,
    pub key: &'static str,
    pub ritual: &'static dyn Ritual,
}

pub static REGISTRY: &[Entry] = &[
    Entry {
        id: "ritual_water",
        key: "AW001Water",
        ritual: &world::Water,
    },
    Entry {
        id: "ritual_lava",
        key: "AW002Lava",
        ritual: &world::Lava,
    },
    Entry {
        id: "ritual_green_grove",
        key: "AW003GreenGrove",
        ritual: &world::GreenGrove,
    },
    Entry {
        id: "ritual_magnetism",
        key: "AW009Magnetism",
        ritual: &world::Magnetism,
    },
    Entry {
        id: "ritual_item_routing",
        key: "AW035PhantomHands",
        ritual: &routing::Routing,
    },
    Entry {
        id: "ritual_regen",
        key: "AW014Regen",
        ritual: &mobs::Regeneration,
    },
    Entry {
        id: "ritual_containment",
        key: "AW005Containment",
        ritual: &mobs::Containment,
    },
    Entry {
        id: "ritual_high_jump",
        key: "AW008HighJump",
        ritual: &player::HighJump,
    },
    Entry {
        id: "ritual_speed",
        key: "AW011Speed",
        ritual: &player::Speed,
    },
    Entry {
        id: "ritual_condor",
        key: "AW018Condor",
        ritual: &player::Condor,
    },
    Entry {
        id: "ritual_interdiction",
        key: "AW004Interdiction",
        ritual: &wards::Interdiction,
    },
    Entry {
        id: "ritual_suffering",
        key: "AW013Suffering",
        ritual: &mobs::Suffering,
    },
    Entry {
        id: "ritual_feathered_knife",
        key: "AW015FeatheredKnife",
        ritual: &mobs::FeatheredKnife,
    },
    Entry {
        id: "ritual_crusher",
        key: "AW010Crusher",
        ritual: &world::Crusher,
    },
    Entry {
        id: "ritual_animal_growth",
        key: "AW012AnimalGrowth",
        ritual: &mobs::AnimalGrowth,
    },
    Entry {
        id: "ritual_expulsion",
        key: "AW021Expulsion",
        ritual: &wards::Expulsion,
    },
    Entry {
        id: "ritual_binding",
        key: "AW006Binding",
        ritual: &player::Binding,
    },
    Entry {
        id: "ritual_unbinding",
        key: "AW007Unbinding",
        ritual: &player::Unbinding,
    },
    Entry {
        id: "ritual_supression",
        key: "AW022Supression",
        ritual: &mobs::Suppression,
    },
    Entry {
        id: "ritual_falling_tower",
        key: "AW019FallingTower",
        ritual: &late::FallingTower,
    },
    Entry {
        id: "ritual_symmetry",
        key: "AW032Symmetry",
        ritual: &late::Symmetry,
    },
    Entry {
        id: "ritual_convocation",
        key: "AW031Convocation",
        ritual: &late::Convocation,
    },
    Entry {
        id: "ritual_stalling",
        key: "AW033Stalling",
        ritual: &late::Stalling,
    },
    Entry {
        id: "ritual_spawn_ward",
        key: "AW028SpawnWard",
        ritual: &wards::SpawnWard,
    },
    Entry {
        id: "ritual_veil_of_evil",
        key: "AW029VeilOfEvil",
        ritual: &wards::VeilOfEvil,
    },
    Entry {
        id: "ritual_sphere_island",
        key: "AW036SphereIsland",
        ritual: &build::SphereIsland,
    },
    Entry {
        id: "ritual_conduit",
        key: "AW025Conduit",
        ritual: &build::Conduit,
    },
    Entry {
        id: "ritual_zephyr",
        key: "AW023Zephyr",
        ritual: &tasks::Zephyr,
    },
    Entry {
        id: "ritual_harvest",
        key: "AW024Harvest",
        ritual: &tasks::Harvest,
    },
    Entry {
        id: "ritual_ellipsoid",
        key: "AW026Ellipsoid",
        ritual: &tasks::Ellipsoid,
    },
    Entry {
        id: "ritual_evaporation",
        key: "AW027Evaporation",
        ritual: &tasks::Evaporation,
    },
    Entry {
        id: "ritual_full_stomach",
        key: "AW030FullStomach",
        ritual: &tasks::FullStomach,
    },
    Entry {
        id: "ritual_crafting",
        key: "AW034Crafting",
        ritual: &tasks::Crafting,
    },
    Entry {
        id: "ritual_feathered_earth",
        key: "AW016FeatheredEarth",
        ritual: &earth::FeatheredEarth,
    },
    Entry {
        id: "ritual_gaia",
        key: "AW017Gaia",
        ritual: &gaia::Gaia,
    },
    Entry {
        id: "ritual_ballad_of_alchemy",
        key: "AW020BalladOfAlchemy",
        ritual: &ballad::Ballad,
    },
];

pub fn ritual_name(key: &str) -> &str {
    match key {
        "AW001Water" => "Ritual of the Full Spring",
        "AW002Lava" => "Serenade of the Nether",
        "AW003GreenGrove" => "Ritual of the Green Grove",
        "AW004Interdiction" => "Interdiction Ritual",
        "AW005Containment" => "Ritual of Containment",
        "AW006Binding" => "Ritual of Binding",
        "AW007Unbinding" => "Ritual of Unbinding",
        "AW008HighJump" => "Ritual of the High Jump",
        "AW009Magnetism" => "Ritual of Magnetism",
        "AW010Crusher" => "Ritual of the Crusher",
        "AW011Speed" => "Ritual of Speed",
        "AW012AnimalGrowth" => "Ritual of the Shepherd",
        "AW013Suffering" => "Well of Suffering",
        "AW014Regen" => "Ritual of Regeneration",
        "AW015FeatheredKnife" => "Ritual of the Feathered Knife",
        "AW016FeatheredEarth" => "Ritual of the Feathered Earth",
        "AW017Gaia" => "Ritual of Gaia's Transformation",
        "AW018Condor" => "Reverence of the Condor",
        "AW019FallingTower" => "Mark of the Falling Tower",
        "AW020BalladOfAlchemy" => "Ballad of Alchemy",
        "AW021Expulsion" => "Aura of Expulsion",
        "AW022Supression" => "Dome of Supression",
        "AW023Zephyr" => "Call of the Zephyr",
        "AW024Harvest" => "Reap of the Harvest Moon",
        "AW025Conduit" => "Cry of the Eternal Soul",
        "AW026Ellipsoid" => "Focus of the Ellipsoid",
        "AW027Evaporation" => "Song of Evaporation",
        "AW028SpawnWard" => "Ward of Sacrosanctity",
        "AW029VeilOfEvil" => "Veil of Evil",
        "AW030FullStomach" => "Requiem of the Satiated Stomach",
        "AW031Convocation" => "Convocation of the Damned",
        "AW032Symmetry" => "Symmetry of the Omega",
        "AW033Stalling" => "Duet of the Fused Souls",
        "AW034Crafting" => "Rhythm of the Beating Anvil",
        "AW035PhantomHands" => "Orchestra of the Phantom Hands",
        "AW036SphereIsland" => "Blood of the New Moon",
        other => other,
    }
}

pub fn find(id: &str) -> Option<&'static dyn Ritual> {
    REGISTRY.iter().find(|e| e.id == id).map(|e| e.ritual)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reagent {
    pub id: Name,
    pub amount: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Stone {
    pub ritual: Option<Name>,

    pub owner: Option<Owner>,

    pub active: bool,

    pub cooldown: i32,

    pub reagents: Vec<Reagent>,

    pub facing: Facing,

    #[serde(default)]
    pub var1: i32,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filled: Vec<Reagent>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<Pos>,

    #[serde(skip)]
    pub flood: Option<Flood>,
}

impl Stone {
    pub fn drain_reagent(&mut self, id: &str, amount: i32, do_drain: bool) -> bool {
        let reagents = &mut self.reagents;
        let Some(i) = reagents.iter().position(|r| r.id == id) else {
            return amount <= 0;
        };
        if reagents[i].amount < amount {
            return false;
        }
        if do_drain {
            reagents[i].amount -= amount;
            if reagents[i].amount == 0 {
                reagents.remove(i);
            }
        }
        true
    }
}

pub struct Ctx<'a, 'w> {
    pub world: &'a mut World<'w>,

    pub pos: Pos,

    pub owner: Owner,

    pub stone: &'a mut Stone,

    pub network: &'a mut SoulNetwork,

    pub config: &'a Config,
}

impl Ctx<'_, '_> {
    pub fn essence(&self) -> i32 {
        self.network.lp(self.owner)
    }

    pub fn syphon(&mut self, amount: i32) -> bool {
        self.network.syphon(self.owner, amount)
    }

    pub fn may_change(&mut self, pos: Pos) -> bool {
        self.world.view.may_change(self.owner, pos)
    }

    pub fn drain_reagent(&mut self, id: &str, amount: i32, do_drain: bool) -> bool {
        self.stone.drain_reagent(id, amount, do_drain)
    }

    pub fn scan(&mut self, min: Pos, max: Pos) -> Vec<(Pos, Cell)> {
        let found = self
            .world
            .cells_in(min, max, self.stone.cursor.unwrap_or(min));
        self.stone.cursor = found.next;
        found.cells
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    NoRitual,

    Stopped,

    CrystalTooLow,

    NoEssence,

    Resisted,

    MissingJar,

    Started,
}

pub fn activate(
    world: &mut World<'_>,
    pos: Pos,
    stone: &mut Stone,
    owner: Owner,
    crystal: u8,
    network: &mut SoulNetwork,
    config: &Config,
) -> Start {
    let found = REGISTRY
        .iter()
        .filter(|e| {
            !config
                .ritual_blacklist
                .get(ritual_name(e.key))
                .is_some_and(|off| *off)
        })
        .filter_map(
            |e| match layout_check(&*world.view, pos, e.ritual.layout()) {
                Check::Valid(facing) => Some((e.ritual, facing)),
                _ => None,
            },
        )
        .max_by_key(|(ritual, _)| ritual.layout().len());
    let Some((ritual, facing)) = found else {
        return Start::NoRitual;
    };

    let needed = if config.is_demon_ritual_creative_only && ritual.id() == late::Convocation.id() {
        10
    } else {
        ritual.crystal_level()
    };
    if crystal < needed {
        return Start::CrystalTooLow;
    }
    let cost = ritual.activation_cost();
    if network.lp(owner) < cost {
        return Start::NoEssence;
    }
    let started = {
        let mut ctx = Ctx {
            world: &mut *world,
            pos,
            owner,
            stone: &mut *stone,
            network: &mut *network,
            config,
        };
        ritual.start(&mut ctx)
    };
    if !started {
        return if ritual.id() == late::Convocation.id() {
            Start::MissingJar
        } else {
            Start::Resisted
        };
    }
    if !network.syphon(owner, cost) {
        return Start::Stopped;
    }
    stone.ritual = Some(ritual.id().to_owned());
    stone.owner = Some(owner);
    stone.active = true;
    stone.cooldown = ritual.initial_cooldown();
    stone.facing = facing;
    stone.var1 = 0;
    stone.cursor = None;
    Start::Started
}

fn stop(stone: &mut Stone) {
    stone.active = false;
    stone.ritual = None;
    stone.cursor = None;
    stone.flood = None;
}

pub fn run_stone(
    world: &mut World<'_>,
    pos: Pos,
    stone: &mut Stone,
    network: &mut SoulNetwork,
    powered: bool,
    config: &Config,
) {
    if !stone.active {
        return;
    }
    let (Some(owner), Some(ritual)) = (stone.owner, stone.ritual.as_deref().and_then(find)) else {
        stop(stone);
        return;
    };
    if world.tick.is_multiple_of(LAYOUT_PERIOD) {
        match layout_check(&*world.view, pos, ritual.layout()) {
            Check::Valid(_) => {}
            Check::Unknown => return,
            Check::Broken => {
                stop(stone);
                return;
            }
        }
    }
    if powered || !world.tick.is_multiple_of(ritual.period().max(1)) {
        return;
    }
    let mut ctx = Ctx {
        world: &mut *world,
        pos,
        owner,
        stone: &mut *stone,
        network: &mut *network,
        config,
    };
    ritual.tick(&mut ctx);
}

pub fn broken(
    world: &mut World<'_>,
    pos: Pos,
    stone: &mut Stone,
    network: &mut SoulNetwork,
    method: BreakMethod,
    config: &Config,
) {
    if !stone.active {
        return;
    }
    let (Some(owner), Some(ritual)) = (stone.owner, stone.ritual.as_deref().and_then(find)) else {
        return;
    };
    let mut ctx = Ctx {
        world,
        pos,
        owner,
        stone,
        network,
        config,
    };
    ritual.broken(&mut ctx, method);
}
