pub const LIFT_LIMIT: u32 = 256;
pub const HOP: f64 = 0.2;

pub fn centred(pos: [f64; 3]) -> [f64; 3] {
    let mid = |v: f64| if v.fract() == 0.0 { v + 0.5 } else { v };
    let [x, y, z] = pos;
    [mid(x), y, mid(z)]
}

pub fn lift(pos: [f64; 3], clear: impl Fn([f64; 3]) -> bool) -> [f64; 3] {
    let mut at = pos;
    for _ in 0..LIFT_LIMIT {
        if clear(at) {
            return at;
        }
        at[1] += 1.0;
    }
    pos
}

pub fn momentum(velocity: [f64; 3], keep: bool, yaw: f32) -> [f64; 3] {
    if !keep {
        return [0.0, HOP, 0.0];
    }
    let [x, _, z] = velocity;
    let travel = (-x).atan2(z);
    let (sin, cos) = (-travel - f64::from(yaw).to_radians()).sin_cos();
    [x * cos - z * sin, HOP, x * sin + z * cos]
}

pub fn leaves_entity(following: bool) -> bool {
    !following
}
