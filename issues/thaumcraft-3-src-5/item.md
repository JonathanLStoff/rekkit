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

# thaumrust_3: src/render/crystals.rs fails cargo fmt --check

agent-gate stops there: its use of crystal_core::{Spin, centre} is in the 2024 order, but the crate's edition formats it as {centre, Spin}.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
