---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: block_step_on gives no host, so a step cannot prime at once

BlockStepOnEvent has dimension, entity, kind, state, position but no ServerHost; the S-mine is primed on the next tick from a queue instead of at the step.
