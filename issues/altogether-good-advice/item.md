---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-recipes-blocks-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-recipe']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Block recipes: crafting and arcane

20 crafting and 39 arcane recipes whose result is a block, one file each. Any-colour ingredients become a tag. Marker metas are wool's (0 white), candle and warded stone take dyes: dye meta 15 is white. Research keys and vis exactly as in the Java. A block content ticket that already wrote one keeps it: no doubles. Done: every such recipe has a file, make check-mods is clean, the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: block_recipes
Read first: spec Recipes of blocks
Java: Config:806-822, Config:828-828, Config:842-853, Config:1112-1129, Config:1153-1167, Config:1183-1183, Config:1704-1706
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks

## Comments

### 2026-12-28T05:35:09Z · @content-author

[content-author] done: 20 crafting and 39 arcane block recipes written, one file each, plus 2 item tags; check-mods passes.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/arcane_bore_base.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/arcane_stone_block.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/arcane_wood_block_from_greatwood_log.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/arcane_wood_block_from_planks.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/black_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/black_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/brown_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/brown_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/cyan_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/cyan_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/green_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/green_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/light_blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/light_blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/light_gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/light_gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/lime_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/lime_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/magenta_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/magenta_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/orange_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/orange_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/pink_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/pink_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/purple_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/purple_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/red_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/red_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/tallow_candle_from_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/warded_glass.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/warded_jar.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/white_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/yellow_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/yellow_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/amber_block.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/amber_bricks.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/black_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/brown_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/cyan_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/green_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/light_blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/light_gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/lime_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/magenta_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/obsidian_tile.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/orange_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/pink_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/purple_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/red_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/table.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/white_marker.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/blocks/yellow_marker.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/tallow_candles.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/vanilla_logs.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 59 (20 crafting, 39 arcane), loot tables 0, lang keys 0, item tags 2. CHECK: make check-mods MOD=thaumrust_3 pass; content-gen wrote 0 files; cargo test recipe: 41 passed (none of them loads these files). contract-check for content-author still lists 218 problems, none naming block_recipes: mostly blocks and items not in the port yet. MISSING: none. Not verified in game: no scenario was played. File names follow research/book.rs recipe_ids; the bleaching recipe is tallow_candle_from_candle. order is the Config line of the call. tallow_candles tag = all 16 candles (Java meta -1). vanilla_logs tag = the 9 vanilla overworld logs, so greatwood and silverwood logs do not count as the original log block (amq.M); the five wood types newer than the original are my choice.

## Resolution

### 2026-12-28T05:35:09Z · @conductor

20 crafting and 39 arcane block recipes written, one file each, plus 2 item tags; check-mods passes.
