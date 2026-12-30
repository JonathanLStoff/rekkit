use super::stats::Potion;

pub const SEARCH_EVERY: u32 = 20;

pub const RANGE: f64 = 10.5;

pub const REACH: f64 = 4.0;

const ROAM: f64 = 16.0;
const NEAR: f64 = 1.0;
const FAR: f64 = 60.0;

const PUSH: f64 = 0.1;

const DRAG: f64 = 0.91;
const BODY_DRAG: f64 = 0.98;

pub const CRY: (&str, f32) = ("minecraft:entity.ghast.shoot", 10.0);

pub const RETORT: (f64, i32, i32) = (1.0 / 200.0, 100, 1);
const WINDUP: i32 = 10;
const REARM: i32 = -40;

pub fn charge(counter: i32, sees: bool, distance: f64) -> (i32, bool) {
    if !sees {
        (if counter > 0 { counter - 1 } else { counter }, false)
    } else if distance >= REACH {
        (counter, false)
    } else if counter + 1 >= WINDUP {
        (REARM, true)
    } else {
        (counter + 1, false)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Flight {
    pub counter: i32,

    pub target: Option<u32>,

    pub waypoint: [f64; 3],

    pub course: i32,
}

pub fn roam(at: [f64; 3], mut random: impl FnMut() -> f64) -> [f64; 3] {
    at.map(|v| v + (random() * 2.0 - 1.0) * ROAM)
}

pub fn spent(distance: f64) -> bool {
    !(NEAR..=FAR).contains(&distance)
}

pub fn push(speed: [f64; 3], line: [f64; 3], length: f64) -> [f64; 3] {
    [0, 1, 2].map(|a| speed[a] + line[a] / length * PUSH)
}

pub fn even_drag(up: f64) -> f64 {
    up * DRAG / BODY_DRAG
}

pub fn steps(line: [f64; 3], distance: f64) -> impl Iterator<Item = [f64; 3]> {
    let length = line.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0e-6);
    (1..)
        .map(f64::from)
        .take_while(move |i| *i < distance)
        .map(move |i| line.map(|v| v / length * i))
}

pub fn effect_id(potion: &Potion) -> &'static str {
    match potion {
        Potion::Inhibit => "blood_magic:inhibit",
        Potion::Drowning => "blood_magic:drowning",
        Potion::Vanilla("field_76421_d") => "minecraft:slowness",
        Potion::Vanilla("field_76436_u") => "minecraft:poison",
        Potion::Vanilla("field_76439_r") => "minecraft:night_vision",
        Potion::Vanilla("field_76440_q") => "minecraft:blindness",
        Potion::Vanilla(other) => other,
    }
}
