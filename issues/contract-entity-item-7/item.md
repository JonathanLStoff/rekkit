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

# contract entity_item_projectile: "gravity pulls the projectile down and a lava cell holds it up instead "

`Item` stands in the attachments (without it nothing is fireproof, and it burns); on 10 by 10 blocks it could drift off the lava, now 14 by 14 and 40 ticks. What it expects is unchanged. Paste: {"name": "gravity pulls the projectile down and a lava cell holds it up instead of landing [b]", "for": ["entity_item_projectile"], "level": 3, "covers": ["gravity 0.04 a tick downwards; moves with collision; a lava cell (field_151587_i; water does nothing) bounces it up at 0.2 with a fizz sound and random sideways motion"], "area": [14, 14], "steps": [{"ctl": ["command", "fill {x} {y} {z} ~13 ~ ~13 minecraft:lava"], "at": [-2, 0, -2]}, {"summon": "openblocks:entity_item_projectile", "at": [4, 2, 4], "nbt": "{UUID:[I;77,1,2,4212],\"horizon:attachments\":{openblocks:{projectile:{value:{Item:{id:\"minecraft:netherite_ingot\",count:1}}}}}}"}, {"wait": 40}, {"expect_entity": ["openblocks:entity_item_projectile", "==1"], "radius": 16}, {"expect_entity": ["minecraft:item", "==0"], "radius": 16}]}

## Resolution

### 2026-12-30T10:37:42Z · @conductor

Steps pasted; passes (ca1).
