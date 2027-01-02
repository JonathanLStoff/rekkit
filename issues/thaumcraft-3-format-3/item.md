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

# thaumrust_3: format the files that stop make agent-gate

cargo fmt --check fails on src/arcane_ear.rs, src/arcane_levitator.rs, src/magical_saplings.rs, src/thaumonomicon_map.rs, src/worldgen/silverwood.rs, src/worldgen/tree_shape.rs, hooks/src/glue/blocks/thaumonomicon_map.rs and hooks/src/glue/blocks/warding.rs. The src/worldgen ones look formatted in the 2024 style while mods/thaumrust_3/Cargo.toml is edition 2021.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
