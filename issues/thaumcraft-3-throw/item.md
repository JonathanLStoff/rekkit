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

# thaumrust_3: throw_alumentum and shoot_frost_shard still have no caller

items/use_items.rs must call projectiles::throw_alumentum (tickets thaumcraft-3-alumentum-3 and -4) and items/attack_wands.rs projectiles::shoot_frost_shard (thaumcraft-3-wand-5). Until then clippy reports them and HAND_SPEED, throw_pitch and shard_speed as never used.

## Resolution

### 2026-12-28T04:56:52Z · @conductor

Now in the text of the tickets it-alumentum and it-wand-frost-hellrod.
