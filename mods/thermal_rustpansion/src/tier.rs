//! The machine tier upgrade rule: a machine becomes the next tier only from the same machine one tier lower.

use crate::machine::Tier;

/// The tier an upgrade makes: `recipe_target` when `current` is exactly one tier lower, else `None`. A tier can not
/// be skipped, and a machine of any other tier gives no upgrade.
pub fn upgrade(current: Tier, recipe_target: Tier) -> Option<Tier> {
    (current.index() + 1 == recipe_target.index()).then_some(recipe_target)
}
