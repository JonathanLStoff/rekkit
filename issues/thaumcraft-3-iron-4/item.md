---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-accessories-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-iron-2', '@thaumcraft-3-iron-3', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Iron guardian accessories: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~105k tokens.
Covers: golem_dart_launcher, golem_visor, golem_iron_plating
Read first: spec Golem cores and accessories, Golem base entity, Iron golem guardian entity
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_dart_launcher.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_visor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_iron_plating.json

## Comments

### 2026-12-28T05:55:40Z · @content-author

[content-author] done: Dart Launcher, Visor and Iron Plating have their item definitions, 'Accessory: ...' names and creative-tab entries. check-mods passes; contract-check still lists one icon problem for each, because it cannot find ss_core.png.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_dart_launcher.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_visor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_iron_plating.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: done. COUNTS: 0 blocks, 3 items, 0 recipes, 0 loot tables, 3 lang keys (corrected). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author is NOT clean: 328 problems mod-wide. With VERBOSE=1, each of these 3 items has exactly one: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json'. Checked by hand instead: the three PNGs are pixel-identical to cells 233, 234 and 235 of assets/extracted/thaumrust_3/thaumcraft/resources/ss_core.png. Rarity is common: ItemGolemDecoration:9-39 has no rarity override. Stack 64 (line 12), no durability. Client items and models already existed and were kept. No tags or recipes written: the ticket names none for these items. The scenarios were not run (step 8). MISSING: none.

## Resolution

### 2026-12-28T05:55:40Z · @conductor

Dart Launcher, Visor and Iron Plating have their item definitions, 'Accessory: ...' names and creative-tab entries. check-mods passes; contract-check still lists one icon problem for each, because it
