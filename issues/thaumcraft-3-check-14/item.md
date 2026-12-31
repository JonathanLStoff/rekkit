---
created: 2026-12-27
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check the 54 draft entries of e2e_actions.json

make e2e-gen added 30 while this ticket ran; none is checked.

## Resolution

### 2026-12-29T06:55:42Z · @conductor

The drafts are gone: tests/e2e_actions.json holds none; the contract's scenarios took their place.
