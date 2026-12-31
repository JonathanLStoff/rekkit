use serde::{Deserialize, Serialize};

const DURATION_FACTOR: f64 = 2.6666667_f32 as f64;

const INSTANT: [&str; 2] = ["minecraft:instant_health", "minecraft:instant_damage"];

const COMBINED: [(&str, &str, &str); 1] = [(
    "minecraft:speed",
    "minecraft:regeneration",
    "blood_rust:flame_cloak",
)];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlaskEffect {
    pub effect: String,

    pub tick_duration: i32,

    pub concentration: i32,

    pub duration_factor: i32,
}

impl FlaskEffect {
    pub fn duration(&self) -> i32 {
        if INSTANT.contains(&self.effect.as_str()) {
            return 1;
        }
        let scaled = f64::from(self.tick_duration)
            * 0.5_f64.powi(self.concentration)
            * DURATION_FACTOR.powi(self.duration_factor);
        scaled as i32
    }

    pub fn amplifier(&self) -> i32 {
        self.concentration
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Flask {
    pub effects: Vec<FlaskEffect>,
    pub throwable: bool,
}

pub fn ingredient(item: &str) -> Option<(&'static str, i32)> {
    Some(match item {
        "minecraft:ghast_tear" => ("minecraft:regeneration", 450),
        "minecraft:golden_carrot" => ("minecraft:night_vision", 2400),
        "minecraft:magma_cream" => ("minecraft:fire_resistance", 2400),
        "minecraft:water_bucket" => ("minecraft:water_breathing", 2400),
        "minecraft:sugar" => ("minecraft:speed", 2400),
        "minecraft:glistering_melon_slice" => ("minecraft:instant_health", 2400),
        "minecraft:spider_eye" => ("minecraft:poison", 450),
        "minecraft:ink_sac" => ("minecraft:blindness", 450),
        "minecraft:fermented_spider_eye" => ("minecraft:weakness", 450),
        "minecraft:blaze_powder" => ("minecraft:strength", 2400),
        "minecraft:clay_ball" => ("minecraft:slowness", 450),
        "minecraft:redstone" => ("minecraft:haste", 2400),
        "blood_rust:aether" => ("minecraft:jump_boost", 2400),
        "blood_rust:water_bottle" => ("blood_rust:drowning", 450),
        "minecraft:glass_bottle" => ("minecraft:invisibility", 2400),
        "minecraft:diamond" => ("minecraft:resistance", 2400),
        "minecraft:poisonous_potato" => ("minecraft:saturation", 2),
        "blood_rust:demon_blood_shard" => ("minecraft:health_boost", 4800),
        "blood_rust:weak_blood_shard" => ("minecraft:absorption", 4800),
        "blood_rust:terrae" => ("blood_rust:boost", 1200),
        "minecraft:feather" => ("blood_rust:flight", 1200),
        "minecraft:arrow" => ("blood_rust:reciprocation", 1200),
        "minecraft:ender_pearl" => ("blood_rust:planar_binding", 1200),
        "minecraft:soul_sand" => ("blood_rust:soul_fray", 1200),
        "blood_rust:runic_plate" => ("blood_rust:soul_harden", 1200),
        "minecraft:slime_ball" => ("blood_rust:deaf", 1200),
        _ => return None,
    })
}

pub fn combine_effects(a: &FlaskEffect, b: &FlaskEffect) -> Option<FlaskEffect> {
    let (_, _, result) = COMBINED.iter().find(|(x, y, _)| {
        (a.effect == *x && b.effect == *y) || (a.effect == *y && b.effect == *x)
    })?;
    let scaled =
        |e: &FlaskEffect| f64::from(e.tick_duration) * DURATION_FACTOR.powi(e.duration_factor);
    Some(FlaskEffect {
        effect: (*result).to_owned(),
        tick_duration: ((scaled(a) + scaled(b)) / 2.0) as i32,
        concentration: (a.concentration + b.concentration) / 2,
        duration_factor: 0,
    })
}

impl Flask {
    pub fn add_ingredient(&self, item: &str) -> Option<Flask> {
        let (effect, tick_duration) = ingredient(item)?;
        if self.effects.iter().any(|e| e.effect == effect) {
            return None;
        }
        let mut next = self.clone();
        next.effects.push(FlaskEffect {
            effect: effect.to_owned(),
            tick_duration,
            concentration: 0,
            duration_factor: 0,
        });
        Some(next)
    }

    pub fn strengthen(&self, effect: &str, level: i32) -> Option<Flask> {
        self.edit(effect, |e| e.concentration = level)
    }

    pub fn lengthen(&self, effect: &str, level: i32) -> Option<Flask> {
        self.edit(effect, |e| e.duration_factor = level)
    }

    pub fn make_throwable(&self) -> Option<Flask> {
        if self.throwable {
            return None;
        }
        Some(Flask {
            throwable: true,
            ..self.clone()
        })
    }

    pub fn combine(&self) -> Option<Flask> {
        for (i, a) in self.effects.iter().enumerate() {
            for (j, b) in self.effects.iter().enumerate() {
                if let Some(result) = combine_effects(a, b) {
                    let mut effects: Vec<FlaskEffect> = self
                        .effects
                        .iter()
                        .enumerate()
                        .filter(|(k, _)| *k != i && *k != j)
                        .map(|(_, e)| e.clone())
                        .collect();
                    effects.push(result);
                    return Some(Flask {
                        effects,
                        throwable: self.throwable,
                    });
                }
            }
        }
        None
    }

    fn edit(&self, effect: &str, change: impl Fn(&mut FlaskEffect)) -> Option<Flask> {
        let mut next = self.clone();
        let held = next.effects.iter_mut().find(|e| e.effect == effect)?;
        change(held);
        Some(next)
    }
}
