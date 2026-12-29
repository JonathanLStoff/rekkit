//! Keeps a line that every wave of a cage would repeat to once per cause.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

/// The causes one log line was written for since the game started.
pub struct Told(Mutex<BTreeSet<String>>);

impl Told {
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeSet::new()))
    }

    /// Whether `cause` is new; from then on it is not.
    pub fn first(&self, cause: &str) -> bool {
        let mut told = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        !told.contains(cause) && told.insert(cause.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cause_is_told_once_and_another_still_is() {
        let told = Told::new();
        let causes = ["a:mob", "a:mob", "b:mob", "a:mob"];
        assert_eq!(
            causes.map(|cause| told.first(cause)),
            [true, false, true, false]
        );
    }
}
