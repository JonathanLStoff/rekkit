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

# contract cannon: "a new cannon points up 45 degrees and sinks to level (target pitch 0):"

CHANGES WHAT IS EXPECTED. TileEntityCannon line 47 `targetPitch = new SyncableDouble()` is 0, and line 72 lets the pitch sink by a twentieth a tick from 45 to 0. So only a cannon placed that very tick shoots 49 blocks; the shot comes 1 to 20 ticks later (pitch 43 to 16) and lands 27 to 50 blocks away, and one that has stood for a while shoots level, 5 to 12 blocks. Paste: {"name": "a new cannon points up 45 degrees and sinks to level (target pitch 0): a shot in its first 20 ticks lands 27 to 50 blocks south, one after 200 ticks 5 to 12 [b]", "for": ["cannon", "entity_item_projectile"], "level": 4, "covers": ["fires an EntityItemProjectile (entity_item_projectile) at block centre (+0.5, +0.5, +0.5) with pickup delay 20 and the motion from pitch, yaw and speed", "state: pitch starts 45.0, yaw 0.0, speed 1.4; pitch eases 1/20 of the gap per tick, speed eases 1/20, yaw turns 3 degrees a tick and snaps when within 3"], "area": [6, 60], "steps": [{"command": "tick freeze"}, {"setblock": [-1, 0, 0, "minecraft:chest"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:stone 1"], "at": [-1, 0, 0]}, {"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"setblock": [0, 0, 0, "openblocks:cannon"]}, {"command": "tick step 20"}, {"wait": 5}, {"command": "tick unfreeze"}, {"wait": 60}, {"expect_entity": ["openblocks:entity_item_projectile", "==0"], "radius": 100}, {"expect_entity": ["minecraft:item", "==1"], "radius": 60}, {"expect_entity": ["minecraft:item", "==0"], "radius": 24}, {"wait": 150}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:dirt 1"], "at": [-1, 0, 0]}, {"wait": 40}, {"expect_entity": ["minecraft:item", "==1"], "radius": 14}, {"expect_entity": ["minecraft:item", "==0"], "radius": 5}]}

## Resolution

### 2026-12-30T22:03:41Z · @conductor

The scenario follows TileEntityCannon (pitch sinks from 45 to 0); it passed in ca3 after the failure in ca1.
