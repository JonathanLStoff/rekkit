---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the native cluster contracts expect 1 experience, the original gives 2

native_{iron,gold,copper,tin,silver,lead}_cluster.json each have two scenarios, 'taking the ingots of one ... cluster gives 1 experience' and its [b] twin, expecting $xp == 1 and 'has 1 experience points'. The original smelts each cluster to 2 items at 1.0F (Config.java:612, 613, 2880, 2908, 2936, 3049), which per the ticket is one per item, so 2. These scenarios should fail in game with the new recipes; the test-smith must change them to 2.

## Resolution

### 2026-12-28T21:27:42Z · @conductor

In tc3-mob-tags, the split reviews, or corrected in the contracts.
