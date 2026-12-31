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

# contract angry_zombie: burns by day

No scenario proves the burn_in_daylight tag. Written but not run against the game. The attribute in `covers` must be added to the outline. Scenario: {"name":"an angry zombie in the open burns by day and not at night","level":3,"covers":["burns in daylight"],"java":"EntityBrainyZombie extends qr (EntityZombie), whose onLivingUpdate burns it by day; not overridden","area":[6,8],"steps":[{"command":"difficulty normal"},{"command":"weather clear"},{"command":"time set midnight"},{"command":"kill @e[type=thaumrust_3:angry_zombie,distance=..60]"},{"wait":25},{"summon":"thaumrust_3:angry_zombie","at":[0,0,3],"nbt":"{IsBaby:0b,PersistenceRequired:1b,NoAI:1b}"},{"wait":200},{"data":{"entity":"@e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest]","path":"Health"},"save":"night"},{"expect_value":"$night == 25"},{"command":"time set noon"},{"wait":300},{"data":{"entity":"@e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest]","path":"Fire"},"save":"fire"},{"expect_value":"$fire > 0"},{"data":{"entity":"@e[type=thaumrust_3:angry_zombie,limit=1,sort=nearest]","path":"Health"},"save":"day"},{"expect_value":"$day < $night"},{"command":"time set midnight"},{"command":"kill @e[type=thaumrust_3:angry_zombie,distance=..60]"}]}

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.
