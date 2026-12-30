---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-content-world
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@thaumcraft-3-world', '@thaumcraft-3-world-2', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: World wands and portable hole: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~105k tokens.
Covers: wand_of_equal_trade, wand_of_excavation, portable_hole
Read first: spec Charged wands, Wand of Equal Trade, Wand of Excavation, Portable Hole
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_equal_trade.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_excavation.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/portable_hole.json

## Comments

### 2026-12-28T15:37:29Z · @content-author

[content-author] done: Item data for wand_of_equal_trade, wand_of_excavation and portable_hole, their creative-tab entries, and the portable_hole_blacklist block tag the hook reads; contract-check has nothing left for these three items.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_equal_trade.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_excavation.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/portable_hole.json, mods/thaumrust_3/content/data/thaumrust_3/tags/block/portable_hole_blacklist.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: blocks 0, items 3, recipes 0 (the three already existed), loot tables 0, lang keys 0 (already present), block tags 1. CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author exits 1 with 36 problems, none on these three items (see follow_ups). MISSING: none. Items use the shape of wand_of_lightning/wand_of_frost (template minecraft:iron_ingot, stack 1, rare, max_damage 1500/2000/321, damage 0); the two wands have enchantable 5, portable_hole has none. The blacklist tag did not exist although src/portable_hole.rs names it; it holds flux_goo, infernal_furnace, infusion_altar, arcane_wood_block, #minecraft:beds, #minecraft:wooden_doors and iron_door. The scenarios were not played: in-game behaviour is untested.

## Resolution

### 2026-12-28T15:37:29Z · @conductor

Item data for wand_of_equal_trade, wand_of_excavation and portable_hole, their creative-tab entries, and the portable_hole_blacklist block tag the hook reads; contract-check has nothing left for these
