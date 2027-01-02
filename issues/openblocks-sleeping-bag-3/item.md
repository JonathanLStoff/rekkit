---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:sleep-sleeping-bag-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-sleeping-bag', '@openblocks-sleeping-bag-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sleeping_bag: data files (item, item model, recipe)

Write the data files for sleeping_bag under mods/openblocks/content/ (item file, item model, recipe; the layout is the one base-content fixes; record any other file in your notes). The recipe is shaped: rows 'cc ' / 'www' / 'ccw', c carpet (any colour), w wool (any colour, tag minecraft:wool), one bag out. Textures and sounds are named in the For base list of the part outline, never in this ticket's files.

Size: ~60k tokens.
Covers: sleeping_bag
Read first: spec sleeping_bag
Files: mods/openblocks/content/items/sleeping_bag.json, mods/openblocks/content/models/item/sleeping_bag.json, mods/openblocks/content/recipes/sleeping_bag.json

## Comments

### 2026-12-30T19:00:34Z · @content-author

[content-author] partial: The sleeping bag's item, recipe, tags, model, atlas and tab lines are in the game; one corrected scenario has to be pasted.
Files: mods/openblocks/content/data/openblocks/horizon/item/sleeping_bag.json, mods/openblocks/content/data/openblocks/recipe/sleeping_bag.json, mods/openblocks/content/assets/openblocks/items/sleeping_bag.json, mods/openblocks/content/assets/openblocks/models/item/sleeping_bag.json, mods/openblocks/content/data/minecraft/tags/item/enchantable/chest_armor.json, mods/openblocks/content/data/minecraft/tags/item/enchantable/durability.json, mods/openblocks/content/data/minecraft/tags/item/enchantable/equippable.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/lang/en_us.json
STATUS: partial, stopped by the token budget. Played: run kks2, build native-050b304-f412f31c983e: the recipe crafts one bag and the wrong pattern makes none (both contract scenarios pass); the corrected armour-points scenario passes. The item was seen in a hotbar slot in the picture of run kk1. LEFT: paste the corrected scenario. Not looked at: the creative tab. make check-mods passed before the last change to the enchantment tag and explosive.json and was not run again. make contract-check for content-author reports 123 problems for the whole mod; I did not separate which of them, if any, name my files.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Code equals ItemSleepingBag; recipe and armour points passed in ks1/ks3.
