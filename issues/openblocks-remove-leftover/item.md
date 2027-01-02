---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: remove the leftover debug line and temporary contract file of the gadgets work

See LEFT (1) and (2). While zz_gadgets.json is there, the harness plays its scenarios as if they were the contract's.

## Resolution

### 2026-12-30T22:03:42Z · @conductor

No debug lines are left in src and hooks/src outside of tests, and zz_gadgets.json is gone.
