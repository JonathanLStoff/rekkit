use super::chain::Paradigm;
use super::cost::effect_cost;
use super::effect::SpellEffect;

pub fn default_cost(paradigm: Paradigm) -> i32 {
    match paradigm {
        Paradigm::Projectile => 50,
        Paradigm::SelfCast => 100,
        Paradigm::Melee => 0,
        Paradigm::Tool => 100,
    }
}

pub fn total_cost(paradigm: Paradigm, effects: &[SpellEffect]) -> i32 {
    if effects.is_empty() {
        return default_cost(paradigm);
    }
    let sum = effects.iter().fold(0_i32, |sum, effect| {
        let levels = effect.levels;
        sum.wrapping_add(effect_cost(
            paradigm,
            effect.element,
            effect.modifier,
            levels.power,
            levels.cost,
            levels.potency,
        ))
    });
    (f64::from(sum) * (effects.len() as f64).sqrt()) as i32
}
