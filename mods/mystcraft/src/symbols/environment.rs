use crate::age::spec::{Effect, Gradient, Stop};
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn accelerated(b: &mut AgeBuilder) {
    b.spec.effects.push(Effect::Accelerated);
}

fn explosions(b: &mut AgeBuilder) {
    b.add_instability_by_count("env_explosions", |k| if k <= 3 { -25 } else { 0 });
    b.spec.effects.push(Effect::Explosions);
}

fn lightning(b: &mut AgeBuilder) {
    b.add_instability_by_count("env_lightning", |k| if k <= 3 { -25 } else { 0 });
    let gradient = b.take_gradient().or_else(|| {
        b.take_colour().map(|colour| Gradient {
            stops: vec![Stop { colour, ticks: 0.0 }],
        })
    });
    b.spec.effects.push(Effect::Lightning { gradient });
}

fn meteors(b: &mut AgeBuilder) {
    b.add_instability_by_count("env_meteor", |k| if k <= 3 { -125 } else { 0 });
    b.spec.effects.push(Effect::Meteors);
}

fn scorch(b: &mut AgeBuilder) {
    b.add_instability_by_count("env_scorch", |k| if k <= 3 { -75 } else { 0 });
    b.spec.effects.push(Effect::Scorch { level: 1 });
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "env_accel",
        rarity: 0.35,
        words: ["Survival", "Dynamic", "Change", "Spur"],
        instability: 250,
        apply: accelerated,
    },
    Symbol {
        id: "env_explosions",
        rarity: 0.46,
        words: ["Survival", "Sacrifice", "Power", "Force"],
        instability: 0,
        apply: explosions,
    },
    Symbol {
        id: "env_lightning",
        rarity: 0.42,
        words: ["Survival", "Sacrifice", "Power", "Energy"],
        instability: 0,
        apply: lightning,
    },
    Symbol {
        id: "env_meteor",
        rarity: 0.07,
        words: ["Survival", "Sacrifice", "Power", "Momentum"],
        instability: 0,
        apply: meteors,
    },
    Symbol {
        id: "env_scorch",
        rarity: 0.4,
        words: ["Survival", "Sacrifice", "Power", "Chaos"],
        instability: 0,
        apply: scorch,
    },
];
