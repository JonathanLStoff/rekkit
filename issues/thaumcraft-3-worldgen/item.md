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

# thaumrust_3: worldgen/silverwood.rs and tree_shape.rs fail the gate's format check

make agent-gate MOD=thaumrust_3 stops at rustfmt on src/worldgen/silverwood.rs:9, :85 and src/worldgen/tree_shape.rs:420. The gate wants the older rustfmt style (use {grow, Here, ..}; if/else on several lines), so they look formatted with edition 2024.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
