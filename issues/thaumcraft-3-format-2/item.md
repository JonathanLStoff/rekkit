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

# thaumrust_3: format six files so that agent-gate gets past cargo fmt

make agent-gate stops at cargo fmt --check of mods/thaumrust_3/Cargo.toml (edition 2021) for src/arcane_ear.rs, arcane_levitator.rs, magical_saplings.rs, thaumonomicon_map.rs, worldgen/silverwood.rs, worldgen/tree_shape.rs; at least the last two are in the 2024 style. In the hooks crate glue/blocks/thaumonomicon_map.rs and warding.rs also differ. None belongs to this ticket.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
