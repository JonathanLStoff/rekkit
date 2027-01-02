---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: unit test for the 50% cap on vis discounts

WandManager.java:26 min(50, sum): worn gear reaches only 10, so play cannot show the cap. Test sums of 10, 50 and 60.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
