---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-resources-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-resources-3', '@thaumcraft-3-resources-4', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Resources 2 of 2: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: enchanted_fabric, flux_filter, knowledge_fragment, mirrored_glass
Read first: spec Resources and shards
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/enchanted_fabric.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/flux_filter.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/knowledge_fragment.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/mirrored_glass.json

## Comments

### 2026-12-28T06:16:01Z · @content-author

[content-author] done: Item definitions for enchanted_fabric, flux_filter, knowledge_fragment and mirrored_glass written and added to the creative tab; check-mods passes. contract-check still reports one sprite line per item, because it cannot find ss_world.png through asset-map.json (mod-wide, not a file of this ticket).
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/enchanted_fabric.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/flux_filter.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/knowledge_fragment.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/mirrored_glass.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: blocks 0, items 4, recipes 0, loot tables 0, lang keys 4 (already present). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author does not pass: 327 problems mod-wide when run; for these four items the only line is 'icon: no thaumcraft/resources/ss_world.png in the archives of asset-map.json', so their sprites are NOT verified against the original by the check. No name, stack size or durability problem is reported for them. The four PNGs exist and were looked at (blue cloth, gold-framed filter, tan fragment, pale glass pane), not compared with the sheet. Client items, models and lang keys were already there and content-gen kept them. Stack 64 (ItemResource.java:13), no rarity override in the class so common; right-click acts only for meta 0 (ItemResource.java:104-117), so these four are plain items on the iron_nugget template like quicksilver. No scenario was played. MISSING: none of the four.

## Resolution

### 2026-12-28T06:16:02Z · @conductor

Item definitions for enchanted_fabric, flux_filter, knowledge_fragment and mirrored_glass written and added to the creative tab; check-mods passes. contract-check still reports one sprite line per ite
