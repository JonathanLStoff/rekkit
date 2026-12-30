pub const DEFAULT_RADIUS: i32 = 60;

pub const RADIUS_MAX: i32 = 150;

pub fn capacity(radius: i32) -> f64 {
    (2_000_000.0 * f64::from(radius) / f64::from(RADIUS_MAX)).max(1_000_000.0)
}

pub fn full(joules: f64, radius: i32) -> bool {
    joules >= capacity(radius)
}

pub fn blasts(mode: i32) -> (bool, bool) {
    (mode == 0 || mode == 1, mode == 0 || mode == 2)
}
