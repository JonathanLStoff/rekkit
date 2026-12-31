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

# thaumrust_3: contract scenario, water washes away a tallow candle

{"name": "tallow_candle is washed away by water and drops", "level": 4, "covers": ["washed away by flowing water"], "java": "BlockCandle constructor:13 (material agi.q, circuits)", "steps": [{"command": "gamemode survival"}, {"build": {"layers": [["SSSS", "SSSS", "SSSS"], ["SSSS", "S  S", "SSSS"]], "key": {"S": "minecraft:stone"}, "at": [-1, 0, -1]}}, {"setblock": [1, 1, 0, "thaumrust_3:tallow_candle"]}, {"wait": 5}, {"expect_block": [1, 1, 0, "thaumrust_3:tallow_candle"]}, {"expect_item": ["thaumrust_3:tallow_candle", "==0"]}, {"setblock": [0, 1, 0, "minecraft:water"]}, {"wait": 40}, {"expect_block": [1, 1, 0, "minecraft:water"]}, {"setblock": [0, 1, 0, "minecraft:air"]}, {"wait": 40}, {"tp": [1, 1, 0]}, {"wait": 40}, {"expect_item": ["thaumrust_3:tallow_candle", "==1"]}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-28T22:36:46Z · @conductor

Taken into the contract, or in tc3-piston-flags.
