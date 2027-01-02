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

# flag scenario 'sneaking with use on a stone top places no flag': pattern cannot match

The answer ends in 'minecraft:air', the pattern asks for a character after it. Only the pattern changes. Paste: [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"hold": "openblocks:flag"}, {"tp": [-1, 0, 0]}, {"look": [-90, 32]}, {"key": "shift", "action": "down"}, {"wait": 5}, {"use": "openblocks:flag", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"key": "shift", "action": "up"}, {"wait": 5}, {"expect_block": [0, 1, 0, "minecraft:air(?![a-z_])"]}]

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Pattern corrected; passes (da2).
