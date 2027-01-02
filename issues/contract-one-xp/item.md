---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# contract: 'one XP bottle after 40 ticks of bottling ...' cannot insert after a data merge

After a data merge the harness's insert finds a container without slots ('container is full', jjm1, jjm2, jjm3): the engine sizes a mod block's slots only when its tick first answers Changed. Game hoppers and item replace are not affected. With item replace in place of insert it passed in jjm4 (waits 25 and 30) and failed in jjm5, where the bottle was finished between the first two checks. The waits below (12 and 60) are NOT played yet. Paste: {"name": "one XP bottle after 40 ticks of bottling, the whole tank used, and no second bottle without new XP liquid", "level": 4, "covers": ["40-tick bottling needs a glass bottle, output space and a full tank; then one XP bottle, the tank emptied, sound openblocks:bottler.signal"], "steps": [{"setblock": [0, 0, 0, "openblocks:xpbottler[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {tank:{FluidName:\"xpjuice\",Amount:160}}"], "at": [0, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:glass_bottle 1"], "at": [0, 0, 0]}, {"wait": 12}, {"expect_container": [0, 0, 0, "minecraft:experience_bottle", "==0"]}, {"expect_container": [0, 0, 0, "minecraft:glass_bottle", "==1"]}, {"wait": 60}, {"expect_container": [0, 0, 0, "minecraft:experience_bottle", "==1"]}, {"expect_container": [0, 0, 0, "minecraft:glass_bottle", "==0"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:glass_bottle 1"], "at": [0, 0, 0]}, {"wait": 80}, {"expect_container": [0, 0, 0, "minecraft:experience_bottle", "==1"]}, {"expect_container": [0, 0, 0, "minecraft:glass_bottle", "==1"]}]}

## Resolution

### 2026-12-30T21:59:29Z · @conductor

The bottler scenario now counts ticks as the Java does and passed in jl2 (commit 7c26c0e0d).
