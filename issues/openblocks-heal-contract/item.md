---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks heal contract: read health after a wait, and count ticks with tick freeze + tick step 100

Both level 3 scenarios save `hurt` at once after the damage command: add {wait: 10}. The survivor's `== 5`: `tick freeze`, tp into the box, wait 10, save, `tick step 100`, wait 130, save, `tick unfreeze`; played so, it is exactly 5.

## Resolution

### 2026-12-30T04:06:40Z · @conductor

Corrected with tick freeze and tick step 100; passes.
