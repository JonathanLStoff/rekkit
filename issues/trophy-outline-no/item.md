---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# trophy outline: no attribute for the mob drop rule

TrophyHandler.onLivingDrops (TrophyHandler.java:93-121) gives a mob's trophy when the recently-hit chance formula is above 0; the outline says 'drops are the only source' but has no attribute for it. The chance depends on config (trophyDropChance, trophyDropChanceFormula), so a test needs a fixed config value; add an attribute or say it is not tested.

## Resolution

### 2026-12-30T01:48:40Z · @conductor

The outline has it as its own feature, trophy_drop_rule (two attributes); the chance is 1 in 8000, so the rule is proved by a unit test in step 3, not by a scenario.
