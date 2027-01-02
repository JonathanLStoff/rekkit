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

# thaumrust_3: agent-gate fails at cargo fmt: src/ is formatted in the 2024 style but Cargo.toml says edition 2021

cargo fmt --manifest-path mods/thaumrust_3/Cargo.toml --check wants to change files such as src/worldgen/silverwood.rs and src/worldgen/tree_shape.rs back to the 2021 style (import order, one-line if/else). They look formatted with rustfmt --edition 2024. Run cargo fmt on that manifest, and format only through it, never with rustfmt --edition 2024 on files in src/. Until then the gate stops there for every ticket.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-format.
