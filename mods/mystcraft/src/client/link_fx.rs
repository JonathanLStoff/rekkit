use std::f32::consts::TAU;

pub fn panel_colours(sky: [f32; 3], tick: u32) -> [[f32; 3]; 2] {
    let wave = ((tick % 320) as f32 / 320.0 * TAU).sin() * 0.5 + 0.5;
    let top = sky.map(|c| (c * (0.45 + 0.25 * wave)).clamp(0.0, 1.0));
    let bottom = sky.map(|c| (c * 0.2 + 0.05 * wave).clamp(0.0, 1.0));
    [top, bottom]
}

pub fn band_y(tick: u32, height: f32) -> f32 {
    (tick % 240) as f32 / 240.0 * height
}
