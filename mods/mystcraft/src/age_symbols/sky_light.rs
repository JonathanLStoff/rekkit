use crate::age::spec::Lighting;
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn lighting_normal(b: &mut AgeBuilder) {
    b.spec.lighting = Lighting::Normal;
}

fn lighting_dark(b: &mut AgeBuilder) {
    b.spec.lighting = Lighting::Dark;
}

fn lighting_bright(b: &mut AgeBuilder) {
    b.spec.lighting = Lighting::Bright;
}

fn hide_horizon(b: &mut AgeBuilder) {
    b.spec.sky.horizon = 0.0;
    b.spec.sky.hide_horizon = true;
    b.spec.sky.hide_void = true;
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "lighting_normal",
        rarity: 0.93,
        words: ["Ethereal", "Dynamic", "Cycle", "Balance"],
        instability: 0,
        apply: lighting_normal,
    },
    Symbol {
        id: "lighting_dark",
        rarity: 0.81,
        words: ["Ethereal", "Void", "Constraint", "Inhibit"],
        instability: 0,
        apply: lighting_dark,
    },
    Symbol {
        id: "lighting_bright",
        rarity: 0.75,
        words: ["Ethereal", "Power", "Infinite", "Spur"],
        instability: 0,
        apply: lighting_bright,
    },
    Symbol {
        id: "hide_horizon",
        rarity: 0.84,
        words: ["Celestial", "Inhibit", "Image", "Void"],
        instability: 0,
        apply: hide_horizon,
    },
];
