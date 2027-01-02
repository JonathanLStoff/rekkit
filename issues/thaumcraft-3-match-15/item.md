---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
labels:
- contract
- domain-builder
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: match the original: giant_angry_zombie (domain-builder)

Differs from the original (live 11_entity), for domain-builder:
- thaumrust_3:giant_angry_zombie minecraft:armor: no number in the reply ({"chat": ["Entity Giant Angry Zombie has no attribute Armor"], "ok": true, "value": null})
- thaumrust_3:giant_angry_zombie minecraft:scale: no number in the reply ({"chat": ["Entity Giant Angry Zombie has no attribute Scale"], "ok": true, "value": null})
- thaumrust_3:giant_angry_zombie killed drops thaumrust_3:zombie_brain (its loot table): got 0, expected >= 1
- thaumrust_3:giant_angry_zombie killed drops thaumrust_3:thaumium_ingot (its loot table): got 0, expected >= 1
- thaumrust_3:giant_angry_zombie killed drops minecraft:carrot (its loot table): got 0, expected >= 1
- thaumrust_3:giant_angry_zombie killed drops minecraft:potato (its loot table): got 0, expected >= 1
- thaumrust_3:giant_angry_zombie killed drops thaumrust_3:amber (its loot table): got 0, expected >= 1

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:06Z · @conductor

No difference from the original any more (make contract-check)
