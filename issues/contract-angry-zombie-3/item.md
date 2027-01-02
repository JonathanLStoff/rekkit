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

# contract angry_zombie: healing harms it, harming heals it

No scenario proves inverted_healing_and_harm. Written but not run against the game. The attribute in `covers` must be added to the outline. Scenario: {"name":"healing harms an angry zombie and harming heals it","level":3,"covers":["healing harms it and harming heals it"],"java":"EntityBrainyZombie extends qr (EntityZombie): isEntityUndead, which inverts the two instant potions; not overridden","area":[6,8],"steps":[{"command":"difficulty normal"},{"command":"time set midnight"},{"command":"kill @e[type=thaumrust_3:angry_zombie,distance=..60]"},{"wait":25},{"summon":"thaumrust_3:angry_zombie","at":[0,0,3],"nbt":"{IsBaby:0b,PersistenceRequired:1b,NoAI:1b}"},{"wait":10},{"data":{"entity":"@e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest]","path":"Health"},"save":"full"},{"command":"effect give @e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest] minecraft:instant_health 1 0"},{"wait":25},{"data":{"entity":"@e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest]","path":"Health"},"save":"healed"},{"expect_value":"$healed < $full"},{"command":"effect give @e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest] minecraft:instant_damage 1 0"},{"wait":25},{"data":{"entity":"@e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest]","path":"Health"},"save":"harmed"},{"expect_value":"$harmed > $healed"},{"command":"kill @e[type=thaumrust_3:angry_zombie,distance=..60]"}]}

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.
