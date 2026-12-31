use crate::age::builder::{AgeBuilder, Key};
use crate::age::spec::{Body, Celestial};
use crate::symbols::colour::{gradient_or, WHITE};
use crate::symbols::Symbol;

fn wavelength_angle(b: &mut AgeBuilder) -> (f32, f32) {
    let wavelength = b.take_value_or_random(Key::Wavelength, |r| 1.8 * r + 0.2);
    let angle = -b.take_value_or_random(Key::Angle, |r| r * 360.0);
    (wavelength, angle)
}

fn drawn(b: &mut AgeBuilder) -> Body {
    let (wavelength, angle) = wavelength_angle(b);
    let phase = match b.take_value(Key::Phase) {
        Some(phase) => phase,
        None if wavelength == 0.0 => b.unit() / 2.0 + 0.25,
        None => b.unit(),
    };
    Body::Drawn(Celestial {
        wavelength,
        angle,
        phase: phase - 0.5,
        gradient: b.take_sunset(),
    })
}

fn sun_normal(b: &mut AgeBuilder) {
    let sun = drawn(b);
    b.spec.sky.sun.push(sun);
}

fn sun_dark(b: &mut AgeBuilder) {
    b.spec.sky.sun.push(Body::Hidden);
}

fn moon_normal(b: &mut AgeBuilder) {
    let moon = drawn(b);
    b.spec.sky.moon.push(moon);
}

fn moon_dark(b: &mut AgeBuilder) {
    b.spec.sky.moon.push(Body::Hidden);
}

fn rainbow(b: &mut AgeBuilder) {
    let angle = b.take_value_or_random(Key::Angle, |r| r * 360.0);
    b.spec.sky.rainbow.push(-angle);
}

fn stars_normal(b: &mut AgeBuilder) {
    let (wavelength, angle) = wavelength_angle(b);
    let gradient = gradient_or(b, WHITE);
    b.spec.sky.stars.push(Body::Drawn(Celestial {
        wavelength,
        angle,
        phase: 0.0,
        gradient: Some(gradient),
    }));
}

fn stars_dark(b: &mut AgeBuilder) {
    b.spec.sky.stars.push(Body::Hidden);
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "sun_normal",
        rarity: 0.92,
        words: ["Celestial", "Image", "Stimulate", "Energy"],
        instability: 0,
        apply: sun_normal,
    },
    Symbol {
        id: "sun_dark",
        rarity: 0.73,
        words: ["Celestial", "Void", "Inhibit", "Energy"],
        instability: 0,
        apply: sun_dark,
    },
    Symbol {
        id: "moon_normal",
        rarity: 0.93,
        words: ["Celestial", "Image", "Cycle", "Wisdom"],
        instability: 0,
        apply: moon_normal,
    },
    Symbol {
        id: "moon_dark",
        rarity: 0.78,
        words: ["Celestial", "Void", "Inhibit", "Wisdom"],
        instability: 0,
        apply: moon_dark,
    },
    Symbol {
        id: "rainbow",
        rarity: 0.73,
        words: ["Celestial", "Image", "Harmony", "Balance"],
        instability: 0,
        apply: rainbow,
    },
    Symbol {
        id: "stars_normal",
        rarity: 0.95,
        words: ["Celestial", "Harmony", "Ethereal", "Energy"],
        instability: 0,
        apply: stars_normal,
    },
    Symbol {
        id: "stars_dark",
        rarity: 0.64,
        words: ["Celestial", "Void", "Inhibit", "Energy"],
        instability: 0,
        apply: stars_dark,
    },
];
