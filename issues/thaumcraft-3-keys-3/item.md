---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-misc
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-keys', '@thaumcraft-3-keys-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Keys and hand mirror: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: iron_arcane_key, gold_arcane_key, magic_hand_mirror
Read first: spec Arcane keys, Owned blocks, Magic Hand Mirror
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/iron_arcane_key.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/gold_arcane_key.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/magic_hand_mirror.json

## Comments

### 2026-12-28T05:56:43Z · @content-author

[content-author] done: Item data for the iron and gold arcane keys and the magic hand mirror written and added to the creative tab; check-mods passes, but contract-check could not verify the three sprites (asset-map.json gives it no archive with ss_core.png).
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/iron_arcane_key.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/gold_arcane_key.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/magic_hand_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 0 blocks, 3 items, 0 recipes, 0 loot tables, 3 lang keys (already present, with the items/ and models/item/ files). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author does NOT pass: 328 problems for the mod, of which exactly 3 name these items, all 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json'. No name, stack size or durability problem is reported for them. So the sprites are not verified pixel for pixel; the textures exist and asset-map.json slices them from ss_core.png #42, #58 and #116, as the contract says. Items use the minecraft:iron_ingot template like the mod's other plain items, with rarity uncommon; stack 64/64/1. MISSING: glint, linked tooltips and use behaviour are native code, not content. No scenario was played.

## Resolution

### 2026-12-28T05:56:43Z · @conductor

Item data for the iron and gold arcane keys and the magic hand mirror written and added to the creative tab; check-mods passes, but contract-check could not verify the three sprites (asset-map.json gi
