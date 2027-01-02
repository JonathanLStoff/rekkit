use crate::age::builder::{AgeBuilder, GRADIENT_TICKS};
use crate::age::spec::{Gradient, Stop};
use crate::symbols::Symbol;

pub const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

pub fn single(colour: [f32; 3]) -> Gradient {
    Gradient {
        stops: vec![Stop {
            colour,
            ticks: GRADIENT_TICKS,
        }],
    }
}

pub fn gradient_or(b: &mut AgeBuilder, default: [f32; 3]) -> Gradient {
    match b.take_gradient() {
        Some(gradient) if !gradient.stops.is_empty() => gradient,
        _ => single(b.take_colour().unwrap_or(default)),
    }
}

fn tint(b: &mut AgeBuilder, colour: [f32; 3]) {
    b.push_colour(colour);
}

fn red(b: &mut AgeBuilder) {
    tint(b, [1.0, 0.0, 0.0]);
}

fn yellow(b: &mut AgeBuilder) {
    tint(b, [1.0, 1.0, 0.0]);
}

fn green(b: &mut AgeBuilder) {
    tint(b, [0.0, 1.0, 0.0]);
}

fn cyan(b: &mut AgeBuilder) {
    tint(b, [0.0, 1.0, 1.0]);
}

fn blue(b: &mut AgeBuilder) {
    tint(b, [0.0, 0.0, 1.0]);
}

fn magenta(b: &mut AgeBuilder) {
    tint(b, [1.0, 0.0, 1.0]);
}

fn black(b: &mut AgeBuilder) {
    tint(b, [0.0, 0.0, 0.0]);
}

fn white(b: &mut AgeBuilder) {
    tint(b, WHITE);
}

fn gradient(b: &mut AgeBuilder) {
    b.push_gradient();
}

fn sunset(b: &mut AgeBuilder) {
    b.push_sunset();
}

fn sky(b: &mut AgeBuilder) {
    let gradient = gradient_or(b, WHITE);
    b.spec.sky.sky_colour.push(gradient);
}

fn sky_night(b: &mut AgeBuilder) {
    let gradient = gradient_or(b, WHITE);
    b.spec.sky.night_colour.push(gradient);
}

fn fog(b: &mut AgeBuilder) {
    let gradient = gradient_or(b, [0.7529412, 0.8470588, 1.0]);
    b.spec.sky.fog.push(gradient);
}

fn cloud(b: &mut AgeBuilder) {
    let gradient = gradient_or(b, WHITE);
    b.spec.sky.cloud.push(gradient);
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "mod_color_red",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Red"],
        instability: 0,
        apply: red,
    },
    Symbol {
        id: "mod_color_yellow",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Yellow"],
        instability: 0,
        apply: yellow,
    },
    Symbol {
        id: "mod_color_green",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Green"],
        instability: 0,
        apply: green,
    },
    Symbol {
        id: "mod_color_cyan",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Cyan"],
        instability: 0,
        apply: cyan,
    },
    Symbol {
        id: "mod_color_blue",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Blue"],
        instability: 0,
        apply: blue,
    },
    Symbol {
        id: "mod_color_magenta",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Magenta"],
        instability: 0,
        apply: magenta,
    },
    Symbol {
        id: "mod_color_black",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "Black"],
        instability: 0,
        apply: black,
    },
    Symbol {
        id: "mod_color_white",
        rarity: 0.98,
        words: ["Transform", "Image", "Weave", "White"],
        instability: 0,
        apply: white,
    },
    Symbol {
        id: "mod_gradient",
        rarity: 0.93,
        words: ["Transform", "Image", "Merge", "Weave"],
        instability: 0,
        apply: gradient,
    },
    Symbol {
        id: "color_sunset",
        rarity: 0.93,
        words: ["Transform", "Image", "Celestial", "Change"],
        instability: 0,
        apply: sunset,
    },
    Symbol {
        id: "color_sky",
        rarity: 0.96,
        words: ["Image", "Celestial", "Weave", "Harmony"],
        instability: 0,
        apply: sky,
    },
    Symbol {
        id: "color_sky_night",
        rarity: 0.92,
        words: ["Image", "Celestial", "Weave", "Contradict"],
        instability: 0,
        apply: sky_night,
    },
    Symbol {
        id: "color_fog",
        rarity: 0.98,
        words: ["Image", "Entropy", "Weave", "Explore"],
        instability: 0,
        apply: fog,
    },
    Symbol {
        id: "color_cloud",
        rarity: 1.0,
        words: ["Image", "Entropy", "Weave", "Believe"],
        instability: 0,
        apply: cloud,
    },
];
