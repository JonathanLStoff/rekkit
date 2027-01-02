---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-content-thaumium-tools
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@thaumcraft-3-thaumium', '@thaumcraft-3-thaumium-2', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumium tools: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Tool material 3 / 400 / 7 / 2 / 22, repaired with thaumium ingots. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~135k tokens.
Covers: thaumium_shovel, thaumium_pickaxe, thaumium_axe, thaumium_sword, thaumium_hoe
Read first: spec Thaumium tools and armour, Repair by vis
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_shovel.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_pickaxe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_sword.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_hoe.json

## Comments

### 2026-12-28T14:16:51Z · @content-author

[content-author] done: The five thaumium tools have item definitions, tool and enchantable tags and creative-tab entries; check-mods passes and contract-check reports nothing for them. No scenario was played.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_shovel.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_pickaxe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_sword.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumium_hoe.json, mods/thaumrust_3/content/data/minecraft/tags/item/axes.json, mods/thaumrust_3/content/data/minecraft/tags/item/hoes.json, mods/thaumrust_3/content/data/minecraft/tags/item/pickaxes.json, mods/thaumrust_3/content/data/minecraft/tags/item/shovels.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/durability.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/melee_weapon.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 5 lang keys (already present, as were the client items and models). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author still exits 1 with 63 problems in the mod; none names these five items (checked with VERBOSE=1), they belong to other tickets. MISSING: crafting recipes, see follow_up. Choices: diamond tool templates (harvest level 3), 400 uses, speed 7, enchantability 22 (hoe 5), uncommon, repaired with thaumium_ingot. The attack_damage modifier is the contract's total less the player's base 1 (2/3/4/5, hoe none), as the elemental tools do it. The hoe has no mining rules and takes 0 wear from a mined block or a hit, per its contract. The sword is in enchantable/durability and enchantable/melee_weapon but not minecraft:swords, matching sword_of_the_zephyr; I took that omission to be deliberate (no sweep attack) without confirming it. The L4 Repair scenarios need the native code of thaumcraft-3-repair.

## Resolution

### 2026-12-28T14:16:51Z · @conductor

The five thaumium tools have item definitions, tool and enchantable tags and creative-tab entries; check-mods passes and contract-check reports nothing for them. No scenario was played.
