---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o2-enchant-tags
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-attack-3', '@thaumcraft-3-elemental-3', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2', '@thaumcraft-3-robes-3', '@thaumcraft-3-thaumium-5', '@thaumcraft-3-thaumium-6', '@thaumcraft-3-world-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Enchantments: item tags, exclusive sets, names

Tags: charged wands (fire, lightning, frost, equal trade, excavation; the Rod of the Nine Hells is deferred), trade and excavation wands, gear that vis repairs (not wands); exclusive sets frugal with charging, repair with unbreaking; all six in the enchanting table. Lang keys enchantment.thaumrust_3.<id>: Potency, Frugal, Charging, Treasure, Haste, Repair. Done: content checks pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: enchantments
Read first: spec Enchantment definitions, Repair by vis
Java: EnchantmentRepair:23-34
Files: mods/thaumrust_3/content/data/thaumrust_3/tags/item/enchantable/charged_wand.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/enchantable/trade_wand.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/enchantable/vis_repairable.json, mods/thaumrust_3/content/data/thaumrust_3/tags/enchantment/exclusive_set/wand.json, mods/thaumrust_3/content/data/thaumrust_3/tags/enchantment/exclusive_set/repair.json, mods/thaumrust_3/content/data/minecraft/tags/enchantment/non_treasure.json

## Comments

### 2026-12-28T15:39:24Z · @content-author

[content-author] done: Three item tags, two exclusive-set tags, the non_treasure tag and six enchantment names written; check-mods passes, contract-check has no enchantment problem (36 on other files). Nothing played in game yet.
Files: mods/thaumrust_3/content/data/thaumrust_3/tags/item/enchantable/charged_wand.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/enchantable/trade_wand.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/enchantable/vis_repairable.json, mods/thaumrust_3/content/data/thaumrust_3/tags/enchantment/exclusive_set/wand.json, mods/thaumrust_3/content/data/thaumrust_3/tags/enchantment/exclusive_set/repair.json, mods/thaumrust_3/content/data/minecraft/tags/enchantment/non_treasure.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 6 lang keys, 6 tags. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author fails with 36 problems, none on enchantments. MISSING: the six enchantment/<id>.json files belong to thaumcraft-3-enchantments-3; until they exist, non_treasure and exclusive_set/wand name ids that are not registered, so do not run the game between the two tickets. For enchantments-3: supported_items is #thaumrust_3:enchantable/charged_wand (potency, frugal, charging), #thaumrust_3:enchantable/trade_wand (wandfortune), #minecraft:enchantable/foot_armor (haste; already lists the mod's three boots), #thaumrust_3:enchantable/vis_repairable (repair). exclusive_set is #thaumrust_3:exclusive_set/wand on both frugal and charging, #thaumrust_3:exclusive_set/repair on repair. exclusive_set/repair holds only minecraft:unbreaking: vanilla's compatibility test looks at both enchantments' sets, so unbreaking should refuse repair without editing it; the contract's both-orders scenario is what will confirm that. Descriptions translate enchantment.thaumrust_3.<id>.

## Resolution

### 2026-12-28T15:39:24Z · @conductor

Three item tags, two exclusive-set tags, the non_treasure tag and six enchantment names written; check-mods passes, contract-check has no enchantment problem (36 on other files). Nothing played in gam
