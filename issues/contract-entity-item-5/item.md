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

# contract entity_item_projectile: "a projectile with a stack of size 0 removes itself in its first tick, "

`data modify` cannot write into an entity's attachments ('Nothing changed'), and `Item` is not at the top. It is summoned with a stack of 0 instead. Added: age 5998 dies at 6000 (EntityItemProjectile line 84), which nothing covered. Paste: {"name": "a projectile with a stack of size 0 removes itself in its first tick, one of age 5998 in its second (6000), and neither drops anything [b]", "for": ["entity_item_projectile"], "level": 3, "covers": ["lifespan from the item entity's base lifespan (not checked here); an item expire event may extend it; a stack at size 0 or below removes it"], "area": [6, 6, 14], "steps": [{"command": "tick freeze"}, {"summon": "openblocks:entity_item_projectile", "at": [0, 10, 0], "nbt": "{UUID:[I;77,1,2,4214],\"horizon:attachments\":{openblocks:{projectile:{value:{Item:{id:\"minecraft:stone\",count:0}}}}}}"}, {"summon": "openblocks:entity_item_projectile", "at": [1, 10, 0], "nbt": "{UUID:[I;77,1,2,4215],\"horizon:attachments\":{openblocks:{projectile:{value:{Item:{id:\"minecraft:stone\",count:1},Age:5998}}}}}"}, {"command": "tick step 1"}, {"wait": 5}, {"expect_entity": ["openblocks:entity_item_projectile", "==1"], "radius": 100}, {"command": "tick step 1"}, {"wait": 5}, {"expect_entity": ["openblocks:entity_item_projectile", "==0"], "radius": 100}, {"expect_entity": ["minecraft:item", "==0"], "radius": 14}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Steps pasted; passes (ca1).
