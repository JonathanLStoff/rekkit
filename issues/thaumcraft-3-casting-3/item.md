---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-casting
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-casting', '@thaumcraft-3-casting-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Casting wands: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~105k tokens.
Covers: wand_of_the_apprentice, wand_of_the_adept, wand_of_the_thaumaturge
Read first: spec Casting wands, Casting wand actions
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_the_apprentice.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_the_adept.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_the_thaumaturge.json

## Comments

### 2026-12-28T05:47:51Z · @content-author

[content-author] done: The three casting wands have their item data (stack 1; uncommon, rare, epic), held-like-a-tool models and creative-tab entries; contract-check reports nothing for them.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_the_apprentice.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_the_adept.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_the_thaumaturge.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wand_of_the_apprentice.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wand_of_the_adept.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wand_of_the_thaumaturge.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 3 items, 0 recipes, 0 loot tables, 0 new lang keys (the 3 names were already there). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author still lists other items and blocks of the mod that are missing, plus the Node Magnet multiblock and a sounds scenario with no expect step; none is about the wands. MISSING: none. Template is minecraft:iron_ingot (no behaviour of its own): vis, charging, tooltip and every use action must come from the hooks, with vis in minecraft:custom_data. No default vis is set, so a wand without the tag fills on its first tick, as the spec says. The generated models had parent item/generated; I changed them to item/handheld because the spec says the wands are held like a tool (taken from the spec, not re-read in the Java). No scenario was played.

## Resolution

### 2026-12-28T05:47:51Z · @conductor

The three casting wands have their item data (stack 1; uncommon, rare, epic), held-like-a-tool models and creative-tab entries; contract-check reports nothing for them.
