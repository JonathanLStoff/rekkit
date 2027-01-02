---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-cores
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-11', '@thaumcraft-3-golem-12', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem cores: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~135k tokens.
Covers: golem_animation_core_basic, golem_animation_core_speed, golem_animation_core_intelligence, golem_animation_core_perception, golem_animation_core_strength
Read first: spec Golem cores and accessories
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_basic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_speed.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_perception.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_strength.json

## Comments

### 2026-12-28T05:52:49Z · @content-author

[content-author] done: The five golem animation cores have item definitions (stack 64, rare, gray tooltip line) and creative-tab entries.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_basic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_speed.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_perception.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_strength.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 5 lang keys (already present, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check still fails for the mod as a whole (328 content-author problems, mostly registry entries not yet ported). The tooltip line is a default minecraft:lore component, the same form the contract's B scenario compares with; not looked at in game. Models, client items and names already existed and content-gen kept them. MISSING: none of this ticket's entries.

### 2026-12-28T05:53:23Z · @content-author

[content-author] done: The five golem animation cores have item definitions (stack 64, rare, gray tooltip line) and creative-tab entries; their sprite check cannot run because asset-map.json names no source archive.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_basic.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_speed.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_perception.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_animation_core_strength.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
This replaces an earlier report for this bead, written before the icon problem below was seen. COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 5 lang keys (already present, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check is not clean: 328 content-author problems mod-wide, and one for each of these five items, the same one: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json'. So the sprites are NOT verified by the check: the five PNGs exist and their asset-map slices use the contract indexes 181-185, but pixels were not compared. No name, stack size or durability problem is reported for them. The tooltip line is a default minecraft:lore component, the same form the contract's B scenario compares with; not looked at in game. Models, client items and names already existed and content-gen kept them. MISSING: none of this ticket's entries.

### 2026-12-28T05:53:23Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-golem-17: Error: validation: issue thaumcraft-3-golem-17 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T05:52:49Z · @conductor

The five golem animation cores have item definitions (stack 64, rare, gray tooltip line) and creative-tab entries.
