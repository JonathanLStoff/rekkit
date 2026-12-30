---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract scenario: a giant angry zombie is calm after a chunk reload

For item 3 (test-smith; not run). giant_angry_zombie.json: {"name": "a loaded giant angry zombie is calm and at its smallest", "level": 4, "covers": ["grows and hits harder as it is hurt"], "java": "EntityGiantBrainyZombie: anger is in no NBT method, so a loaded giant starts at 1", "area": [8, 9], "steps": [{"command": "difficulty normal"}, {"command": "time set midnight"}, {"command": "kill @e[type=thaumrust_3:giant_angry_zombie,distance=..60]"}, {"wait": 25}, {"summon": "thaumrust_3:giant_angry_zombie", "at": [4, 0, 5], "nbt": "{IsBaby:0b,PersistenceRequired:1b,NoAI:1b}"}, {"wait": 10}, {"command": "damage @e[type=thaumrust_3:giant_angry_zombie,limit=1,sort=nearest] 1 minecraft:generic"}, {"wait": 11}, {"command": "damage @e[type=thaumrust_3:giant_angry_zombie,limit=1,sort=nearest] 1 minecraft:generic"}, {"wait": 11}, {"command": "damage @e[type=thaumrust_3:giant_angry_zombie,limit=1,sort=nearest] 1 minecraft:generic"}, {"wait": 11}, {"command": "damage @e[type=thaumrust_3:giant_angry_zombie,limit=1,sort=nearest] 1 minecraft:generic"}, {"wait": 3}, {"attribute": "minecraft:scale", "target": "@e[type=thaumrust_3:giant_angry_zombie,limit=1,sort=nearest]", "save": "angry"}, {"expect_value": "$angry > 2.4"}, {"reload_chunk": true}, {"wait": 3}, {"attribute": "minecraft:scale", "target": "@e[type=thaumrust_3:giant_angry_zombie,limit=1,sort=nearest]", "save": "loaded"}, {"expect_value": "abs($loaded - 2.2) < 0.01"}, {"command": "kill @e[type=thaumrust_3:giant_angry_zombie,distance=..60]"}]}. If the reload takes longer than about 100 ticks, natural calming alone could pass it: then compare against the game time.

## Resolution

### 2026-12-28T22:19:15Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
