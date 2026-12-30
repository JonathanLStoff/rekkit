//! The number that tells the kinds of one item apart, which the original kept in the item's damage:
//! an elevator's or a flag's colour, a stencil's pattern, a height map's number. It is the first
//! float of the item's `custom_model_data` (groups.md, decision 19).

/// The kind the floats give. None at all, or a first one that is no number from 0 up, is kind 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a negative or broken number is 0 and one too large the largest, as wanted"
)]
pub fn read(floats: &[f32]) -> u32 {
    match floats.first() {
        Some(first) if first.is_finite() => *first as u32,
        _ => 0,
    }
}

/// The float of a kind. Exact up to 16,777,216.
#[expect(
    clippy::cast_precision_loss,
    reason = "no item has as many kinds as a float counts exactly"
)]
pub fn write(kind: u32) -> f32 {
    kind as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_is_read_as_it_was_written() {
        for kind in [0, 1, 15, 70_000, 1 << 24] {
            assert_eq!(read(&[write(kind)]), kind);
        }
        assert_eq!(read(&[3.0, 7.0]), 3);
    }

    #[test]
    fn none_or_a_broken_number_is_kind_0() {
        for floats in [
            &[][..],
            &[-1.0],
            &[f32::NAN],
            &[f32::INFINITY],
            &[f32::NEG_INFINITY],
        ] {
            assert_eq!(read(floats), 0);
        }
    }
}
