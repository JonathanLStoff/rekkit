use super::chain::Paradigm;
use super::effect::{Element, Modifier};

pub fn effect_cost(
    paradigm: Paradigm,
    element: Element,
    modifier: Modifier,
    power: u8,
    cost: u8,
    potency: u8,
) -> i32 {
    use Element::*;
    use Paradigm::*;

    let p = f64::from(power);
    let q = f64::from(potency);
    let pf = f32::from(power);
    let qf = f32::from(potency);
    let d = 0.85_f64.powf(f64::from(cost));

    match (paradigm, modifier, element) {
        (Melee, Modifier::Default, Fire) => (25.0 * (1.2 * q + 1.0) * (2.5 * p + 2.0) * d) as i32,
        (Melee, Modifier::Default, Ice) => (250.0 * (q + 1.0) * (1.5 * p + 1.0) * d) as i32,
        (Melee, Modifier::Default, Earth) => {
            (50.0 * (1.5 * q + 1.0).powf(3.0) * (0.5 * p + 1.0) * d) as i32
        }
        (Melee, Modifier::Default, Wind) => (350.0 * (q + 1.0) * (1.2 * p + 1.0) * d) as i32,
        (Melee, Modifier::Defensive, Fire) => (30.0 * (1.5 * q + 1.0) * (3.0 * p + 1.0) * d) as i32,
        (Melee, Modifier::Defensive, Ice) => {
            (50.0 * (0.5 * q + 1.0) * (0.7 * p + 1.0) * (0.5 * p + 1.0) * d) as i32
        }
        (Melee, Modifier::Defensive, Earth) => {
            (5.0 * (1.2 * p + 1.0)
                * (f64::from(0.33333334_f32) * q.powf(2.0) + 2.0 + f64::from(0.5_f32 * qf))
                * d) as i32
        }
        (Melee, Modifier::Defensive, Wind) => (150.0 * (q + 1.0) * (0.7 * p + 1.0) * d) as i32,
        (Melee, Modifier::Environmental, Fire) => {
            (25.0 * (1.5 * p + 1.0).powf(3.0) * (0.25 * p + 1.0) * d) as i32
        }
        (Melee, Modifier::Environmental, Ice) => (20.0 * (0.5 * q + 1.0) * d) as i32,
        (Melee, Modifier::Environmental, Earth) => {
            (500.0 * (2.0 * q + 1.0).powf(3.0) * (0.25 * p + 1.0) * d) as i32
        }
        (Melee, Modifier::Environmental, Wind) => (100.0 * (q + 1.0) * (0.7 * p + 1.0) * d) as i32,
        (Melee, Modifier::Offensive, Fire) => (500.0 * (1.0 + q) * (p + 1.0) * d) as i32,
        (Melee, Modifier::Offensive, Ice) => (40.0 * (1.5 * q + 1.0) * 1.5_f64.powf(p) * d) as i32,
        (Melee, Modifier::Offensive, Earth) => {
            (20.0 * (1.5 * p + 1.0).powf(3.0) * (0.25 * p + 1.0) * d) as i32
        }
        (Melee, Modifier::Offensive, Wind) => (250.0 * (q + 1.0) * (0.7 * p + 1.0) * d) as i32,

        (Projectile, Modifier::Default, Fire) => {
            ((5.0 * (1.5 * p + 1.0).powf(2.0) * (1.5 * q + 1.0) + q * 15.0) * d) as i32
        }
        (Projectile, Modifier::Default, Ice) => (30.0 * (q + 1.0) * d) as i32,
        (Projectile, Modifier::Default, Earth) => {
            (10.0 * ((0.5 * p + 1.0) * 2.0 + 1.0).powf(3.0) * d) as i32
        }
        (Projectile, Modifier::Default, Wind) => (100.0 * (q + 1.0) * d) as i32,
        (Projectile, Modifier::Defensive, Fire) => {
            (25.0 * (p + 1.0).powf(2.0) * (q + 1.0) * d) as i32
        }
        (Projectile, Modifier::Defensive, Ice) => (75.0 * (2.0 * p + 1.0) * (q + 1.0) * d) as i32,
        (Projectile, Modifier::Defensive, Earth) => {
            (3.0 * (2.0 * p + 1.0).powf(2.0) * (2.0 * q + 1.0) * d) as i32
        }

        (Projectile, Modifier::Defensive, Wind) => 100 * (i32::from(potency) + 1),
        (Projectile, Modifier::Environmental, Fire) => {
            (75.0 * (0.5 * p + 1.0) * (0.5 * q + 1.0) * d) as i32
        }
        (Projectile, Modifier::Environmental, Ice) => {
            (200.0 * (2.0 * p + 1.0) * (2.0 * q + 1.0) * d) as i32
        }
        (Projectile, Modifier::Environmental, Earth) => {
            (20.0 * (0.1 * (q + 1.0)) * 3.47_f64.powf(q) * d) as i32
        }
        (Projectile, Modifier::Environmental, Wind) => (50.0 * (p + 1.0) * (q + 1.0) * d) as i32,
        (Projectile, Modifier::Offensive, Fire) => {
            (10.0 * (1.3 * p + 1.0).powf(2.0) * (1.5 * q + 1.0) * d) as i32
        }
        (Projectile, Modifier::Offensive, Ice) => (60.0 * (p + 1.0) * (3.0 * q + 1.0) * d) as i32,
        (Projectile, Modifier::Offensive, Earth) => {
            (10.0 * (1.5 * q + 1.0) * (p + 1.0).powf(2.0) * d) as i32
        }
        (Projectile, Modifier::Offensive, Wind) => (100.0 * (0.5 * q + 1.0) * (p + 1.0) * d) as i32,

        (SelfCast, Modifier::Default, Fire) => 10 * ((10.0 * 1.5_f64.powf(p + 1.5 * q) * d) as i32),
        (SelfCast, Modifier::Default, Ice) => (20.0 * (p + 1.0) * d) as i32,
        (SelfCast, Modifier::Default, Earth) => {
            (20.0 * (1.5 * p + 1.0).powf(2.0) * (2.0 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Default, Wind) => (100.0 * d) as i32,
        (SelfCast, Modifier::Defensive, Fire) => {
            (25.0 * (3.0 * q + 1.0) * (2.0 * p + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Defensive, Ice) => {
            (200.0 * (3.0 * p + 1.0) * (2.0 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Defensive, Earth) => {
            (750.0 * (1.1 * p + 1.0) * (0.5 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Defensive, Wind) => {
            (500.0 * (0.7 * p + 1.0) * (0.8 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Environmental, Fire) => {
            ((15.0 * 1.7_f64.powf(p) + 10.0 * q.powf(1.8)) * d) as i32
        }
        (SelfCast, Modifier::Environmental, Ice) => {
            (10.0 * (1.5 * q + 1.0) * (3.0 * p + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Environmental, Earth) => {
            (250.0 * (1.2 * q + 1.0) * (3.0 * p + 2.5) * d) as i32
        }
        (SelfCast, Modifier::Environmental, Wind) => {
            (500.0 * (0.7 * p + 1.0) * (0.2 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Offensive, Fire) => {
            (300.0 * (3.0 * p + 1.0) * (2.0 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Offensive, Ice) => {
            (100.0 * (2.0 * p + 1.0) * (2.0 * q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Offensive, Earth) => {
            (10.0 * (2.0 * p + 1.0).powf(2.0) * (q + 1.0) * d) as i32
        }
        (SelfCast, Modifier::Offensive, Wind) => (100.0 * (0.5 * p + 1.0) * d) as i32,

        (Tool, Modifier::Default, Fire) => 1000,
        (Tool, Modifier::Default, Ice) => {
            (f64::from(500.0_f32 * (1.0 + pf * 0.3) * (1.0 + qf * 0.1)) * d) as i32
        }
        (Tool, Modifier::Default, Earth) | (Tool, Modifier::Defensive, Earth) => {
            (f64::from(1000.0_f32 * (1.0 + qf * 0.1) * (1.0 + pf * 0.2)) * d) as i32
        }
        (Tool, Modifier::Default, Wind) => {
            (f64::from(1000.0_f32 * (1.0 + qf * 0.1) * (1.0 + pf * 0.2)) * d) as i32
        }
        (Tool, Modifier::Defensive, Fire) => {
            (f64::from(500.0_f32 * (1.0 + pf * 0.5) * (1.0 + qf)) * d) as i32
        }
        (Tool, Modifier::Defensive, Ice) => (500.0 * (1.0 + p * 0.2) * (1.0 + q * 0.5) * d) as i32,
        (Tool, Modifier::Defensive, Wind) => {
            (f64::from(150.0_f32 * (1.0 + pf * 0.4) * (1.0 + qf * 0.3)) * d) as i32
        }
        (Tool, Modifier::Environmental, Fire) => 0,
        (Tool, Modifier::Environmental, Ice) => (1000.0 * d) as i32,
        (Tool, Modifier::Environmental, Earth) => {
            (10.0 * (1.0 + q * 0.8) * (1.5 * p + 3.0).powf(2.0) * d) as i32
        }
        (Tool, Modifier::Environmental, Wind) => (150.0 * (1.0 + p) * d) as i32,
        (Tool, Modifier::Offensive, Fire) | (Tool, Modifier::Offensive, Ice) => {
            (f64::from(1000.0_f32 * (1.0 + pf * 0.3) * (1.0 + qf * 0.2)) * d) as i32
        }
        (Tool, Modifier::Offensive, Earth) => 1000,
        (Tool, Modifier::Offensive, Wind) => 0,
    }
}
