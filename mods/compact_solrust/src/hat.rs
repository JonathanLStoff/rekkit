use crate::Voltage;

pub const CHARGE_ORDER: [&str; 3] = ["feet", "legs", "chest"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dose {
    pub counter: u32,
    pub last_sunny: i64,
}

impl Dose {
    pub fn sunny_tick(&mut self, hat: Voltage, all_taken: bool, now: i64) -> Option<u32> {
        let gap = u32::try_from(now.saturating_sub(self.last_sunny).max(0)).unwrap_or(u32::MAX);
        self.last_sunny = now;
        if !all_taken {
            self.counter = self.counter.saturating_sub(gap);
            return None;
        }
        let (step, dose, nausea) = match hat {
            Voltage::Low => (1, 5, 1),
            Voltage::Medium => (2, 50, 12),
            Voltage::High => (4, 500, 125),
        };
        self.counter = self.counter.saturating_add(step);
        if self.counter > dose {
            self.counter -= dose;
            Some(nausea)
        } else {
            None
        }
    }
}

pub fn offer(left: u32, hat: Voltage, piece_tier: u8, limit: u32, room: u32) -> u32 {
    if piece_tier > hat.tier() {
        0
    } else {
        left.min(limit).min(room)
    }
}
