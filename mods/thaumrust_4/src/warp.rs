use crate::save::Warp;

pub const PERIOD: u32 = 2000;
pub const PRIMALS: [&str; 6] = ["aer", "ignis", "aqua", "terra", "ordo", "perditio"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Permanent,
    Sticky,
    Temporary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    Pool(i32),
    Whisper(u8),
    Potion {
        effect: &'static str,
        ticks: i32,
        level: i32,
    },
    Mist(i32),
    MindSpiders(i32),
    SpiderAttack(i32),
    StickyDown,
}

pub fn total(warp: &Warp) -> i32 {
    warp.permanent + warp.normal + warp.temporary
}

pub fn actual(warp: &Warp) -> i32 {
    warp.permanent + warp.normal
}

pub fn add(warp: &mut Warp, kind: Kind, amount: i32) {
    match kind {
        Kind::Permanent => warp.permanent += amount,
        Kind::Sticky => warp.normal += amount,
        Kind::Temporary => warp.temporary = (warp.temporary + amount).max(0),
    }
    warp.counter = total(warp);
}

pub fn from_research(warp: &mut Warp, value: i32) {
    if value > 1 {
        warp.permanent += value - value / 2;
        warp.normal += value / 2;
    } else if value == 1 {
        warp.permanent += 1;
    }
    warp.counter = total(warp);
}

pub fn fires(counter: i32, total: i32, roll: i32) -> bool {
    counter > 0 && total > 0 && roll <= (counter as f64).sqrt() as i32
}

pub fn decay_temporary(warp: &mut Warp) {
    warp.temporary = (warp.temporary - 1).max(0);
}

pub fn spend(counter: &mut i32, total: &mut i32) {
    *total = ((2 * *total + *counter) / 3).min(100);
    let step = 5.max((2.0 * (*counter as f64).sqrt()) as i32);
    *counter = (*counter - step).max(0);
}

pub fn event(eff: i32, total: i32) -> Event {
    let level = (total / 15).clamp(0, 3);
    let long = (10 * total).min(32000);
    match eff {
        1..=4 => Event::Pool(1),
        9..=12 => Event::Whisper(11),
        13..=16 => Event::Potion {
            effect: "thaumrust_4:visual_exhaustion",
            ticks: 5000,
            level,
        },
        17..=20 => Event::Potion {
            effect: "thaumrust_4:thaumarhia",
            ticks: long,
            level: 0,
        },
        21..=24 => Event::Potion {
            effect: "thaumrust_4:unhunger",
            ticks: 5000,
            level,
        },
        25..=28 => Event::Whisper(12),
        29..=32 => Event::Mist(1),
        33..=36 => Event::Potion {
            effect: "minecraft:blindness",
            ticks: long,
            level: 0,
        },
        37..=40 => Event::Potion {
            effect: "thaumrust_4:sun_scorned",
            ticks: 5000,
            level,
        },
        41..=44 => Event::Potion {
            effect: "minecraft:weakness",
            ticks: 1200,
            level,
        },
        45..=48 => Event::Potion {
            effect: "thaumrust_4:visual_exhaustion",
            ticks: 6000,
            level,
        },
        49..=52 => Event::Potion {
            effect: "minecraft:slowness",
            ticks: (40 * total).min(6000),
            level: 0,
        },
        53..=56 => Event::Potion {
            effect: "thaumrust_4:death_gaze",
            ticks: 6000,
            level,
        },
        57..=60 => Event::MindSpiders((total).min(50)),
        61..=64 => Event::Whisper(13),
        65..=68 => Event::Mist((total / 30).min(8)),
        69..=72 => Event::Potion {
            effect: "minecraft:blindness",
            ticks: (5 * total).min(32000),
            level: 0,
        },
        73..=80 if eff == 76 => Event::StickyDown,
        73..=80 => Event::Potion {
            effect: "thaumrust_4:unhunger",
            ticks: 6000,
            level,
        },
        81..=84 => Event::Pool((total / 10).max(1)),
        89..=92 => Event::SpiderAttack(1),
        93.. => Event::Mist(total / 15),
        _ => Event::Nothing,
    }
}
