---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-forge-recipes
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-2', '@soul-shards-contracts-5', '@soul-shards-scaffold', '@soul-shards-materials']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul forge recipes as data

Five files of recipe type oxidized_shards:soul_forge, each {type, ingredient, result {id, count}, time}. blank_soul_shard: diamond, 3, 12800. corrupted_fragment: iron ingot or the item tag #minecraft:iron_ores, 3, 200. corrupted_ingot: gold ingot or #minecraft:gold_ores, 1, 200. The ore tags hold the deepslate ores (decided); check that #minecraft:gold_ores also holds nether gold ore, which the port must not take: if so name the two ores instead. nether_bricks (the block): any of the stone bricks (#minecraft:stone_bricks), 1, 200. netherrack: cobblestone, 1, 200. Done: the content loads and the files match section 7.

Size: ~60k tokens.
Covers: soul_forge_smelting
Read first: spec 7. Recipes
Files: mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_blank_soul_shard.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_corrupted_fragment.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_corrupted_ingot.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_nether_bricks.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_netherrack.json

## Comments

### 2026-12-28T17:13:15Z · @content-author

[content-author] done: The five oxidized_shards:soul_forge recipes are written to section 7 and check-mods passes; not loaded in a running game, and contract-check still lists 20 problems, none about these recipes.
Files: mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_blank_soul_shard.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_corrupted_fragment.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_corrupted_ingot.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_nether_bricks.json, mods/oxidized_shards/content/data/oxidized_shards/recipe/soul_forge_netherrack.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 5, loot tables 0, lang keys 0. CHECK: make check-mods MOD=oxidized_shards pass; make contract-check OWNER=content-author FAILS with 20 problems outside this ticket (see follow_ups). MISSING: none of this ticket.
Gold: corrupted_ingot names minecraft:gold_ore and minecraft:deepslate_gold_ore instead of #minecraft:gold_ores, because the vanilla tag also holds nether_gold_ore. That is from knowledge of vanilla: the horizon submodule is empty in this worktree, so the tag files were not read here. Naming the two ores is right either way. The contents of #minecraft:iron_ores and #minecraft:stone_bricks were likewise not read here.
Format for the native side: ingredient is a string or a list, and the corrupted_fragment list mixes an item with a #tag. The host method recipe_ingredient takes 'an item, a #tag, or a list of them', and the parser in rustpower_2's SDK copy (ingredient_parser.rs:123-145) resolves tags inside a list.
Not proven: a grep of mods/oxidized_shards *.rs and *.json found no RecipeType/recipe_type or oxidized_shards:soul_forge recipe-type use, so whether the game accepts the type depends on the native side registering it. No game was run.

## Resolution

### 2026-12-28T17:13:16Z · @conductor

The five oxidized_shards:soul_forge recipes are written to section 7 and check-mods passes; not loaded in a running game, and contract-check still lists 20 problems, none about these recipes.
