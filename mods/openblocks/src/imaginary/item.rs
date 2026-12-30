//! What a pencil or crayon says about itself (`ItemImaginary.addInformation`).

/// `openblocks.misc.uses`: `%.2f`.
pub fn uses_text(uses: f32) -> String {
    format!("{uses:.2}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_places() {
        assert_eq!(uses_text(10.0), "10.00");
        assert_eq!(uses_text(1.8), "1.80");
    }
}
