---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-model-simple-data
- mod:gravrust_gun
- role:content-author
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Box data of the simple model

Write mods/gravrust_gun/art/models/simple.json from the table in 'Simple model boxes', in the format given under 'Held gun model files' (texture_size [64, 32]; box is the offset and then the size; mirror false; view as in the table). Copy the numbers with a small throwaway script reading the spec section, not by hand. Done: the file parses, has 19 boxes in the table's order, 17 of them view both, one first, one third, and every number equals the table's.

Size: ~30k tokens.
Read first: spec Simple model boxes, Held gun model files
Files: mods/gravrust_gun/art/models/simple.json

## Comments

### 2026-12-28T15:40:39Z · @content-author

[content-author] done: simple.json written from the spec table: 19 boxes in order, 17 both, 1 first, 1 third, every number equal to the table. check-mods and contract-check fail on the mod's items, which are outside this ticket.
Files: mods/gravrust_gun/art/models/simple.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/gravrust_gun.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_gravity_gun.json, mods/gravrust_gun/content/assets/gravrust_gun/items/gravrust_gun.json, mods/gravrust_gun/content/assets/gravrust_gun/items/supercharged_gravity_gun.json, mods/gravrust_gun/content/assets/gravrust_gun/lang/en_us.json, mods/gravrust_gun/content/data/gravrust_gun/horizon/creative_tab/gravrust_gun.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys authored by hand; 1 model data file with 19 boxes. VERIFIED: a throwaway script wrote the file from the spec section, parsed it again and compared every cell, the order and the view counts with the table. The spec does not name the key that holds the box list: I used "boxes", next to "texture_size"; gen_models.py does not exist yet and must read that key, and fancy.json should use the same one. GENERATED: the six files under content/ came from the `make content-gen` run the brief asks for, not from this ticket's work. CHECK: make check-mods MOD=gravrust_gun FAIL: creative_tab/gravrust_gun.json (one of the generated files) names gravrust_gun:gravrust_gun, which has no item data JSON yet. make contract-check OWNER=content-author FAIL, 24 problems: 2 missing items, 22 about level-2 scenarios missing from the contracts. None is about simple.json. MISSING: data/gravrust_gun/horizon/item/{gravrust_gun,supercharged_gravity_gun}.json, not in this ticket.

## Resolution

### 2026-12-28T15:40:39Z · @conductor

simple.json written from the spec table: 19 boxes in order, 17 both, 1 first, 1 third, every number equal to the table. check-mods and contract-check fail on the mod's items, which are outside this ti
