---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-misc
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-flowers', '@thaumcraft-3-flowers-2', '@thaumcraft-3-textures-9', '@thaumcraft-3-textures-11', '@thaumcraft-3-textures-12', '@thaumcraft-3-textures-13', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Flowers, warded glass, totem and flux goo: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Flowers crossed, light 7. Warded glass see-through with a side property per direction that draws the frame strips where no glass joins. The totem with a part (single, body, top) and a property for the arrangement of the four carvings on its sides. Goo with 1 to 8 layers, no collision, light 4, no loot. Warded glass has no loot table drop. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~150k tokens.
Covers: shimmerleaf, cinderpearl, warded_glass, obsidian_totem, flux_goo
Read first: spec Shimmerleaf and Cinderpearl, Warded Glass, Obsidian Totem and Obsidian Tile, Flux Goo
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/shimmerleaf.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/cinderpearl.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/warded_glass.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/obsidian_totem.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/flux_goo.json

## Comments

### 2026-12-28T07:50:04Z · @content-author

[content-author] done: Content of shimmerleaf, cinderpearl, warded_glass, obsidian_totem and flux_goo is written and check-mods passes. contract-check is clean for glass, totem and goo but NOT for the two flowers: 12 'model draws nothing there' findings remain, the same the finished saplings have, because the check finds no faces on a minecraft:block/cross model. No scenario was played and nothing was seen in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/{shimmerleaf,cinderpearl,warded_glass,obsidian_totem,flux_goo}.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/{shimmerleaf,cinderpearl,warded_glass,flux_goo}.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/{warded_glass,obsidian_totem,flux_goo}.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/{shimmerleaf,cinderpearl,warded_glass,obsidian_totem,obsidian_totem_body}.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/warded_glass_frame_{down,up,north,south,west,east}.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/obsidian_totem_carved_{0..9}.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/flux_goo_{1..7}.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/{shimmerleaf,cinderpearl,warded_glass}.json, mods/thaumrust_3/content/assets/thaumrust_3/items/{shimmerleaf,cinderpearl,warded_glass}.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json
COUNTS: 5 blocks, 5 items, 0 recipes, 5 loot tables (4 rewritten, totem's kept as generated), 0 new lang keys (all present). CHECK: make check-mods MOD=thaumrust_3 pass. MISSING: none. STATE PROPERTIES FOR THE RUST TICKETS. warded_glass: down, up, north, south, west, east, true/false; true = warded glass stands on that side, so its strips go; default false (all strips). obsidian_totem: part = single|body|top (body = a totem above; top = none above, one below) and carving = 0..9, read only when part=top. With t = x%4 + y%4 + z%4 (Rust/Java signed remainder), carving = (2+t).rem_euclid(4) when t >= -2; otherwise -3-t for t -3..-8 (gives 4..9), and t = -9 is 6. Negative coordinates need the six extra arrangements because the original takes the absolute value after a signed remainder. flux_goo: layers = 1..8, default 1. FLUX GOO: full outline at every layer as in the Java, no collision, light 4, explosion resistance 6.0 (setResistance 10 x 3/5). Its flat layered models are a complete stand-in: src/render/flux_goo.rs must replace them, not draw over them. Both flowers have random ticks on for the light rule. Warded glass has hardness -1 and resistance 999. JSON was written by target/fleet/scratch/flowers3_gen.py.

## Resolution

### 2026-12-28T07:50:04Z · @conductor

Content of shimmerleaf, cinderpearl, warded_glass, obsidian_totem and flux_goo is written and check-mods passes. contract-check is clean for glass, totem and goo but NOT for the two flowers: 12 'model
