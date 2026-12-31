---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: no scenario measures the damage taken with the Sword of the Zephyr held up

The halving is only proven by a unit test on the item JSON. A scenario should hit the player for a known amount with and without right-click held and expect (damage + 1) / 2.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Scenario added to sword_of_the_zephyr: 7 without, 4 with right-click held; passes.
