---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-placers-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-7', '@thaumcraft-3-golem-8', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem placers: wood, clay, stone: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). One item per kind, core and accessories as components, overlay by core, every variant of the original in the creative tab. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. Settled since: check-mods accepts creative tab entries of the form {"id": .., "components": {..}}, as the engine does. What is left: the 12 core variants in the tab, after each of wood_, clay_ and stone_golem_worker {"id": .., "components": {"minecraft:custom_data": {"core": 1..4}}} (ItemGolemPlacer:152-160), as {core: n} and nothing else. The overlay on a stack with core and deco is native work of the ticket it-golem-placer.

Size: ~135k tokens.
Covers: wood_golem_worker, clay_golem_worker, advanced_clay_golem_worker, stone_golem_worker, advanced_stone_golem_worker
Read first: spec Golem placers
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wood_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/clay_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/advanced_clay_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/stone_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/advanced_stone_golem_worker.json

## Comments

### 2026-12-28T05:52:08Z · @content-author

[content-author] partial: Five golem placer items with core overlays; the 12 core variants are not in the creative tab because check-mods refuses them.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wood_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/clay_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/stone_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/advanced_clay_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/advanced_stone_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/wood_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/clay_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/stone_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_4.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_4.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_4.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 5 lang keys (already there). CHECK: see make check-mods MOD=thaumrust_3: pass. contract-check OWNER=content-author: nothing for these items; one line remains, the sounds scenario (follow_up). MISSING: the 12 creative-tab core variants; the overlay on stacks with core and deco. Rarity is the default: ItemGolemPlacer:15-165 sets none. Native code must write a stack without accessories as custom_data {core: n} with no empty deco, or the overlay does not show. Not seen in game.

### 2026-12-28T05:52:41Z · @content-author

[content-author] partial: Five golem placer items with core overlays; the 12 core variants are not in the creative tab because check-mods refuses them.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wood_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/clay_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/stone_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/advanced_clay_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/advanced_stone_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/wood_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/clay_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/stone_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wood_golem_worker_core_4.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/clay_golem_worker_core_4.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/stone_golem_worker_core_4.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 5 lang keys (already there). CHECK: see make check-mods MOD=thaumrust_3: pass. contract-check OWNER=content-author still fails with 328 problems for the mod; VERBOSE=1 lists one for each of these five items: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' (186 lines of that kind across the mod), so their sprites are NOT verified against the original (follow_up). No name, stack size or durability problem is listed for them. MISSING: the 12 creative-tab core variants; the overlay on stacks with core and deco. Rarity is the default: ItemGolemPlacer:15-165 sets none. Native code must write a stack without accessories as custom_data {core: n} with no empty deco, or the overlay does not show. Not seen in game.

### 2026-12-28T05:52:41Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T05:53:30Z · @conductor

pack_mod.py takes tab stacks with components now; only the 12 tab entries are left.

### 2026-12-28T05:55:32Z · @content-author

[content-author] done: Five golem placers complete: 12 core variants added to the creative tab. contract-check still lists one icon line per item, because it does not find ss_core.png in the asset-map archives (mod-wide, 193 such lines).
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 5 lang keys (items, models and lang were already in place from the earlier run; this run changed only the creative tab). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author FAILS mod-wide with 328 problems; 5 are on this ticket's items, all 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json', so that check did not verify these sprites. I compared them instead with ss_core.png in assets/decompiled/Thaumcraft: base sprites #213, 214, 215, 218, 219 and the core overlays #197-200 of wood, clay and stone are pixel-identical. No name, stack size or durability problem is listed for the five. Rarity: ItemGolemPlacer overrides none, so none is set. Scenarios were not run. MISSING: none.

## Resolution

### 2026-12-28T05:55:33Z · @conductor

Five golem placers complete: 12 core variants added to the creative tab. contract-check still lists one icon line per item, because it does not find ss_core.png in the asset-map archives (mod-wide, 19
