//! The enderman's pearl (`EndermanBehavior`).

/// How the pearl flies, for two random numbers from a normal distribution.
pub fn pearl([x, z]: [f64; 2]) -> [f64; 3] {
    [x, 1.0, z]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flies_up_and_to_any_side() {
        assert_eq!(pearl([-0.5, 2.0]), [-0.5, 1.0, 2.0]);
    }
}
