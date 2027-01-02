---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: machine.rs:133 E0502 borrow of entity.nbt

machine.rs does not compile (cannot borrow entity.nbt as immutable while mutably borrowed), which blocks clippy for the whole crate.
