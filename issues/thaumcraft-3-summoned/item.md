---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: summoned firebats must drop nothing

EntityFireBat#bb:287-289 drops gunpowder only when not summoned. The loot table cannot see the summoned flag, and a search of mods/thaumrust_3/hooks/src found no 'summoned' or loot code. The firebat hook must cancel the drops.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
