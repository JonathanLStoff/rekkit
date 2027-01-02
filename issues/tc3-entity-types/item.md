---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: entity types of falling goo, magic item and following item

Three entity types that the hooks register renderers for have no content file, so the game leaves them out: falling flux goo, the magic item and the following item cannot spawn.
(Tickets thaumcraft-3-add-7 and -add-8 were closed as done, but the files are not there.)
Add to `mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/`, in the shape of `alumentum.json` beside them:
- `falling_flux_goo.json`: `{ "template": "minecraft:snowball", "item": "thaumrust_3:flux_goo" }` if flux_goo has an item, else another item of ours no other type names
- `magic_item.json` and `following_item.json`: the same template; each entity type needs an item of its own (planning/mods/thaumrust_3.engine/entities.md, "one type per item")
Check the names against `glue/entities/falling_goo.rs` and `special_items.rs` in mods/thaumrust_3/hooks/src.
Done: the three files exist, their lang names (`entity.thaumrust_3.<name>`) too, `make check-mods MOD=thaumrust_3` passes. List the files in your report.

## Comments

### 2026-12-28T15:13:31Z · @content-author

[content-author] done: Added the entity types falling_flux_goo, magic_item and following_item with their lang names; check-mods passes. Spawning was not tested in the game. contract-check still fails on 55 problems, none about these files.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/falling_flux_goo.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/magic_item.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/following_item.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 3 lang keys, 3 entity types. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check MOD=thaumrust_3 OWNER=content-author FAIL (55 problems, all on other entries; see follow_ups). content-gen: 0 files written, 580 kept. MISSING: none for this ticket. Ids match FALLING_GOO in falling_goo.rs and MAGIC_ITEM / FOLLOWING_ITEM in special_items.rs. All use the minecraft:snowball template. Items, one per type, none named by another type: falling_flux_goo = flux_goo (the block has an item), magic_item = thaumonomicon, following_item = quicksilver_drop. The last two are my choice, only to satisfy one type per item; the stack drawn comes from the hooks' attachment. The lang names are plain English of the ids, not checked against the original.

## Resolution

### 2026-12-28T15:13:31Z · @conductor

Added the entity types falling_flux_goo, magic_item and following_item with their lang names; check-mods passes. Spawning was not tested in the game. contract-check still fails on 55 problems, none ab
