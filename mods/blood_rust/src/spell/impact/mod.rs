use std::collections::BTreeMap;

use crate::spell::chain::Paradigm;
use crate::spell::effect::{Element, Modifier, SpellEffect};
use crate::world::{Body, Cell, Class, Pos, World};

pub mod earth_melee;
pub mod earth_proj;
pub mod earth_self;
pub mod earth_tool;
pub mod fire_melee;
pub mod fire_proj;
pub mod fire_self;
pub mod fire_tool;
pub mod ice_melee;
pub mod ice_proj;
pub mod ice_self;
pub mod ice_tool;
pub mod simple_shot;
pub mod wind_melee;
pub mod wind_proj;
pub mod wind_self;
pub mod wind_tool;

pub struct Strike<'a> {
    pub effect: &'a SpellEffect,
    pub at: [f64; 3],
    pub body: Option<u32>,
    pub look: [f64; 3],
}

pub type Impact = fn(&Strike<'_>, &mut World<'_>);

const AIR: &str = "minecraft:air";

fn block_at(at: [f64; 3]) -> Pos {
    [
        java_round(at[0] - 0.5),
        at[1].floor() as i32,
        java_round(at[2] - 0.5),
    ]
}

fn java_round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}

fn cells_between(world: &mut World<'_>, min: Pos, max: Pos) -> BTreeMap<Pos, Cell> {
    world.cells_in(min, max, min).cells.into_iter().collect()
}

fn near(world: &World<'_>, at: [f64; 3], horiz: f64, vert: f64) -> Vec<Body> {
    world.view.bodies(
        [at[0] - 0.5 - horiz, at[1] - 0.5 - vert, at[2] - 0.5 - horiz],
        [at[0] + 0.5 + horiz, at[1] + 0.5 + vert, at[2] + 0.5 + horiz],
    )
}

fn caster_body(strike: &Strike<'_>, world: &World<'_>) -> Option<Body> {
    let id = strike.body?;
    near(world, strike.at, 1.0, 1.0)
        .into_iter()
        .find(|body| body.id == id)
}

pub(super) fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
}

fn compass(look: [f64; 3]) -> (i32, i32) {
    let [x, _, z] = look;
    let edge = (x * x + z * z).sqrt() / std::f64::consts::SQRT_2;
    if z > edge {
        (0, 1)
    } else if z < -edge {
        (0, -1)
    } else if x < -edge {
        (-1, 0)
    } else {
        (1, 0)
    }
}

const EYE: f64 = 1.62;

fn melee_hits(strike: &Strike<'_>, world: &World<'_>, radius: f64) -> Vec<Body> {
    let [x, y, z] = strike.at;
    let [lx, ly, lz] = strike.look;
    near(world, [x + lx, y + EYE + ly, z + lz], radius, radius)
        .into_iter()
        .filter(|body| Some(body.id) != strike.body)
        .collect()
}

fn centre(strike: &Strike<'_>, range: f64) -> Pos {
    let [x, y, z] = strike.at;
    let [lx, ly, lz] = strike.look;
    [
        (x + lx * range) as i32,
        (y + EYE + ly * range).floor() as i32,
        (z + lz * range) as i32,
    ]
}

fn cells_round(world: &mut World<'_>, poses: &[Pos]) -> BTreeMap<Pos, Cell> {
    let min = poses.iter().fold([i32::MAX; 3], |m, p| {
        [m[0].min(p[0]), m[1].min(p[1]), m[2].min(p[2])]
    });
    let max = poses.iter().fold([i32::MIN; 3], |m, p| {
        [m[0].max(p[0]), m[1].max(p[1]), m[2].max(p[2])]
    });
    cells_between(world, min, max)
}

