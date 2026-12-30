---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: ExBianZhong mutant is never spawned

The new qk/qr entity is created and the original mob is removed, but no spawnEntityInWorld call follows. Mobs vanish with no replacement; the PChuanRanDu path does spawn. Decide whether to fix or keep.

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

Kept as the Java (planning/classic-bug-policy.md: only crashes, dupes, corruption and desyncs are fixed).
