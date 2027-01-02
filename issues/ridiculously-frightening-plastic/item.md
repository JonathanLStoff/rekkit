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

# thaumrust_3: contract arcane_door 'an arcane pressure plate moves its owner's door and no other's' must press the plates with an item

It summons minecraft:armor_stand, which 1.4.7 did not have and Horizon does not report as inside a block, so the plate stays up, the door shut and the lamp dark. Replace both summons by {"summon": "minecraft:item", "at": [2, 0.2, 1], "nbt": "{Item:{id:\"minecraft:stone\",count:1},PickupDelay:32767s}"} (and at [6, 0.2, 1]), as the passing [b] scenarios do, and kill type=minecraft:item instead of armor_stand. These steps were not played.

## Resolution

### 2026-12-29T02:22:17Z · @conductor

Done: scenarios corrected or added and played; the driver walks up to a creature and checks its aim before it clicks.
