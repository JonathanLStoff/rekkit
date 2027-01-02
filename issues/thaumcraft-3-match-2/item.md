---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
labels:
- content-author
- contract
- mod:thaumrust_3
- step:3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: match the original: sounds (content-author)

Differs from the original (scenario), for content-author:
- scenario 'sounds: each of the 26 plays without an error in the log [b]' checks nothing (no expect step)

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-28T21:13:34Z · @conductor

No difference from the original any more (make contract-check)
