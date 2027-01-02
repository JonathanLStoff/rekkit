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

# flag scenario 'flag breaks and drops when the stone under it is removed': pattern cannot match

Same pattern fault; only the pattern changes. Paste: [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"hold": "openblocks:flag"}, {"tp": [-1, 0, 0]}, {"look": [-90, 32]}, {"use": "openblocks:flag", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_block": [0, 1, 0, "facing[^a-z]+up"]}, {"setblock": [0, 0, 0, "minecraft:air"]}, {"wait": 10}, {"expect_block": [0, 1, 0, "minecraft:air(?![a-z_])"]}, {"expect_entity": ["minecraft:item", ">=1"], "radius": 3}]

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Pattern corrected; passes (da1).
