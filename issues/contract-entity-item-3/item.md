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

# contract entity_item_projectile: "projectile landing becomes one item entity with the same tag, and the "

`Item` at the top of the NBT is dropped by the engine: the stack stands under `horizon:attachments`. What it expects is unchanged. Paste: {"name": "projectile landing becomes one item entity with the same tag, and the projectile is gone", "for": ["entity_item_projectile"], "level": 4, "covers": ["on ground on the server, it becomes a normal item entity with the same tag, then removes itself (the item is not duplicated: one of each)"], "steps": [{"summon": "openblocks:entity_item_projectile", "at": [0, 10, 0], "nbt": "{UUID:[I;77,1,2,4210],\"horizon:attachments\":{openblocks:{projectile:{value:{Item:{id:\"minecraft:stone\",count:3,components:{\"minecraft:custom_data\":{mark:1}}}}}}}}"}, {"wait": 30}, {"expect_entity": ["openblocks:entity_item_projectile", "==0"], "radius": 14}, {"expect_entity": ["minecraft:item", "==1"], "radius": 3}, {"ctl": ["command", "execute if entity @e[type=item,distance=..6,nbt={Item:{count:3,components:{\"minecraft:custom_data\":{mark:1}}}}]"], "expect": "Test passed. Count: 1(?![0-9])"}]}

## Resolution

### 2026-12-30T10:37:41Z · @conductor

Steps pasted; passes (ca1).
