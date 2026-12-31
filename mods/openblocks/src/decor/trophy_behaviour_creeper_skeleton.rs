pub const POWER: f32 = 2.0;
pub const DAMAGE: f64 = 0.1;
pub const LEANS: i32 = 10;

const UP: f64 = 40.0;
const WOBBLE: f64 = 0.0075 * 6.0;

pub fn arrow(drawn: [i32; 2], wobble: [f64; 3]) -> [f64; 3] {
    let [x, z] = drawn.map(|drawn| f64::from(drawn - LEANS / 2));
    let way = [x, UP, z];
    let length = way.iter().map(|v| v * v).sum::<f64>().sqrt();
    std::array::from_fn(|i| way[i] / length + wobble[i] * WOBBLE)
}

pub fn pitch(drawn: f32) -> f32 {
    1.0 / (drawn * 0.4 + 0.8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_flies_up_one_block_a_tick() {
        assert_eq!(arrow([5, 5], [0.0; 3]), [0.0, 1.0, 0.0]);
        let [x, y, z] = arrow([0, 9], [0.0; 3]);
        assert!((x * x + y * y + z * z - 1.0).abs() < 1e-9);
        assert!(y > 0.98 && x < 0.0 && z > 0.0);
    }
}
