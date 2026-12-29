---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# network.rs:154 clippy needless_borrows_for_generic_args warning

Text::literal(&format!(...)) should drop the borrow; not my file, reported only.
