---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: decide whether the EMP forcefield energy drain is kept as the no-op it is in the Java

ExDianCiWave computes (int) worldObj.t.nextFloat() * max, which is always 0; the port keeps it unless a person says otherwise.

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

Kept as the Java (planning/classic-bug-policy.md: only crashes, dupes, corruption and desyncs are fixed).
