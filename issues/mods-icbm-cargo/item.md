---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# mods/rustbm: cargo fmt --check fails on src/lib.rs (mod order)

The stop hook runs cargo fmt --check on mods/icbm; src/lib.rs has mod declarations out of order. The builder should run cargo fmt on mods/icbm.
