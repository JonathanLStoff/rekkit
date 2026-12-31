use std::f64::consts::PI;

use super::chain::Paradigm;
use super::effect::{Element, Modifier, SpellEffect};
use super::impact::{lookup, Strike};
use crate::world::World;

pub struct Caster {
    pub body: u32,
    pub at: [f64; 3],
    pub look: [f64; 3],
}

pub fn look_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let yaw = -f64::from(yaw).to_radians() - PI;
    let pitch = -f64::from(pitch).to_radians();
    let horizontal = -pitch.cos();
    [yaw.sin() * horizontal, pitch.sin(), yaw.cos() * horizontal]
}

pub fn cast_order(paradigm: Paradigm, effects: &[SpellEffect]) -> Vec<SpellEffect> {
    match paradigm {
        Paradigm::SelfCast => effects.repeat(2),
        Paradigm::Melee => {
            let (mut bodies, on_world): (Vec<SpellEffect>, Vec<SpellEffect>) = effects
                .iter()
                .copied()
                .partition(|effect| acts_on_bodies(effect.element, effect.modifier));
            bodies.extend(on_world);
            bodies
        }

        Paradigm::Projectile | Paradigm::Tool => Vec::new(),
    }
}

pub fn run(
    effect: &SpellEffect,
    paradigm: Paradigm,
    caster: &Caster,
    world: &mut World<'_>,
) -> bool {
    let Some(impact) = lookup(effect.element, effect.modifier, paradigm) else {
        return false;
    };
    let strike = Strike {
        effect,
        at: caster.at,
        body: Some(caster.body),
        look: caster.look,
    };
    impact(&strike, world);
    true
}

fn acts_on_bodies(element: Element, modifier: Modifier) -> bool {
    matches!(
        (element, modifier),
        (Element::Fire, Modifier::Default | Modifier::Offensive)
            | (
                Element::Ice,
                Modifier::Default | Modifier::Offensive | Modifier::Environmental
            )
            | (
                Element::Wind,
                Modifier::Default | Modifier::Offensive | Modifier::Defensive
            )
    )
}
