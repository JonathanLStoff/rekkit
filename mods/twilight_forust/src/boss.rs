pub mod naga;

pub fn within(home: [f64; 3], at: [f64; 3], reach: [f64; 3]) -> bool {
    (at[0] - home[0]).abs() <= reach[0]
        && (at[1] - home[1]).abs() <= reach[1]
        && (at[2] - home[2]).abs() <= reach[2]
}

pub fn segment_count(health: f32, segment_health: f32, max: u32) -> u32 {
    if health <= 0.0 || segment_health <= 0.0 {
        return 0;
    }
    ((health / segment_health).floor() as u32 + 2).min(max)
}
