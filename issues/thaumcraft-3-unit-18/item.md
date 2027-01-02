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

# thaumrust_3: unit test for the 50% cap on the worn vis discount

WandManager#spendCharge:26 caps the total at 50, but the original's gear gives 10 at most, so no scenario can reach it. A total of 60 must still make 100 vis cost 50.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
