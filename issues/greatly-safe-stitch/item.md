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

# thaumrust_3: contract scenario: a golem dropped from 20 blocks keeps its health

{"name": "a straw golem dropped from 20 blocks keeps its health, a pig does not", "for": ["straw_golem"], "level": 3, "covers": [], "java": "EntityGolemBase extends the game's EntityGolem, whose fall does nothing", "area": [8, 8], "steps": [{"command": "difficulty normal"}, {"command": "gamerule natural_health_regeneration false"}, {"command": "kill @e[type=thaumrust_3:straw_golem,distance=..60]"}, {"command": "kill @e[type=minecraft:pig,distance=..60]"}, {"wait": 25}, {"summon": "thaumrust_3:straw_golem", "at": [0, 20, 4], "nbt": "{PersistenceRequired:1b}"}, {"summon": "minecraft:pig", "at": [3, 20, 4], "nbt": "{PersistenceRequired:1b,Health:100f,attributes:[{id:\"minecraft:max_health\",base:100d}]}"}, {"data": {"entity": "@e[type=thaumrust_3:straw_golem,limit=1,sort=nearest]", "path": "Health"}, "save": "before"}, {"wait": 100}, {"data": {"entity": "@e[type=minecraft:pig,limit=1,sort=nearest]", "path": "Health"}, "save": "pig"}, {"expect_value": "$pig < 90"}, {"data": {"entity": "@e[type=thaumrust_3:straw_golem,limit=1,sort=nearest]", "path": "Health"}, "save": "after"}, {"expect_value": "$after == $before"}, {"command": "kill @e[type=thaumrust_3:straw_golem,distance=..60]"}, {"command": "kill @e[type=minecraft:pig,distance=..60]"}, {"command": "gamerule natural_health_regeneration true"}]}

## Resolution

### 2026-12-29T02:22:18Z · @conductor

Done: scenarios corrected or added and played; the driver walks up to a creature and checks its aim before it clicks.
