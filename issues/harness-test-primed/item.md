---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# harness or test: primed TNT summon does not hurt a mob

summon minecraft:tnt at (5,2,4) with nbt {Fuse:1s}; a NoAI zombie at (7,1,4) lost no health in 40 ticks. Either the summoned TNT does not ignite or the harness world blocks explosions. Confirm with the game (use a player-lit TNT) before blaming the turret; scenario: 'gun_turret: a primed TNT beside it does not break it'. Spec conflict too: 'destroyed by explosions (hardness 50, blast resistance 100)' contradicts the blast-resistance fact; reword the attribute.
