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

# thaumrust_3: fix the clippy error in golems/lid.rs:233 and run make agent-gate again

clippy::cloned_ref_to_slice_refs on assert_eq!(left, [west.clone()]) fails the gate for the whole mod. Outside this ticket's paths.

## Resolution

### 2026-12-29T02:22:37Z · @conductor

Done by a later ticket or contract change; the gate passes.
