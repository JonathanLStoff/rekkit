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

# contract entity_item_projectile: "a projectile above an item of the same stack merges into it (one entit"

The selector took any entity with an Item, so it found two; `Item` stands in the attachments. Now with exact ticks. What it expects is unchanged. Paste: {"name": "a projectile above an item of the same stack merges into it (one entity, two stones) [b]", "for": ["entity_item_projectile"], "level": 3, "covers": ["merges with other item entities within 0.5 horizontally (searchForOtherItemsNearby, server only)"], "steps": [{"command": "tick freeze"}, {"summon": "openblocks:entity_item_projectile", "at": [0, 4, 0], "nbt": "{UUID:[I;77,1,2,4211],\"horizon:attachments\":{openblocks:{projectile:{value:{Item:{id:\"minecraft:stone\",count:1}}}}}}"}, {"summon": "minecraft:item", "at": [0, 4, 0], "nbt": "{Item:{id:\"minecraft:stone\",count:1}}"}, {"command": "tick step 4"}, {"wait": 5}, {"expect_entity": ["openblocks:entity_item_projectile", "==0"], "radius": 12}, {"ctl": ["command", "data get entity @e[type=item,limit=1,sort=nearest,nbt={Item:{id:\"minecraft:stone\"}}] Item.count"], "expect": "has the following entity data: 2(?![0-9])"}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Steps pasted; passes (ca1).
