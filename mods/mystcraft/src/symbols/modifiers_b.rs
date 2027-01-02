use crate::age::builder::{AgeBuilder, Key};
use crate::symbols::Symbol;

fn length(b: &mut AgeBuilder, own: f32) {
    b.push_value(Key::Wavelength, own, None, None);
}

fn zero(b: &mut AgeBuilder) {
    length(b, 0.0);
}

fn half(b: &mut AgeBuilder) {
    length(b, 0.5);
}

fn full(b: &mut AgeBuilder) {
    length(b, 1.0);
}

fn double(b: &mut AgeBuilder) {
    length(b, 2.0);
}

fn no_sea(b: &mut AgeBuilder) {
    b.push_no_sea();
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "mod_zero",
        rarity: 0.87,
        words: ["Transform", "Time", "System", "Inhibit"],
        instability: 0,
        apply: zero,
    },
    Symbol {
        id: "mod_half",
        rarity: 0.95,
        words: ["Transform", "Time", "System", "Stimulate"],
        instability: 0,
        apply: half,
    },
    Symbol {
        id: "mod_full",
        rarity: 0.96,
        words: ["Transform", "Time", "System", "Balance"],
        instability: 0,
        apply: full,
    },
    Symbol {
        id: "mod_double",
        rarity: 0.95,
        words: ["Transform", "Time", "System", "Sacrifice"],
        instability: 0,
        apply: double,
    },
    Symbol {
        id: "no_sea",
        rarity: 0.96,
        words: ["Transform", "Constraint", "Flow", "Inhibit"],
        instability: 0,
        apply: no_sea,
    },
];
