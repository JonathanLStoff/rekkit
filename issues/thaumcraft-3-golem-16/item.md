---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-placers-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-7', '@thaumcraft-3-contract-8', '@thaumcraft-3-golem-10', '@thaumcraft-3-golem-9', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem placers: tallow, straw, iron guardian: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). One item per kind, core and accessories as components, overlay by core, every variant of the original in the creative tab. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~105k tokens.
Covers: tallow_golem_worker, straw_golem_worker, iron_golem_guardian
Read first: spec Golem placers
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/tallow_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/straw_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/iron_golem_guardian.json

## Comments

### 2026-12-28T05:53:06Z · @content-author

[content-author] done: Item data, core-overlay item models and tab entries for the tallow, straw and iron guardian placers are written; check-mods passes. Not met: the creative tab has only the basic-core item of each (repo scripts reject component entries), and contract-check cannot verify the 3 sprites (sheet not found).
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/tallow_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/straw_golem_worker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/iron_golem_guardian.json, mods/thaumrust_3/content/assets/thaumrust_3/items/tallow_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/straw_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/iron_golem_guardian.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/golem_core_overlay_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/golem_core_overlay_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/golem_core_overlay_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/golem_core_overlay_4.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 3 items, 0 recipes, 0 loot tables, 3 lang keys (already present). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check still lists one content-author line for each of the 3 items: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json'; the same class of line hits 30 icons mod-wide (24 ss_core, 6 ss_world), so it is not specific to these items. The sprites were therefore not verified against the original; I only looked at the tallow sprite and overlay 1. No name, stack or durability problem is listed. MISSING: 10 creative-tab variants with a core (tallow 1,3,4; straw 1,2,3; iron 1,2,3,4). OVERLAY: Horizon's item-model component condition returns no result for custom_data (horizon-assets item_model/component_predicate.rs:70-75) and a select on it needs the whole value equal, which accessories break. The overlay is therefore selected on minecraft:custom_model_data strings[0] = "1".."4" (core number), beside custom_data {core, deco}; basic core has none. No rarity was set: the ticket, outline and spec give none. Nothing was tested in play.

## Resolution

### 2026-12-28T05:53:06Z · @conductor

Item data, core-overlay item models and tab entries for the tallow, straw and iron guardian placers are written; check-mods passes. Not met: the creative tab has only the basic-core item of each (repo
