pub const SUPPRESS_RADIUS: i32 = 5;
pub const SUPPRESS_TICKS: i32 = 100;

pub const BRIDGE_RANGE: i32 = 2;
pub const BRIDGE_TICKS: i32 = 100;

pub fn sphere() -> impl Iterator<Item = [i32; 3]> {
    let r = SUPPRESS_RADIUS;
    (-r..=r)
        .flat_map(move |x| (-r..=r).flat_map(move |y| (-r..=r).map(move |z| [x, y, z])))
        .filter(move |p| p.iter().map(|v| v * v).sum::<i32>() <= r * r + r)
}
