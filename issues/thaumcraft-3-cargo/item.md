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

# thaumrust_3: cargo fmt differences stop agent-gate

make agent-gate stops at cargo fmt --check on src/items/connected_logs.rs (click_wear). cargo fmt --check on the hooks crate also differs in hooks/src/glue/entities/golems/goals_common.rs (begin, the creeper search) and hooks/src/lib.rs (right_click_block, block_animate_tick).

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
