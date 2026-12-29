---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:entities-tags
- mod:gravrust_gun
- role:content-author
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Block tags: chest type, grabable, pullable, forbidden

The four block tags of the table in 'Which blocks the gun takes', exactly its entries; cannot_grab is an empty list, `replace` false in all. Done: make check-mods MOD=gravrust_gun accepts them.

Size: ~40k tokens.
Read first: spec Which blocks the gun takes
Files: mods/gravrust_gun/content/data/gravrust_gun/tags/block/chest_type.json, mods/gravrust_gun/content/data/gravrust_gun/tags/block/grabable_shapes.json, mods/gravrust_gun/content/data/gravrust_gun/tags/block/pullable_shapes.json, mods/gravrust_gun/content/data/gravrust_gun/tags/block/cannot_grab.json

## Comments

### 2026-12-28T15:39:09Z · @content-author

[content-author] done: The four gravrust_gun block tags are written exactly as in the spec table; make check-mods MOD=gravrust_gun passes.
Files: mods/gravrust_gun/content/data/gravrust_gun/tags/block/chest_type.json, mods/gravrust_gun/content/data/gravrust_gun/tags/block/grabable_shapes.json, mods/gravrust_gun/content/data/gravrust_gun/tags/block/pullable_shapes.json, mods/gravrust_gun/content/data/gravrust_gun/tags/block/cannot_grab.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys, 4 block tags. CHECK: make check-mods MOD=gravrust_gun pass (4 content files). MISSING: none for this ticket. make contract-check MOD=gravrust_gun OWNER=content-author FAILS with 24 problems, all about the two items gravrust_gun and supercharged_gravity_gun, none about the tags: 2 'in the contract, not in the port' (the item data files), 20 attributes with no level-2 scenario, 2 'needs a level-2 scenario'. make content-gen was run as the brief asks; it wrote six item files (2 item models, 2 items/, en_us.json, the creative tab). The creative tab made check-mods fail because the items' horizon/item JSON does not exist yet, so I deleted those six files (all untracked and created by that run). The item work must run make content-gen MOD=gravrust_gun again and write both horizon/item files with it. Those are not in this ticket and I did not check whether another ticket covers them.

## Resolution

### 2026-12-28T15:39:09Z · @conductor

The four gravrust_gun block tags are written exactly as in the spec table; make check-mods MOD=gravrust_gun passes.
