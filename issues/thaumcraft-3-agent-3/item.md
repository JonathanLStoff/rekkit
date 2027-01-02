---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: agent-gate fails on cargo fmt in src/worldgen/silverwood.rs and tree_shape.rs

The core crate has edition 2021 but these two files are formatted in the 2024 style (import order, one-line if/else). cargo fmt --check fails at silverwood.rs:9 and :85 and tree_shape.rs:420, and the gate stops before its other steps. Run cargo fmt on mods/thaumrust_3/Cargo.toml.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-format.
