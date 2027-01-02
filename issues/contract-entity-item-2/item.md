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

# contract entity_item_projectile: "projectile falls 10 blocks in 22 ticks: still in the air after 21, an "

`wait 20` lasted 25 ticks in the game, and `Item` at the top of the NBT is dropped by the engine (the stack stands under `horizon:attachments`). It now steps the ticks exactly: still in the air after 21, on the ground after 22 (0.04 a tick, 10 blocks: n(n+1)/50 >= 10 at n = 22). The old text said 20 and 23: narrower, not another rule. Paste: {"name": "projectile falls 10 blocks in 22 ticks: still in the air after 21, an item on the ground after 22", "for": ["entity_item_projectile"], "level": 3, "covers": ["gravity 0.04 a tick downwards; moves with collision; a lava cell (field_151587_i; water does nothing) bounces it up at 0.2 with a fizz sound and random sideways motion"], "steps": [{"command": "tick freeze"}, {"summon": "openblocks:entity_item_projectile", "at": [0, 10, 0], "nbt": "{UUID:[I;77,1,2,4209],\"horizon:attachments\":{openblocks:{projectile:{value:{Item:{id:\"minecraft:stone\",count:1}}}}}}"}, {"command": "tick step 21"}, {"wait": 5}, {"expect_entity": ["openblocks:entity_item_projectile", "==1"], "radius": 14}, {"command": "tick step 1"}, {"wait": 5}, {"expect_entity": ["openblocks:entity_item_projectile", "==0"], "radius": 14}, {"expect_entity": ["minecraft:item", "==1"], "radius": 3}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T10:37:41Z · @conductor

Exact ticks; passes (ca1).
