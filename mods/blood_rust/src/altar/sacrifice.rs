use crate::altar::tank::AltarTank;
use crate::altar::upgrades::Multipliers;

pub const SOUL_FRAY_TICKS: i32 = 400;

const INCENSE_SCALE: f32 = 0.001;

pub fn self_sacrifice(health: f32, max: f32, incense: f32, frayed: bool) -> Option<(i32, f32)> {
    let left = max / 10.0;
    if frayed || incense < 0.0 || health <= left {
        return None;
    }
    let lp = (health - left) * 100.0 * (1.0 + incense * INCENSE_SCALE);
    Some((lp as i32, left))
}

fn capped(room: i32, gain: f32) -> i32 {
    (room as f32).min(gain) as i32
}

impl AltarTank {
    pub fn sacrificial_dagger_call(&mut self, amount: i32, is_sacrifice: bool, mult: &Multipliers) {
        if !is_sacrifice && self.lockdown > 0 {
            let gain = (1.0 + mult.self_sacrifice) * amount as f32;
            self.input += capped(self.buffer_capacity - self.input, gain);
        } else {
            let rate = if is_sacrifice {
                mult.sacrifice
            } else {
                mult.self_sacrifice
            };
            let gain = (1.0 + rate) * amount as f32;
            self.main += capped(self.capacity - self.main, gain);
        }
    }
}
