---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract A: wand_of_the_apprentice expects a straw golem with a Top Hat to have 15 health, the Java gives 13

planning/mods/thaumrust_3.contract/wand_of_the_apprentice.json lines 195 and 217 expect 15. EntityGolemStraw#aT:51-53 is super.aT() - 2, so 10 + 5 - 2 = 13; straw_golem.json already says 13. A correct port would fail that scenario.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
