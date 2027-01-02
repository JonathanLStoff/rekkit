pub fn mix(value: u64) -> u64 {
    let mut h = value ^ (value >> 33);
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    h ^ (h >> 33)
}

#[derive(Clone, Copy, Debug)]
pub struct LayerRng {
    base: u64,
}

impl LayerRng {
    pub fn new(seed: i64, salt: u64) -> Self {
        Self {
            base: mix(mix(seed as u64) ^ salt),
        }
    }

    pub fn at(self, x: i32, z: i32) -> u64 {
        let h = mix(self.base ^ (i64::from(x) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        mix(h ^ (i64::from(z) as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
    }

    pub fn below(self, x: i32, z: i32, n: u64) -> u64 {
        self.at(x, z) % n.max(1)
    }

    pub fn unit(self, x: i32, z: i32) -> f64 {
        (self.at(x, z) >> 11) as f64 / 9_007_199_254_740_992.0
    }
}
