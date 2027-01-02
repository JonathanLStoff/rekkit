pub const ID: &str = "twilight_forust";
pub const DIMENSION: &str = "twilight_forust:twilight_forest";
pub const PORTAL: &str = "twilight_forust:twilight_portal";
pub const IGNITER: &str = "minecraft:diamond";
pub const SEA_LEVEL: i32 = 32;
pub const BUILD_HEIGHT: i32 = 128;
pub const SEARCH_RADIUS: i32 = 200;
pub const BUILD_SEARCH_RADIUS: i32 = 16;
pub const BUILD_Y_MIN: i32 = 30;
pub const BUILD_Y_MAX: i32 = 118;
pub const ARRIVAL_COOLDOWN: i32 = 10;
pub const UP_Y_SCALE: f64 = 2.0;
pub const DOWN_Y_SCALE: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Water,
    Ground,
    Solid,
    Nature,
    Other,
}

pub fn forms(pool: &[Cell; 4], under: &[Cell; 4], ring: &[Cell; 12], above: &[Cell; 12]) -> bool {
    pool.iter().all(|c| *c == Cell::Water)
        && under.iter().all(|c| *c == Cell::Solid)
        && ring.iter().all(|c| *c == Cell::Ground)
        && above.iter().all(|c| *c == Cell::Nature)
}

pub fn stays(x_axis: bool, z_axis: bool) -> bool {
    x_axis || z_axis
}

pub fn axis_holds(neighbour_portal: bool, far_side_ground: bool) -> bool {
    neighbour_portal && far_side_ground
}

pub fn destination(in_dimension: bool) -> &'static str {
    if in_dimension {
        "minecraft:overworld"
    } else {
        DIMENSION
    }
}

pub fn y_scale(to_dimension: bool) -> f64 {
    if to_dimension {
        UP_Y_SCALE
    } else {
        DOWN_Y_SCALE
    }
}

pub fn distance_squared(from: [f64; 3], to: [f64; 3], to_dimension: bool) -> f64 {
    let scale = y_scale(to_dimension);
    let dx = from[0] - to[0];
    let dy = (from[1] - to[1]) * scale;
    let dz = from[2] - to[2];
    dx * dx + dy * dy + dz * dz
}

pub fn in_search(dx: i32, dz: i32, radius: i32) -> bool {
    dx.abs() <= radius && dz.abs() <= radius
}

pub fn build_y(surface: i32) -> i32 {
    surface.clamp(BUILD_Y_MIN, BUILD_Y_MAX) - 1
}
