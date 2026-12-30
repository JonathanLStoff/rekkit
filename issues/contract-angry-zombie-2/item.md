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

# contract angry_zombie: Smite hurts it more

No scenario proves sensitive_to_smite. Written but not run against the game. The attribute in `covers` must be added to the outline. Scenario: {"name":"Smite V hurts an angry zombie more than the same sword without it","level":3,"covers":["Smite hurts it more"],"java":"EntityBrainyZombie extends qr (EntityZombie): creature attribute UNDEAD, not overridden","area":[6,8],"steps":[{"command":"difficulty normal"},{"command":"time set midnight"},{"command":"kill @e[type=thaumrust_3:angry_zombie,distance=..60]"},{"wait":25},{"summon":"thaumrust_3:angry_zombie","at":[0,0,3],"nbt":"{IsBaby:0b,PersistenceRequired:1b,NoAI:1b}"},{"wait":10},{"command":"attribute @e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest] minecraft:max_health base set 200"},{"command":"attribute @e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest] minecraft:armor base set 0"},{"command":"data merge entity @e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest] {Health:200f}"},{"hold":"minecraft:iron_sword"},{"wait":25},{"attack":"thaumrust_3:angry_zombie","save":"plain"},{"hold":"minecraft:iron_sword[enchantments={\"minecraft:smite\":5}]"},{"wait":25},{"attack":"thaumrust_3:angry_zombie","save":"smite"},{"expect_value":"$smite > $plain + 8"},{"command":"kill @e[type=thaumrust_3:angry_zombie,distance=..60]"}]}

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.
