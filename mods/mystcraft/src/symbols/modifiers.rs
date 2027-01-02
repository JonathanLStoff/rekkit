use crate::age::builder::{AgeBuilder, Cond, Key, Shift};
use crate::symbols::Symbol;

fn shift(when: Cond, add: f32) -> Option<Shift> {
    Some(Shift { when, add })
}

fn angle(b: &mut AgeBuilder, own: f32, lift: Option<Shift>, fold: Option<Shift>) {
    b.push_value(Key::Angle, own, lift, fold);
}

fn phase(b: &mut AgeBuilder, own: f32, lift: Option<Shift>, fold: Option<Shift>) {
    b.push_value(Key::Phase, own, lift, fold);
}

fn north(b: &mut AgeBuilder) {
    angle(
        b,
        0.0,
        shift(Cond::AtLeast(180.0), 360.0),
        shift(Cond::AtLeast(360.0), -360.0),
    );
}

fn east(b: &mut AgeBuilder) {
    angle(
        b,
        90.0,
        shift(Cond::AtLeast(270.0), 360.0),
        shift(Cond::AtLeast(360.0), -360.0),
    );
}

fn south(b: &mut AgeBuilder) {
    angle(b, 180.0, None, None);
}

fn west(b: &mut AgeBuilder) {
    angle(b, 270.0, shift(Cond::Below(90.0), 360.0), None);
}

fn noon(b: &mut AgeBuilder) {
    phase(b, 0.5, None, None);
}

fn end(b: &mut AgeBuilder) {
    phase(
        b,
        0.0,
        shift(Cond::AtLeast(0.5), 1.0),
        shift(Cond::AtLeast(1.0), -1.0),
    );
}

fn rising(b: &mut AgeBuilder) {
    phase(
        b,
        0.25,
        shift(Cond::AtLeast(0.75), 1.0),
        shift(Cond::AtLeast(1.0), -1.0),
    );
}

fn setting(b: &mut AgeBuilder) {
    phase(b, 0.75, shift(Cond::Below(0.25), 1.0), None);
}

fn clear(b: &mut AgeBuilder) {
    b.clear_modifiers();
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "mod_north",
        rarity: 0.98,
        words: ["Transform", "Flow", "Motion", "Control"],
        instability: 0,
        apply: north,
    },
    Symbol {
        id: "mod_east",
        rarity: 0.98,
        words: ["Transform", "Flow", "Motion", "Tradition"],
        instability: 0,
        apply: east,
    },
    Symbol {
        id: "mod_south",
        rarity: 0.98,
        words: ["Transform", "Flow", "Motion", "Chaos"],
        instability: 0,
        apply: south,
    },
    Symbol {
        id: "mod_west",
        rarity: 0.98,
        words: ["Transform", "Flow", "Motion", "Change"],
        instability: 0,
        apply: west,
    },
    Symbol {
        id: "mod_noon",
        rarity: 0.96,
        words: ["Transform", "Cycle", "System", "Harmony"],
        instability: 0,
        apply: noon,
    },
    Symbol {
        id: "mod_end",
        rarity: 0.95,
        words: ["Transform", "Cycle", "System", "Rebirth"],
        instability: 0,
        apply: end,
    },
    Symbol {
        id: "mod_rising",
        rarity: 1.0,
        words: ["Transform", "Cycle", "System", "Growth"],
        instability: 0,
        apply: rising,
    },
    Symbol {
        id: "mod_setting",
        rarity: 0.98,
        words: ["Transform", "Cycle", "System", "Future"],
        instability: 0,
        apply: setting,
    },
    Symbol {
        id: "mod_clear",
        rarity: 1.0,
        words: ["Contradict", "Transform", "Change", "Void"],
        instability: 0,
        apply: clear,
    },
];