const IMPACTS: &[((Element, Modifier, Paradigm), Impact)] = &[
    (
        (Element::Fire, Modifier::Default, Paradigm::SelfCast),
        fire_self::default,
    ),
    (
        (Element::Fire, Modifier::Offensive, Paradigm::SelfCast),
        fire_self::offensive,
    ),
    (
        (Element::Fire, Modifier::Defensive, Paradigm::SelfCast),
        fire_self::defensive,
    ),
    (
        (Element::Fire, Modifier::Environmental, Paradigm::SelfCast),
        fire_self::environmental,
    ),
    (
        (Element::Ice, Modifier::Default, Paradigm::SelfCast),
        ice_self::default,
    ),
    (
        (Element::Ice, Modifier::Offensive, Paradigm::SelfCast),
        ice_self::offensive,
    ),
    (
        (Element::Ice, Modifier::Defensive, Paradigm::SelfCast),
        ice_self::defensive,
    ),
    (
        (Element::Ice, Modifier::Environmental, Paradigm::SelfCast),
        ice_self::environmental,
    ),
    (
        (Element::Earth, Modifier::Default, Paradigm::SelfCast),
        earth_self::default,
    ),
    (
        (Element::Earth, Modifier::Offensive, Paradigm::SelfCast),
        earth_self::offensive,
    ),
    (
        (Element::Earth, Modifier::Defensive, Paradigm::SelfCast),
        earth_self::defensive,
    ),
    (
        (Element::Earth, Modifier::Environmental, Paradigm::SelfCast),
        earth_self::environmental,
    ),
    (
        (Element::Wind, Modifier::Default, Paradigm::SelfCast),
        wind_self::default,
    ),
    (
        (Element::Wind, Modifier::Offensive, Paradigm::SelfCast),
        wind_self::offensive,
    ),
    (
        (Element::Wind, Modifier::Defensive, Paradigm::SelfCast),
        wind_self::defensive,
    ),
    (
        (Element::Wind, Modifier::Environmental, Paradigm::SelfCast),
        wind_self::environmental,
    ),
    (
        (Element::Fire, Modifier::Default, Paradigm::Melee),
        fire_melee::default,
    ),
    (
        (Element::Fire, Modifier::Offensive, Paradigm::Melee),
        fire_melee::offensive,
    ),
    (
        (Element::Fire, Modifier::Defensive, Paradigm::Melee),
        fire_melee::defensive,
    ),
    (
        (Element::Fire, Modifier::Environmental, Paradigm::Melee),
        fire_melee::environmental,
    ),
    (
        (Element::Ice, Modifier::Offensive, Paradigm::Melee),
        ice_melee::offensive,
    ),
    (
        (Element::Ice, Modifier::Defensive, Paradigm::Melee),
        ice_melee::defensive,
    ),
    (
        (Element::Ice, Modifier::Default, Paradigm::Melee),
        ice_melee::default,
    ),
    (
        (Element::Ice, Modifier::Environmental, Paradigm::Melee),
        ice_melee::environmental,
    ),
    (
        (Element::Earth, Modifier::Offensive, Paradigm::Melee),
        earth_melee::offensive,
    ),
    (
        (Element::Earth, Modifier::Defensive, Paradigm::Melee),
        earth_melee::defensive,
    ),
    (
        (Element::Earth, Modifier::Default, Paradigm::Melee),
        earth_melee::default,
    ),
    (
        (Element::Earth, Modifier::Environmental, Paradigm::Melee),
        earth_melee::environmental,
    ),
    (
        (Element::Wind, Modifier::Default, Paradigm::Melee),
        wind_melee::default,
    ),
    (
        (Element::Wind, Modifier::Defensive, Paradigm::Melee),
        wind_melee::defensive,
    ),
    (
        (Element::Wind, Modifier::Offensive, Paradigm::Melee),
        wind_melee::offensive,
    ),
    (
        (Element::Wind, Modifier::Environmental, Paradigm::Melee),
        wind_melee::environmental,
    ),
];

pub fn lookup(element: Element, modifier: Modifier, paradigm: Paradigm) -> Option<Impact> {
    IMPACTS
        .iter()
        .find(|(key, _)| *key == (element, modifier, paradigm))
        .map(|(_, impact)| *impact)
}
