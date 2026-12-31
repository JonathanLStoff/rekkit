use std::f64::consts::PI;

pub const DRY_BIOMES: [&str; 7] = [
    "minecraft:desert",
    "minecraft:savanna",
    "minecraft:savanna_plateau",
    "minecraft:windswept_savanna",
    "minecraft:badlands",
    "minecraft:wooded_badlands",
    "minecraft:eroded_badlands",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    pub has_sky: bool,
    pub day_time: i64,
    pub rain: f64,
    pub thunder: f64,
    pub dry_biome: bool,
    pub open_above: bool,
}

impl Sky {
    pub fn sun_counts(&self) -> bool {
        let rained = self.rain > 0.2 || self.thunder > 0.9;
        self.has_sky
            && self.open_above
            && (self.dry_biome || !rained)
            && daylight(self.day_time, self.rain, self.thunder)
    }
}

fn daylight(day_time: i64, rain: f64, thunder: f64) -> bool {
    let t = day_time.rem_euclid(24000) as f64 / 24000.0;
    let f = (t - 0.25).rem_euclid(1.0);
    let a = 0.5 - (f * PI).cos() / 2.0;
    let angle = f + (a - f) / 3.0;
    let height = (2.0 * (2.0 * PI * angle).cos() + 0.5).clamp(0.0, 1.0);
    let weather = (1.0 - rain * 5.0 / 16.0) * (1.0 - thunder * 5.0 / 16.0);
    (1.0 - height * weather) * 11.0 < 4.0
}
