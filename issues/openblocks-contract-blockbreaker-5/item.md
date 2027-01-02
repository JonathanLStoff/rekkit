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

# openblocks.contract/blockbreaker.json: add 'the active texture is there for five ticks and gone in the sixth'

New: TileEntityBlockBreaker.java:48-58, counted with a frozen game. Paste: {"name": "the active texture is there for five ticks and gone in the sixth", "for": ["blockbreaker"], "level": 3, "covers": ["textures: UP blockBreaker, UP while activated blockBreaker_active, DOWN blockBreaker_bottom, EAST/WEST/NORTH/SOUTH blockBreaker_side (faces are the unrotated ones, then rotated by facing)"], "steps": [{"setblock": [0, 1, 1, "openblocks:blockbreaker[facing=north]"]}, {"look": [0, 0]}, {"wait": 40}, {"photo": "idle"}, {"command": "tick freeze"}, {"setblock": [1, 1, 1, "minecraft:redstone_block"]}, {"wait": 5}, {"expect_block": [0, 1, 1, "active[^a-z]+true"]}, {"expect_photo": {"name": "lit", "diff_from": "idle", "region": [0.3, 0.2, 0.7, 0.8], "min_changed": 10}}, {"command": "tick step 5"}, {"wait": 3}, {"expect_block": [0, 1, 1, "active[^a-z]+true"]}, {"command": "tick step 1"}, {"wait": 3}, {"expect_block": [0, 1, 1, "active[^a-z]+false"]}, {"command": "tick unfreeze"}, {"wait": 5}, {"expect_photo": {"name": "late", "diff_from": "lit", "region": [0.3, 0.2, 0.7, 0.8], "min_changed": 10}}]}

## Resolution

### 2026-12-30T09:31:35Z · @conductor

Scenario added; passes (wa1).
