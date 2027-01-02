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

# openblocks scaffolding contract: the default rate leaves about 121 of 256 after 3 ticks, not 150

random_tick_speed 4096 picks a cell of the section Poisson(1) times a tick, and each pick rolls 1/4: exp(-3/4) x 256 = 121, spread 8. The contract counted one roll at most. Seen: 122. Name: '... about 0.22 of the scaffoldings go per tick, so about 121 of 256 stand after 3 ticks'. Paste: {"area": [16, 16], "steps": [{"settings": {"scaffolding.despawnRate": 4}}, {"command": "tick freeze"}, {"command": "gamerule random_tick_speed 4096"}, {"build": {"layers": [["SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS"]], "key": {"S": "openblocks:scaffolding"}, "at": [0, 0, 0]}}, {"command": "tick step 3"}, {"expect_blocks": [0, 0, 0, 15, 0, 15, "openblocks:scaffolding", ">=89"]}, {"expect_blocks": [0, 0, 0, 15, 0, 15, "openblocks:scaffolding", "<=153"]}, {"build": {"layers": [["SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSS"]], "key": {"S": "minecraft:air"}, "at": [0, 0, 0]}}, {"command": "gamerule random_tick_speed 3"}, {"command": "tick unfreeze"}, {"settings": {"scaffolding.despawnRate": 4}}]}

## Resolution

### 2026-12-30T05:19:48Z · @conductor

Checked the sum: about one pick per cell and tick, a quarter each, gives exp(-3/4) x 256 = 121; passes (run s5).
