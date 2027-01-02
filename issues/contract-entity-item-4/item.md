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

# contract entity_item_projectile: "cannon fires the projectile with pickup delay 20 (delay plus age is 20"

`PickupDelay` and `Age` stand under `horizon:attachments`; with exact ticks delay + age is exactly 20 (it said at least 20). Paste: {"name": "cannon fires the projectile with pickup delay 20 (delay plus age is 20) [b]", "for": ["entity_item_projectile", "cannon"], "level": 3, "covers": ["its pickup delay is set to 20 by the cannon at fire time (not by the entity itself)"], "steps": [{"command": "tick freeze"}, {"setblock": [-1, 0, 0, "minecraft:chest"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:stone 1"], "at": [-1, 0, 0]}, {"setblock": [1, 0, 0, "minecraft:redstone_block"]}, {"setblock": [0, 0, 0, "openblocks:cannon"]}, {"command": "tick step 20"}, {"wait": 5}, {"command": "data get entity @e[type=openblocks:entity_item_projectile,limit=1] \"horizon:attachments\".openblocks.projectile.value.PickupDelay", "save": "delay"}, {"command": "data get entity @e[type=openblocks:entity_item_projectile,limit=1] \"horizon:attachments\".openblocks.projectile.value.Age", "save": "age"}, {"expect_value": "$delay + $age == 20"}, {"command": "tick unfreeze"}], "area": [6, 60]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Steps pasted; passes (ca1).
