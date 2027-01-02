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

# thaumrust_3: cargo fmt fails in files of other tickets and blocks the gate

make agent-gate stops at mods/thaumrust_3/src: arcane_ear.rs, arcane_levitator.rs, magical_saplings.rs, thaumonomicon_map.rs, worldgen/silverwood.rs, worldgen/tree_shape.rs. In hooks/src/glue also blocks/thaumonomicon_map.rs and blocks/warding.rs. The main crate is edition 2021 and hooks is 2024: at least the silverwood.rs and tree_shape.rs differences look like 2024 style in a 2021 crate.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
