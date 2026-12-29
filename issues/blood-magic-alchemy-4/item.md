---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: alchemy/recipe.rs:97 redundant closure fails clippy -D warnings

cargo clippy --all-targets -D warnings stops on src/alchemy/recipe.rs:97 (and_then(|have| container(have)) should be and_then(container)); blocks the clippy gate for the whole crate. Not in this bead's files.
