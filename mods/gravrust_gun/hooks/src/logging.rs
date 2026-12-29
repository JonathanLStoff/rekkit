//! Which log lines were said already, so that no tick repeats them. The logger itself is
//! `rekkit_hooks::logging`.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, PoisonError};

/// What was said once and is not said again, and of which thing.
static SAID: LazyLock<Mutex<HashSet<(&'static str, u128)>>> = LazyLock::new(Mutex::default);

/// Whether `what` was not yet said of `which` (a UUID, or `place`) since the server started. For
/// lines that a tick would else repeat.
pub fn first_time(what: &'static str, which: u128) -> bool {
    SAID.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert((what, which))
}

/// A number for a cell, for `first_time`.
pub fn place(pos: [i32; 3]) -> u128 {
    pos.into_iter()
        .fold(0, |all, c| (all << 32) | u128::from(c.cast_unsigned()))
}

pub fn server_stopped() {
    SAID.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_a_thing_once_of_each() {
        let what = "a line of the test";
        assert!(first_time(what, place([1, -2, 3])));
        assert!(!first_time(what, place([1, -2, 3])));
        assert!(first_time(what, place([-2, 1, 3])));
        assert!(first_time("another line of the test", place([1, -2, 3])));
    }
}
