---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: alumentum item use must call throw_alumentum and stop the engine's own throw

The engine throws a thrown type's item by itself at snowball speed with the snowball's sound and cooldown. The use hook (items/use_items.rs) must cancel that, call projectiles::throw_alumentum (speed 0.75, bow sound) and use up one outside creative. Using the frost_shard item must likewise not throw a shard, if players can get that item.

## Resolution

### 2026-12-28T04:56:52Z · @conductor

Now in the text of the tickets it-alumentum and it-wand-frost-hellrod.
