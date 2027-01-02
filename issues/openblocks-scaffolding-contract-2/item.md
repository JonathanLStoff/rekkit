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

# openblocks scaffolding contract: `insert` puts the fuel into the furnace's input slot

Slot 0 got the scaffolding, slot 1 the cobblestone, so nothing burned. Paste: {"steps": [{"setblock": [0, 0, 0, "minecraft:furnace[facing=north,lit=false]"]}, {"command": "tick freeze"}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 8"], "at": [0, 0, 0]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with openblocks:scaffolding 2"], "at": [0, 0, 0]}, {"command": "tick step 5"}, {"expect_container": [0, 0, 0, "openblocks:scaffolding", "==1"]}, {"command": "tick step 85"}, {"expect_container": [0, 0, 0, "openblocks:scaffolding", "==1"]}, {"command": "tick step 20"}, {"expect_container": [0, 0, 0, "openblocks:scaffolding", "==0"]}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T05:19:47Z · @conductor

Fuel goes into the fuel slot; passes (run s4).
