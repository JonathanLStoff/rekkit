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

# contract entity_item_projectile: "projectile entity is registered and summons as one entity"

The projectile hung 5 blocks up, outside the radius of 3; a summon needs a UUID; the game must stand still while it is read. What it expects is unchanged. Paste: {"name": "projectile entity is registered and summons as one entity", "for": ["entity_item_projectile"], "level": 1, "covers": ["registered as entity_item_projectile, a flying item that is an EntityItem subclass (3 constructors: world, world and position, world and position and stack)"], "steps": [{"command": "tick freeze"}, {"summon": "openblocks:entity_item_projectile", "at": [0, 2, 0], "nbt": "{UUID:[I;77,1,2,4208]}"}, {"command": "tick step 1"}, {"wait": 5}, {"expect_entity": ["openblocks:entity_item_projectile", "==1"], "radius": 5}, {"command": "tick unfreeze"}]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Steps pasted; passes (ca1).
