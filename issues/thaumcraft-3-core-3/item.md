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

# thaumrust_3: core crate fails cargo fmt --check (src/worldgen/silverwood.rs, tree_shape.rs)

make agent-gate stops there for every ticket. cargo fmt wants another import order and if/else layout than the files have, as if they were formatted with the 2024 style and the crate is checked with an older one. An earlier run also listed another core file (bounds.min_column).

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
