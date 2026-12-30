use crate::altar::upgrades::{fit, Multipliers};

pub fn syphon_period(acceleration: u32) -> u64 {
    (20i64 - i64::from(acceleration)).max(1) as u64
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AltarTank {
    pub main: i32,

    pub input: i32,

    pub output: i32,

    pub capacity: i32,

    pub buffer_capacity: i32,

    pub lockdown: i32,
}

impl AltarTank {
    pub fn new(mult: &Multipliers) -> Self {
        let mut tank = Self::default();
        tank.resize(mult);
        tank
    }

    pub fn resize(&mut self, mult: &Multipliers) {
        self.capacity = mult.capacity_lp();
        self.buffer_capacity = mult.buffer_capacity();
        self.main = fit(self.main, self.capacity);
        self.input = fit(self.input, self.buffer_capacity);
        self.output = fit(self.output, self.buffer_capacity);
    }

    pub fn fill(&mut self, amount: i32) -> i32 {
        let taken = amount.min(self.buffer_capacity - self.input).max(0);
        self.input += taken;
        taken
    }

    pub fn drain(&mut self, max: i32) -> i32 {
        let taken = max.min(self.output).max(0);
        self.output -= taken;
        taken
    }

    pub fn syphon(&mut self, tick: u64, mult: &Multipliers) {
        if !tick.is_multiple_of(syphon_period(mult.acceleration)) {
            return;
        }
        let syphon_max = (20.0f32 * mult.dislocation) as i32;
        let to_main = syphon_max
            .min(self.capacity - self.main)
            .min(self.input)
            .max(0);
        self.input -= to_main;
        self.main += to_main;
        let to_output = syphon_max
            .min(self.buffer_capacity - self.output)
            .min(self.main)
            .max(0);
        self.main -= to_output;
        self.output += to_output;
    }

    pub fn add_lockdown(&mut self, players_with_regen: u32) {
        let added = (players_with_regen as i32).saturating_mul(20);
        self.lockdown = self.lockdown.saturating_add(added);
    }

    pub fn tick_lockdown(&mut self) {
        if self.lockdown > 0 {
            self.lockdown -= 1;
        }
    }
}
