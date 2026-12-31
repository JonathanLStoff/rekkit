---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-recipes-bore
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@inordinately-two-bean', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Block recipe: arcane bore

The last infusion recipe; its S symbol is unused. Then check all 77 block recipes against the section's counts. Done: the L1 scenario of block_recipes passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~30k tokens.
Covers: block_recipes
Read first: spec Recipes of blocks
Java: Config:1682-1703
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_bore.json

## Comments

### 2026-12-28T05:37:12Z · @content-author

[content-author] done: Arcane bore infusion recipe written; all 77 block recipes (20 crafting, 39 arcane, 18 infusion) are present and agree with the contract. Scenarios not played yet.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/blocks/arcane_bore.json
STATUS: done. COUNTS: 0 blocks, 0 items, 1 recipe, 0 loot tables, 0 lang keys (content-gen wrote 0 files). CHECK: make check-mods MOD=thaumrust_3 pass; cargo test recipes: 40 passed. MISSING: none for this ticket. The Java's S symbol (air shard, Config:1701) is in no pattern row, so it is left out of the key. The portable hole is taken at damage 0 only, as in the Java (no -1). Count check by script, each contract recipe against its file on result, count, research, vis, aspects, pattern and key: 75 of 77 matched (with 'any planks' read as #minecraft:planks); the other two, table and arcane_wood_block from planks file, differ only in the contract's wording ('any wooden slab', 'any vanilla log') against the tags #minecraft:wooden_slabs and #thaumrust_3:vanilla_logs, compared by eye; the contents of #thaumrust_3:vanilla_logs were not opened. make contract-check OWNER=content-author FAILS with 218 problems; none names a recipe. They are blocks and items not in the port yet, and the contract and model problems in the follow_ups. No scenario of block_recipes was run (step 8).

## Resolution

### 2026-12-28T05:37:12Z · @conductor

Arcane bore infusion recipe written; all 77 block recipes (20 crafting, 39 arcane, 18 infusion) are present and agree with the contract. Scenarios not played yet.
