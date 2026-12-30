#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub min: i32,
    pub max: i32,
    pub tick_rate: f32,
    pub duration: i32,
}

pub const KINDS: [Kind; 5] = [
    Kind {
        min: 0,
        max: 200,
        tick_rate: 1.0,
        duration: 1000,
    },
    Kind {
        min: 200,
        max: 600,
        tick_rate: 1.5,
        duration: 1000,
    },
    Kind {
        min: 600,
        max: 1200,
        tick_rate: 3.0,
        duration: 1000,
    },
    Kind {
        min: 1200,
        max: 2000,
        tick_rate: 4.0,
        duration: 1000,
    },
    Kind {
        min: 2000,
        max: 3000,
        tick_rate: 5.0,
        duration: 1000,
    },
];

pub const IDLE: i32 = 0;
pub const FULL: i32 = 1;
pub const BURNING: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Burn {
    pub kind: usize,
    pub ticks: i32,
    pub state: i32,
}

impl Burn {
    pub fn light(index: usize) -> Option<Burn> {
        KINDS.get(index).map(|kind| Burn {
            kind: index,
            ticks: kind.duration,
            state: IDLE,
        })
    }
}

pub fn increment(amount: f32, kind: &Kind) -> Option<f32> {
    let (min, max) = (kind.min as f32, kind.max as f32);
    if amount < min || amount >= max {
        return None;
    }
    Some(amount + kind.tick_rate.min(max - amount))
}

pub fn tick(burn: &mut Burn, players: &mut [f32]) {
    let Some(kind) = KINDS.get(burn.kind).copied() else {
        burn.state = IDLE;
        return;
    };
    if burn.ticks <= 0 || players.is_empty() {
        burn.state = IDLE;
        return;
    }
    let mut burning = false;
    for amount in players.iter_mut() {
        if burn.ticks <= 0 {
            break;
        }
        if let Some(next) = increment(*amount, &kind) {
            *amount = next;
            burn.ticks -= 1;
            burning = true;
        }
    }
    burn.state = if burning { BURNING } else { FULL };
}
