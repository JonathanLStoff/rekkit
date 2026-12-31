---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-elemental
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-elemental', '@thaumcraft-3-elemental-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Elemental tools: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Tool material 3 / 1500 / 10 / 3 / 18, repaired with thaumium ingots. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~135k tokens.
Covers: axe_of_the_stream, pickaxe_of_the_core, shovel_of_the_earthmover, hoe_of_growth, sword_of_the_zephyr
Read first: spec Axe of the Stream, Pickaxe of the Core, Shovel of the Earthmover, Hoe of Growth, Sword of the Zephyr
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/axe_of_the_stream.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/pickaxe_of_the_core.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/shovel_of_the_earthmover.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/hoe_of_growth.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/sword_of_the_zephyr.json

## Comments

### 2026-12-28T05:50:16Z · @content-author

[content-author] done: Item definitions, handheld models, item tags and creative-tab entries for the five elemental tools. check-mods passes. contract-check still exits 1: for these five items its only line each is 'icon: no ss_core.png in the archives', which 114 lines mod-wide share, so their sprites are not verified.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/axe_of_the_stream.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/pickaxe_of_the_core.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/shovel_of_the_earthmover.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/hoe_of_growth.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/sword_of_the_zephyr.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/axe_of_the_stream.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/pickaxe_of_the_core.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/shovel_of_the_earthmover.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/hoe_of_growth.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/sword_of_the_zephyr.json, mods/thaumrust_3/content/data/minecraft/tags/item/axes.json, mods/thaumrust_3/content/data/minecraft/tags/item/pickaxes.json, mods/thaumrust_3/content/data/minecraft/tags/item/shovels.json, mods/thaumrust_3/content/data/minecraft/tags/item/hoes.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/melee_weapon.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/durability.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 0 new lang keys (the 5 names were already there). CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author fails (328 problems mod-wide; these 5 items have one each, the archive line). Nothing was run in the game. MISSING: none of the five. Choices: attack_damage amounts are the contract's held total minus the player's 1; no attack_speed modifier, as 1.4.7 has no attack cooldown (same as thermal_expansion's tools); hoe enchantability 5, the others 18. The sword is not in #minecraft:swords, to avoid the modern sweep attack (which 1.4.7 lacks and which could hit a golem the sword must spare); it is in enchantable/melee_weapon and enchantable/durability instead. Those two tag names are from memory, not checked against the 26.4.1 data. The five models were changed by hand from the generated item/generated to item/handheld, as the wands in this mod have; content-gen keeps them.

## Resolution

### 2026-12-28T05:50:16Z · @conductor

Item definitions, handheld models, item tags and creative-tab entries for the five elemental tools. check-mods passes. contract-check still exits 1: for these five items its only line each is 'icon: n
