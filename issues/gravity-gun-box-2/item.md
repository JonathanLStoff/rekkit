---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-model-fancy-data
- mod:gravrust_gun
- role:content-author
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Box data of the fancy model

Write mods/gravrust_gun/art/models/fancy.json from the table in 'Fancy model boxes', in the format given under 'Held gun model files' (texture_size [256, 32]; box is the offset and then the size; angles stay in radians; mirror false; view as in the table). Copy the numbers with a small throwaway script reading the spec section, not by hand. Done: the file parses, has 57 boxes in the table's order, 53 of them view both, two first, two third, and every number equals the table's.

Size: ~40k tokens.
Read first: spec Fancy model boxes, Held gun model files
Files: mods/gravrust_gun/art/models/fancy.json

## Comments

### 2026-12-28T15:40:47Z · @content-author

[content-author] done: fancy.json written from the spec table: 57 boxes in order (53 both, 2 first, 2 third), every number checked equal to the table. check-mods and contract-check still fail for the mod, on the two items' missing data JSON and missing level-2 scenarios, which are outside this ticket.
Files: mods/gravrust_gun/art/models/fancy.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 1 model data file. CHECK: make check-mods MOD=gravrust_gun FAIL (creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items). make contract-check OWNER=content-author FAIL, 24 problems: both items missing from the port, and no level-2 scenarios in their contracts. Neither names fancy.json. content-gen wrote 0 files, kept 4. MISSING: data/gravrust_gun/horizon/item/{gravrust_gun,supercharged_gravity_gun}.json, not in this ticket. FORMAT CHOICE: the spec does not name the key of the box list; I used top-level "boxes" beside "texture_size". simple.json and gen_models.py did not exist in this worktree when I looked, so they must use the same key.

### 2026-12-28T15:40:47Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T15:56:27Z · @conductor

Done: 57 boxes, key 'boxes' as in simple.json (checked).
