---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: main crate fails cargo fmt --check, so agent-gate fails

10 differences at the last count, among them src/worldgen/silverwood.rs:9 and :85 and src/worldgen/tree_shape.rs:420. Those look like edition 2024 style, while mods/thaumrust_3/Cargo.toml says edition 2021. Run cargo fmt on that manifest, or settle the edition.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-format.
