---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract of warded_jar and brain_in_a_jar should say light 9

The warded_jar contract notes say 'no light', but BlockJar:18 calls this.a(0.66F), the light setter (BlockCandle:19 uses the same call with 0.9375F for its light 14): 0.66 x 15 = 9. The port has light 9. No scenario read for this ticket depends on it.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-aura.
