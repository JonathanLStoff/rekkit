use std::collections::BTreeMap;

use rekkit_core::side::Direction;
use serde::{Deserialize, Deserializer, Serialize};

use super::effect::{Element, Modifier, SpellEffect};
use super::impact::{earth_tool, fire_tool, ice_tool, wind_tool};
use super::paradigm::Caster;
use crate::world::{Act, Body, Cell, Pos, World};

const AIR: &str = "minecraft:air";
const WATER: &str = "minecraft:water";
const FLOWING_WATER: &str = "minecraft:flowing_water";
const ICE: &str = "minecraft:ice";
const SNOW: &str = "minecraft:snow";

type ClassName = &'static str;

fn class_name<'de, D: Deserializer<'de>>(input: D) -> Result<ClassName, D::Error> {
    let name = String::deserialize(input)?;
    ["pickaxe", "shovel", "axe"]
        .into_iter()
        .find(|class| *class == name)
        .ok_or_else(|| serde::de::Error::custom("unknown tool class"))
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tier {
    #[serde(deserialize_with = "class_name")]
    pub class: ClassName,
    pub level: i32,
    pub dig: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mine {
    pub class: Option<&'static str>,
    pub level: i32,
    pub material: Option<&'static str>,
    pub tool_free: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpell {
    pub tiers: [Tier; 3],

    pub damage: f32,

    pub crit: f32,

    pub duration: i32,

    pub silk_touch: bool,

    pub effects: Vec<SpellEffect>,
}

impl ToolSpell {
    pub fn level(&self, class: Option<&str>) -> i32 {
        class
            .and_then(|c| self.tiers.iter().find(|t| t.class == c))
            .map_or(-1, |t| t.level)
    }
}

pub struct Parts {
    pub tiers: [Tier; 3],
    pub damage: BTreeMap<&'static str, f32>,
    pub crit: BTreeMap<&'static str, f32>,
    pub duration: BTreeMap<&'static str, i32>,
    pub silk_touch: bool,
}

fn tier(class: &'static str) -> Tier {
    Tier {
        class,
        level: -1,
        dig: 1.0,
    }
}

pub fn set_tier(parts: &mut Parts, index: usize, effect: &SpellEffect) {
    let dig = match effect.levels.power {
        1 => 9.0,
        2 => 12.0,
        3 => 16.0,
        4 => 21.0,
        5 => 27.0,
        _ => 7.0,
    };
    let class = parts.tiers[index].class;
    parts.tiers[index] = Tier {
        class,
        level: i32::from(effect.levels.potency) + 2,
        dig,
    };
}

type Setup = fn(&SpellEffect, &mut Parts);

fn setup_part(element: Element, modifier: Modifier) -> Option<Setup> {
    Some(match (element, modifier) {
        (Element::Earth, Modifier::Default) => earth_tool::setup_default,
        (Element::Earth, Modifier::Defensive) => earth_tool::setup_defensive,
        (Element::Fire, Modifier::Defensive) => fire_tool::setup_defensive,
        (Element::Ice, Modifier::Default) => ice_tool::setup_default,
        (Element::Ice, Modifier::Offensive) => ice_tool::setup_offensive,
        (Element::Ice, Modifier::Environmental) => ice_tool::setup_environmental,
        (Element::Wind, Modifier::Default) => wind_tool::setup_default,
        _ => return None,
    })
}

pub fn build(effects: &[SpellEffect]) -> ToolSpell {
    let mut parts = Parts {
        tiers: [tier("pickaxe"), tier("shovel"), tier("axe")],
        damage: BTreeMap::from([("default", 5.0)]),
        crit: BTreeMap::new(),
        duration: BTreeMap::from([("default", 2400)]),
        silk_touch: false,
    };
    for effect in effects {
        if let Some(setup) = setup_part(effect.element, effect.modifier) {
            setup(effect, &mut parts);
        }
    }
    ToolSpell {
        tiers: parts.tiers,
        damage: parts.damage.values().sum(),
        crit: parts.crit.values().sum::<f32>() / 100.0,
        duration: parts.duration.values().sum(),
        silk_touch: parts.silk_touch,
        effects: effects.to_vec(),
    }
}

type OnHit = fn(&SpellEffect, &Caster, &Body, &mut World<'_>);

fn hit_part(element: Element, modifier: Modifier) -> Option<OnHit> {
    Some(match (element, modifier) {
        (Element::Fire, Modifier::Offensive) => fire_tool::hit_offensive,
        (Element::Ice, Modifier::Default) => ice_tool::hit_default,
        (Element::Wind, Modifier::Defensive) => wind_tool::hit_defensive,
        (Element::Wind, Modifier::Offensive) => wind_tool::hit_offensive,
        _ => return None,
    })
}

pub fn hit(tool: &ToolSpell, caster: &Caster, body: &Body, world: &mut World<'_>) {
    strike(tool, caster, body, world);
    let mut amount = tool.damage;
    if world.view.random() < f64::from(tool.crit) {
        amount *= 1.75;
    }
    world.act(Act::Hurt {
        body: body.id,
        amount,
        cause: "player",
        by: Some(caster.body),
    });
    strike(tool, caster, body, world);
}

fn strike(tool: &ToolSpell, caster: &Caster, body: &Body, world: &mut World<'_>) {
    for effect in &tool.effects {
        if let Some(on_hit) = hit_part(effect.element, effect.modifier) {
            on_hit(effect, caster, body, world);
        }
    }
}

pub fn summon(tool: &ToolSpell, caster: &Caster, world: &mut World<'_>) {
    for effect in &tool.effects {
        if (effect.element, effect.modifier) == (Element::Ice, Modifier::Defensive) {
            ice_tool::summon_defensive(effect, caster, world);
            freeze_area(effect, caster, world);
        }
    }
}

fn freeze_area(effect: &SpellEffect, caster: &Caster, world: &mut World<'_>) {
    let power = i32::from(effect.levels.power);
    let (horiz, vert) = (2 * power + 2, 3 * power + 2);
    let [x, y, z] = caster.at.map(|v| v as i32);
    let min = [x - horiz, y - vert, z - horiz];
    let max = [x + horiz, y + vert, z + horiz];
    for (pos, cell) in world.cells_in(min, max, min).cells {
        let frozen = matches!(cell.id.as_str(), WATER | FLOWING_WATER);
        if frozen {
            world.set(pos, ICE);
        }
        let above = [pos[0], pos[1] + 1, pos[2]];
        let solid = frozen || world.view.solid_face(pos, Direction::Up);
        if solid && world.view.block(above).is_some_and(|c| c.id == AIR) {
            world.set(above, SNOW);
        }
    }
}

pub struct Dig<'a> {
    pub caster: &'a Caster,
    pub at: Pos,
    pub side: u8,
    pub hardness: f32,
    pub mine: &'a dyn Fn(Pos) -> Mine,
}

type AfterBreak = fn(&SpellEffect, &Dig<'_>, &mut World<'_>) -> u32;

fn after_break_part(element: Element, modifier: Modifier) -> Option<AfterBreak> {
    Some(match (element, modifier) {
        (Element::Fire, Modifier::Environmental) => fire_tool::magma,
        (Element::Wind, Modifier::Environmental) => wind_tool::collect,
        _ => return None,
    })
}

fn keeps_drops(tool: &ToolSpell, id: &str) -> bool {
    let offensive = tool
        .effects
        .iter()
        .any(|e| (e.element, e.modifier) == (Element::Earth, Modifier::Offensive));
    !offensive || !earth_tool::is_mundane(id)
}

pub fn cut(
    tool: &ToolSpell,
    dig: &Dig<'_>,
    pos: Pos,
    cell: &Cell,
    world: &mut World<'_>,
) -> Option<bool> {
    if cell.id == AIR {
        return None;
    }
    let mine = (dig.mine)(pos);
    let tier = tool.level(mine.class);
    let needs = if mine.class.is_some() && tier != -1 {
        mine.level
    } else {
        -1
    };
    if needs > tier || cell.hardness < 0.0 || cell.hardness - 1.5 > dig.hardness {
        return None;
    }
    let effective = mine.tool_free || (mine.material.is_some() && tier >= mine.level);
    let drops = effective && keeps_drops(tool, &cell.id);
    let smelts = tool
        .effects
        .iter()
        .any(|e| (e.element, e.modifier) == (Element::Fire, Modifier::Default));
    world.act(if drops && smelts {
        Act::BreakSmelt { pos }
    } else {
        Act::Break { pos, drops }
    });
    Some(effective)
}

pub fn break_block(
    tool: &ToolSpell,
    caster: &Caster,
    at: Pos,
    side: u8,
    mine: &dyn Fn(Pos) -> Mine,
    world: &mut World<'_>,
) -> u32 {
    let Some(cell) = world.view.block(at) else {
        return 0;
    };
    let dig = Dig {
        caster,
        at,
        side,
        hardness: cell.hardness,
        mine,
    };
    if cut(tool, &dig, at, &cell, world) != Some(true) {
        return 0;
    }
    for effect in &tool.effects {
        if (effect.element, effect.modifier) == (Element::Earth, Modifier::Environmental) {
            earth_tool::dig_area(tool, effect, &dig, world);
        }
    }
    let mut cost = 0;
    for effect in &tool.effects {
        if let Some(after) = after_break_part(effect.element, effect.modifier) {
            cost += after(effect, &dig, world);
        }
    }
    cost
}
