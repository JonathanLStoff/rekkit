pub const DEFAULT_COLOUR: [f32; 3] = [0.2, 0.2, 1.0];

pub fn colour(dimension: Option<&str>) -> [f32; 3] {
    let Some(dimension) = dimension else {
        return DEFAULT_COLOUR;
    };
    let hash = dimension
        .bytes()
        .fold(5381u32, |h, b| h.wrapping_mul(33) ^ u32::from(b));
    let hue = (hash % 360) as f32 / 60.0;
    let x = 1.0 - ((hue % 2.0) - 1.0).abs();
    match hue as u32 {
        0 => [1.0, x, 0.0],
        1 => [x, 1.0, 0.0],
        2 => [0.0, 1.0, x],
        3 => [0.0, x, 1.0],
        4 => [x, 0.0, 1.0],
        _ => [1.0, 0.0, x],
    }
}
