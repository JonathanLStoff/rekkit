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

# thaumrust_3: unit test for the vis discount cap of 50%

WandManager#spendCharge:26 caps the discount at 50, but worn gear gives 10% at most, so no scenario can reach it. Test 0, 5, 10, 50 and 60 percent on a cost of 25, with Math.round (half up).

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
