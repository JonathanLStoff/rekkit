//! The path (`BlockPath`): a scatter of flat stones that needs firm ground.

/// Whether the ground a path lies on still carries it. `firm` is unknown where the ground is not
/// loaded; the path stays there, for nothing says it must go.
pub fn lies(firm: Option<bool>) -> bool {
    firm != Some(false)
}

/// Whether a path may be put down: only on ground known to be firm.
pub fn may_lie(firm: Option<bool>) -> bool {
    firm == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_firm_ground_to_be_put_down() {
        assert!(may_lie(Some(true)));
        assert!(!may_lie(Some(false)));
        assert!(!may_lie(None));
    }

    #[test]
    fn goes_only_when_the_ground_is_known_to_have_gone() {
        assert!(lies(Some(true)));
        assert!(!lies(Some(false)));
        assert!(lies(None));
    }
}
