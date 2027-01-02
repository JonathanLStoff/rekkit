use crate::age::builder::AgeBuilder;
use crate::symbols::colour::gradient_or;
use crate::symbols::Symbol;

fn end_sky(b: &mut AgeBuilder) {
    let background = gradient_or(b, [0.156; 3]);
    b.spec.sky.end_background = Some(background);
    b.spec.sky.horizon = 0.0;
    b.spec.sky.hide_horizon = true;
    b.spec.sky.hide_void = true;
}

pub const SYMBOLS: &[Symbol] = &[Symbol {
    id: "stars_end_sky",
    rarity: 0.26,
    words: ["Celestial", "Image", "Chaos", "Weave"],
    instability: 0,
    apply: end_sky,
}];
