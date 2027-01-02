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

# thaumrust_3: two players in one golem's screen do not see each other's slot changes

From reading the engine, not played: it mirrors backed slots after the player's own click or a write through an ItemPlace, and the golem's filter is written in its attachment. The second player's view stays old until they click (nothing is duplicated: clicks use the real filter). The original syncs container slots each tick. Fix: golem_screens*.rs tick() backs the slots again (back_mod_menu_slots) when the filter changed.

## Resolution

### 2026-12-28T22:19:13Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
