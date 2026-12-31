use crate::Kind;
use rekkit_core::frequency::ChannelOwner;

#[derive(Debug, Clone, PartialEq)]
pub struct Station {
    pub kind: Kind,
    pub frequency: i32,
    pub owner: ChannelOwner,
    pub receives: bool,
}

pub fn owner(name: &str) -> ChannelOwner {
    match name {
        "" => ChannelOwner::Public,
        name => ChannelOwner::Private(name.to_lowercase()),
    }
}

impl Station {
    pub fn reaches(&self, other: &Self, alone: bool, any: bool) -> bool {
        self.kind == other.kind
            && self.frequency == other.frequency
            && (alone || self.owner == other.owner)
            && (any || other.receives)
    }
}

pub fn share(mj: f64, asking: &[usize]) -> Vec<f64> {
    let stations = asking.iter().filter(|&&pipes| pipes > 0).count();
    let each = |&pipes: &usize| match pipes {
        0 => 0.0,
        pipes => mj / stations as f64 / pipes as f64,
    };
    asking.iter().map(each).collect()
}

pub const STEPS: [i32; 6] = [-100, -10, -1, 1, 10, 100];

pub fn step(frequency: i32, button: usize) -> i32 {
    let by = STEPS.get(button).copied().unwrap_or(0);
    frequency.saturating_add(by).max(0)
}
