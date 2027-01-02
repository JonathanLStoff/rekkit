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

# thaumrust_3: cargo fmt on arcane_ear.rs, arcane_levitator.rs and warding.rs

make agent-gate MOD=thaumrust_3 stops at cargo fmt --check on mods/thaumrust_3/src/arcane_ear.rs and src/arcane_levitator.rs. mods/thaumrust_3/hooks/src/glue/blocks/warding.rs (lines 13 and 495) is not formatted either. Until then the gate's later steps, with the harness dry run, do not run.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
