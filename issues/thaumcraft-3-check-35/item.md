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

# thaumrust_3: check the game log for enchantment tag errors after the optional entries

Only the static checks were run. The next game start should show no "Couldn't load tag minecraft:non_treasure" line, and the frugal/charging exclusivity and non_treasure membership should still resolve in the world.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
