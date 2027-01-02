---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks ladder contract: a scenario for its burn time

Played and passed. Paste: {"steps": [{"setblock": [0, 0, 0, "minecraft:furnace[facing=north,lit=false]"]}, {"command": "tick freeze"}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 8"], "at": [0, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with openblocks:ladder 2"], "at": [0, 0, 0]}, {"command": "tick step 5"}, {"expect_container": [0, 0, 0, "openblocks:ladder", "==1"]}, {"command": "tick step 285"}, {"expect_container": [0, 0, 0, "openblocks:ladder", "==1"]}, {"command": "tick step 20"}, {"expect_container": [0, 0, 0, "openblocks:ladder", "==0"]}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T05:19:47Z · @conductor

Burn scenario added; passes (run s4 set).
