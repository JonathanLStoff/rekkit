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

# openblocks contract hangglider: 'another item is held' can start with the last scenario's glider still out

The harness clears and gives the item in quick succession; under load both fall within one tick, the old glider lasts (EntityHangGlider.isGliderValid, lines 59-68) and the first click puts it away. The scenario now holds a stone first. Passed in gl8. Paste: {"name": "the glider is removed when another item is held, and does not come back when the hang glider is held again [b]", "level": 3, "covers": ["the glider is valid only while this item is the held item (main hand) and the player is in the same dimension"], "steps": [{"hold": "minecraft:stone"}, {"wait": 20}, {"expect_entity": ["openblocks:hang_glider", "==0"], "radius": 3}, {"hold": "openblocks:hangglider"}, {"use_item": true}, {"wait": 5}, {"expect_entity": ["openblocks:hang_glider", "==1"], "radius": 3}, {"hold": "minecraft:stone"}, {"wait": 5}, {"expect_entity": ["openblocks:hang_glider", "==0"], "radius": 3}, {"hold": "openblocks:hangglider"}, {"wait": 5}, {"expect_entity": ["openblocks:hang_glider", "==0"], "radius": 3}]}

## Resolution

### 2026-12-30T17:26:13Z · @conductor

Corrected steps pasted; passes in gl8 and gl11.
